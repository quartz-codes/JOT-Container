mod helpers;

pub mod fcmp;
pub mod hcmp;
pub mod lcmp;
pub mod ncmp;
pub mod nyesno;
pub mod rcmp4;
pub mod rcmp6;
pub mod rcmp9;
pub mod wasm;
pub mod wcmp;
pub mod yesno;

use std::sync::Arc;

use async_trait::async_trait;
use jot_proto::judge::v1::Checker as CheckerKind;

pub async fn get_checker(
    checker: CheckerKind,
    url: &str,
) -> Result<Box<dyn Checker>, Box<dyn std::error::Error>> {
    match checker {
        CheckerKind::Lcmp => Ok(Box::new(lcmp::LcmpChecker::new())),
        CheckerKind::Fcmp => Ok(Box::new(fcmp::FcmpChecker::new())),
        CheckerKind::Hcmp => Ok(Box::new(hcmp::HcmpChecker::new())),
        CheckerKind::Ncmp => Ok(Box::new(ncmp::NcmpChecker::new())),
        CheckerKind::Nyesno => Ok(Box::new(nyesno::NyesnoChecker::new())),
        CheckerKind::Rcmp4 => Ok(Box::new(rcmp4::Rcmp4Checker::new())),
        CheckerKind::Rcmp6 => Ok(Box::new(rcmp6::Rcmp6Checker::new())),
        CheckerKind::Rcmp9 => Ok(Box::new(rcmp9::Rcmp9Checker::new())),
        CheckerKind::Wcmp => Ok(Box::new(wcmp::WcmpChecker::new())),
        CheckerKind::Yesno => Ok(Box::new(yesno::YesnoChecker::new())),
        CheckerKind::Wasm => {
            let response = reqwest::get(url)
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(reqwest::Error::without_url)?;
            let wasm = response
                .bytes()
                .await
                .map_err(reqwest::Error::without_url)?;
            Ok(Box::new(wasm::WasmChecker::new(wasm.to_vec())?))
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
