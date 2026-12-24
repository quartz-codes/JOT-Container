use std::io::{Cursor, Read};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use lazy_static::lazy_static;

use wasmtime::{Caller, Config, Engine, Extern, Linker, Module, Store};
use wasmtime_wasi::I32Exit;
use wasmtime_wasi::{WasiCtx, p1::WasiP1Ctx, p2::pipe::MemoryOutputPipe};

use crate::judge::checker::Checker;

static LAST_TICK: AtomicU64 = AtomicU64::new(0);
static START_TIME: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);

fn current_time_ms() -> u64 {
    START_TIME.elapsed().as_millis() as u64
}

lazy_static! {
    static ref WASMTIME_CHECKER_ENGINE: Engine = Engine::new(
        Config::new()
            .max_wasm_stack(1048576)
            .wasm_threads(false)
            .wasm_exceptions(true)
            .consume_fuel(false)
            .epoch_interruption(true)
    )
    .expect("Failed to initialize Wasmtime engine");
}

struct CheckerState {
    ctx: WasiP1Ctx,
    cursor: Vec<Cursor<String>>,
}

pub struct WasmChecker {
    engine: Engine,
    linker: Linker<CheckerState>,
    module: Module,
}

impl WasmChecker {
    pub fn new(wasm: Vec<u8>) -> Result<Self, Box<dyn std::error::Error>> {
        let engine = WASMTIME_CHECKER_ENGINE.clone();

        let Ok(module) = Module::new(&WASMTIME_CHECKER_ENGINE, &wasm) else {
            return Err("Failed to load wasm binary".into());
        };

        let mut linker = Linker::<CheckerState>::new(&engine);
        if let Err(_) = wasmtime_wasi::p1::add_to_linker_sync(&mut linker, |s| &mut s.ctx) {
            return Err("add_to_linker_sync() failed".into());
        };

        linker.allow_shadowing(true);

        linker.func_wrap(
            "JOT_checker_v1",
            "read",
            |mut caller: Caller<'_, CheckerState>,
             id: u32,
             ptr: u32,
             len: u32|
             -> wasmtime::Result<u32> {
                let memory = match caller.get_export("memory") {
                    Some(Extern::Memory(mem)) => mem,
                    _ => return Err(wasmtime::Error::msg("failed to find memory")),
                };
                let Some(handle) = &mut caller.data_mut().cursor.get_mut(id as usize) else {
                    return Ok(u32::MAX);
                };

                let mut buf = vec![0u8; len as usize];
                match handle.read(&mut buf) {
                    Ok(sz) => {
                        memory
                            .write(&mut caller, ptr as usize, &buf[..sz])
                            .map_err(|_| wasmtime::Error::msg("failed to write to memory"))?;
                        Ok(sz as u32)
                    }
                    Err(_) => Err(wasmtime::Error::msg("failed to read from stdin")),
                }
            },
        )?;
        linker.func_wrap(
            "JOT_checker_v1",
            "read_peek",
            |mut caller: Caller<'_, CheckerState>,
             id: u32,
             ptr: u32,
             len: u32|
             -> wasmtime::Result<u32> {
                let memory = match caller.get_export("memory") {
                    Some(Extern::Memory(mem)) => mem,
                    _ => return Err(wasmtime::Error::msg("failed to find memory")),
                };
                let (sz, peek) = {
                    let Some(handle) = caller.data().cursor.get(id as usize) else {
                        return Ok(u32::MAX);
                    };

                    let data = handle.get_ref().as_bytes();
                    let position = (handle.position() as usize).min(data.len());
                    let remaining = &data[position..];
                    let sz = remaining.len().min(len as usize);
                    (sz, remaining[..sz].to_vec())
                };
                memory
                    .write(&mut caller, ptr as usize, &peek)
                    .map_err(|_| wasmtime::Error::msg("failed to write to memory"))?;
                Ok(sz as u32)
            },
        )?;
        linker.func_wrap(
            "JOT_checker_v1",
            "get_size",
            |caller: Caller<'_, CheckerState>, id: u32| -> wasmtime::Result<u32> {
                let Some(handle) = caller.data().cursor.get(id as usize) else {
                    return Ok(u32::MAX);
                };
                Ok(handle.get_ref().len() as u32)
            },
        )?;

