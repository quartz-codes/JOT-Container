// Rcmp9Checker: Single or more double, max any error 1E-9
// Based on rcmp9.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/rcmp9.cpp)

use super::Checker;
use super::helpers::compare_doubles;
use async_trait::async_trait;

pub struct Rcmp9Checker;

impl Rcmp9Checker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for Rcmp9Checker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(compare_doubles(output, answer, 1e-9))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn checks_absolute_and_relative_error() {
        assert_eq!(
            check(Rcmp9Checker, "1e-9 -1000000001", "0 -1e9").await,
            true
        );
        assert_eq!(check(Rcmp9Checker, "1.01e-9", "0").await, false);
        assert_eq!(check(Rcmp9Checker, "1000000002", "1e9").await, false);
    }

    #[tokio::test]
    async fn accepts_equivalent_decimal_and_scientific_notation() {
        assert_eq!(
            check(Rcmp9Checker, "+1.25E+2\r\n-0 .5", "125 0 5e-1").await,
            true
        );
        assert_eq!(
            check(Rcmp9Checker, "125 0 0.50000001", "125 0 5e-1").await,
            false
        );
    }
}
