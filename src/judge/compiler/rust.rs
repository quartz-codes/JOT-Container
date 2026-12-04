use super::Compiler;
use super::compile_executor::{CompileExecutor, local::LocalCompileExecutor};
use crate::config;
use crate::judge::compiler::{CompilerError, CompilerResourceLimits, CompilerResult};
use crate::judge::executor::wasm_executor::WasmExecutor;
use async_trait::async_trait;

pub struct RustCompiler;
#[async_trait]
impl Compiler for RustCompiler {
    async fn compile(
        &self,
        source: &str,
        limits: CompilerResourceLimits,
    ) -> Result<CompilerResult, CompilerError> {
        let args = ["--target", "wasm32-wasip1", "-", "-o", "-"];

        let mut compile_executor = LocalCompileExecutor::new(
            config::rustc_path(),
            args.into_iter()
                .chain(config::rustc_additional_flags().iter().map(|s| s.as_str())),
        );

        let result = compile_executor.execute(source, limits).await?;
        Ok(CompilerResult {
            executor: Box::new(WasmExecutor::new(result.output).map_err(|e| {
                CompilerError::CompilationError(format!("Failed to create WasmExecutor: {:?}", e))
            })?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::RustCompiler;
    use crate::judge::compiler::test_support::{
        ExpectedError, assert_compile_error, assert_compiles, default_limits,
    };

    const SOURCE: &str = r#"
    use std::io;

    fn main() {
        let mut s = String::new();

        io::stdin().read_line(&mut s).unwrap();

        let values: Vec<i32> = s
            .as_mut_str()
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();

        println!("{}", values[0] + values[1]);
    }
    "#;

    #[tokio::test]
    async fn test_rust_compiler() {
        assert_compiles(&mut RustCompiler, SOURCE).await;
    }

    #[tokio::test]
    async fn test_rust_compiler_tle() {
        let mut limits = default_limits();
        limits.time_limit_ms = 0;
        assert_compile_error(
            &mut RustCompiler,
            SOURCE,
            limits,
            ExpectedError::TimeLimitExceeded(0),
        )
        .await;
    }

    #[tokio::test]
    async fn test_rust_compiler_artifact_size_le() {
        let mut limits = default_limits();
        limits.build_artifact_size_limit_byte = 0;
        assert_compile_error(
            &mut RustCompiler,
            SOURCE,
            limits,
            ExpectedError::BuildArtifactSizeLimitExceeded(0),
        )
        .await;
    }
}
