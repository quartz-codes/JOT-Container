// Rcmp6Checker: Single or more double, max any error 1E-6
// Based on rcmp6.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/rcmp6.cpp)

use super::Checker;
use super::helpers::compare_doubles;
use async_trait::async_trait;

pub struct Rcmp6Checker;

impl Rcmp6Checker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for Rcmp6Checker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(compare_doubles(output, answer, 1e-6))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn checks_absolute_and_relative_error() {
        assert_eq!(
            check(Rcmp6Checker, "-1e-6\t-999999", "0 -1000000").await,
            true
        );
        assert_eq!(check(Rcmp6Checker, "1.01e-6", "0").await, false);
        assert_eq!(check(Rcmp6Checker, "-1000002", "-1000000").await, false);
    }

    #[tokio::test]
    async fn rejects_malformed_and_nonfinite_numbers() {
        for invalid in ["abc", "1.2.3", "1e", "NaN", "inf", "-inf", "1e999"] {
            assert_eq!(check(Rcmp6Checker, invalid, "0").await, false);
            assert_eq!(check(Rcmp6Checker, invalid, invalid).await, false);
        }
    }
}
