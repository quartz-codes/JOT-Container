// NyesnoChecker: Zero or more yes/no, case insensetive
// Based on nyesno.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/nyesno.cpp)

use super::Checker;
use super::helpers::{same_yes_no, tokens};
use async_trait::async_trait;

pub struct NyesnoChecker;

impl NyesnoChecker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for NyesnoChecker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let mut output = tokens(output);
        let mut answer = tokens(answer);
        loop {
            match (output.next(), answer.next()) {
                (Some(o), Some(a)) if same_yes_no(o, a) => continue,
                (None, None) => return Ok(true),
                _ => return Ok(false),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn accepts_empty_and_mixed_case_sequences() {
        assert_eq!(check(NyesnoChecker, " \n", "").await, true);
        assert_eq!(
            check(NyesnoChecker, "YeS\nNO\tyes", "yes no YES").await,
            true
        );
    }

    #[tokio::test]
    async fn rejects_invalid_missing_or_extra_tokens() {
        assert_eq!(check(NyesnoChecker, "yes maybe", "yes maybe").await, false);
        for output in ["no yes", "yes", "yes no no"] {
            assert_eq!(check(NyesnoChecker, output, "yes no").await, false);
        }
    }
}