        linker.allow_shadowing(false);

        Ok(Self {
            engine,
            linker,
            module,
        })
    }
}

#[async_trait]
impl Checker for WasmChecker {
    async fn check(
        &self,
        input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let memory_output = Arc::new(MemoryOutputPipe::new(1048576));
        let memory_error_output = Arc::new(MemoryOutputPipe::new(1048576));

        let wasi = WasiCtx::builder()
            //.inherit_stdout()
            .stdout(memory_output.clone())
            .stderr(memory_error_output.clone())
            .arg("Checker")
            .build_p1();

        let mut store = Store::new(
            &self.engine,
            CheckerState {
                ctx: wasi,
                cursor: vec![
                    Cursor::new(input.to_string()),
                    Cursor::new(output.to_string()),
                    Cursor::new(answer.to_string()),
                ],
            },
        );
        // store.limiter(|store| &mut store.limit);
        // let initial_fuel = time_limit;

        store.epoch_deadline_trap();
        store.set_epoch_deadline(5);

        let instance = match self.linker.instantiate(&mut store, &self.module) {
            Ok(instance) => instance,
            Err(e) => {
                return Err(format!("linker.instantiate() failed: {}", e).into());
            }
        };

        let default = instance
            .get_func(&mut store, "_start")
            .ok_or_else(|| "instance.get_func() failed".to_string())?;
        let default = default
            .typed::<(), ()>(&store)
            .map_err(|_| "default.typed() failed".to_string())?;

        let engine = self.engine.clone();
        let ticker = tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(100)).await;
                let now = current_time_ms();
                let last_tick = LAST_TICK.load(Ordering::Relaxed);
                if now.saturating_sub(last_tick) >= 900
                    && LAST_TICK
                        .compare_exchange(last_tick, now, Ordering::Relaxed, Ordering::Relaxed)
                        .is_ok()
                {
                    engine.increment_epoch();
                }
            }
        });

        let blocking_result =
            tokio::task::spawn_blocking(move || (default.call(&mut store, ()), store)).await;
        ticker.abort();
        let (result, _store) =
            blocking_result.map_err(|_| "tokio::task::spawn_blocking() failed".to_string())?;

        match result {
            Ok(()) => Ok(true),
            Err(e) if matches!(e.downcast_ref::<I32Exit>(), Some(I32Exit(0))) => Ok(true),
            Err(e) if matches!(e.downcast_ref::<I32Exit>(), Some(I32Exit(_))) => Ok(false),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn check(output: &str, answer: &str) -> bool {
        let checker = WasmChecker::new(
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/lcmp.wasm")).to_vec(),
        )
        .expect("Failed to create WasmChecker");
        let res = checker
            .check("", output, answer)
            .await
            .expect("Checker error");
        return res;
    }

    #[tokio::test]
    async fn test_wasm_checker_1() {
        let output = "1 2";
        let answer = "1 2";

        assert_eq!(check(output, answer).await, true);
    }

    #[tokio::test]
    async fn test_wasm_checker_2() {
        let output = "1     2\n";
        let answer = "1 2";

        assert_eq!(check(output, answer).await, true);
    }

    #[tokio::test]
    async fn test_wasm_checker_3() {
        let output = "1     2 3\n 4 5";
        let answer = "1 2 3\n4 5";

        assert_eq!(check(output, answer).await, true);
    }

    #[tokio::test]
    async fn test_wasm_checker_4() {
        let output = "1     2 3\n 4 5";
        let answer = "1 2\n3 4 5";

        assert_eq!(check(output, answer).await, false);
    }
}
