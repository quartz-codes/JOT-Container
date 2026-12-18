mod helpers;

pub mod fcmp_checker;
pub mod hcmp_checker;
pub mod lcmp_checker;
pub mod ncmp_checker;
pub mod nyesno_checker;
pub mod rcmp4_checker;
pub mod rcmp6_checker;
pub mod rcmp9_checker;
pub mod wcmp_checker;
pub mod yesno_checker;

use async_trait::async_trait;

#[async_trait]
pub trait Checker: Send + Sync {
    async fn check(
        &self,
        input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>>;
}

#[cfg(test)]
async fn check(checker: impl Checker, output: &str, answer: &str) -> bool {
    checker
        .check("", output, answer)
        .await
        .expect("Checker error")
}
