// YesnoChecker: Single yes or no, case insensetive
// Based on yesno.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/yesno.cpp)

use super::Checker;
use super::helpers::{same_yes_no, single_token};
use async_trait::async_trait;

pub struct YesnoChecker;

impl YesnoChecker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for YesnoChecker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(match (single_token(output), single_token(answer)) {
            (Some(o), Some(a)) => same_yes_no(o, a),
            _ => false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn ignores_case_and_surrounding_whitespace() {
        assert_eq!(check(YesnoChecker, "\tYeS\n", "YES").await, true);
        assert_eq!(check(YesnoChecker, "NO", "nO").await, true);
        assert_eq!(check(YesnoChecker, "no", "yes").await, false);
    }

    #[tokio::test]
    async fn requires_exactly_one_valid_word() {
        for invalid in ["", "Y", "true", "0", "yes no"] {
            assert_eq!(check(YesnoChecker, invalid, invalid).await, false);
        }
        assert_eq!(check(YesnoChecker, "yes yes", "yes").await, false);
    }
}
