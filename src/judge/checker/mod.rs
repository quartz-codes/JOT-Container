pub mod lcmp_checker;
pub mod wasm_checker;

use std::sync::Arc;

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

#[async_trait]
impl Checker for Arc<dyn Checker> {
    async fn check(
        &self,
        input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        self.check(input, output, answer).await
    }
}
