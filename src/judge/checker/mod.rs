mod helpers;

pub mod fcmp_checker;
pub mod hcmp_checker;
pub mod lcmp_checker;
pub mod ncmp_checker;
pub mod nyesno_checker;
pub mod rcmp4_checker;
pub mod rcmp6_checker;
pub mod rcmp9_checker;
pub mod wasm_checker;
pub mod wcmp_checker;
pub mod yesno_checker;

use std::sync::Arc;

use async_trait::async_trait;

pub async fn get_checker(
    checker: jot_proto::judge::v1::Checker,
    url: &str,
) -> Result<Box<dyn Checker>, Box<dyn std::error::Error>> {
    match checker {
        jot_proto::judge::v1::Checker::Lcmp => Ok(Box::new(lcmp_checker::LcmpChecker::new())),
        jot_proto::judge::v1::Checker::Wasm => {
            let response = reqwest::get(url)
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(reqwest::Error::without_url)?;
            let wasm = response
                .bytes()
                .await
                .map_err(reqwest::Error::without_url)?;
            Ok(Box::new(wasm_checker::WasmChecker::new(wasm.to_vec())?))
        }
        _ => Err(format!("Unsupported checker: {checker:?}").into()),
    }
}

#[async_trait]
pub trait Checker: Send + Sync {
    async fn check(
        &self,
        input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>>;
}

#[async_trait]
impl Checker for Arc<dyn Checker> {
    async fn check(
        &self,
        input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        (**self).check(input, output, answer).await
    }
}
#[async_trait]
impl Checker for Box<dyn Checker> {
    async fn check(
        &self,
        input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        (**self).check(input, output, answer).await
    }
}

#[cfg(test)]
async fn check(checker: impl Checker, output: &str, answer: &str) -> bool {
    checker
        .check("", output, answer)
        .await
        .expect("Checker error")
}
