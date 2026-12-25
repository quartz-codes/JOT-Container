// Rcmp4Checker: Single or more double, max any error 1E-4
// Based on rcmp4.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/rcmp4.cpp)

use super::Checker;
use super::helpers::compare_doubles;
use async_trait::async_trait;

pub struct Rcmp4Checker;

impl Rcmp4Checker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for Rcmp4Checker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(compare_doubles(output, answer, 1e-4))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn checks_absolute_and_relative_error() {
        assert_eq!(check(Rcmp4Checker, "1e-4\n-10001", "0 -10000").await, true);
        assert_eq!(check(Rcmp4Checker, "1.01e-4", "0").await, false);
        assert_eq!(check(Rcmp4Checker, "-9998", "-10000").await, false);
    }

    #[tokio::test]
    async fn requires_matching_nonempty_sequences() {
        assert_eq!(check(Rcmp4Checker, "", "").await, false);
        assert_eq!(check(Rcmp4Checker, "1", "1 2").await, false);
        assert_eq!(check(Rcmp4Checker, "1 2", "1").await, false);
        assert_eq!(check(Rcmp4Checker, "1 3", "1 2").await, false);
    }
}
