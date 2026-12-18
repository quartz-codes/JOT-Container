// NcmpChecker: Single or more int64, ignores whitespaces
// Based on ncmp.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/ncmp.cpp)

use super::Checker;
use super::helpers::{compare_numbers, is_integer};
use async_trait::async_trait;

pub struct NcmpChecker;

impl NcmpChecker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for NcmpChecker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(compare_numbers(output, answer, |o, a| {
            o == a && is_integer(a) && a.parse::<i64>().is_ok()
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn accepts_i64_limits_and_mixed_whitespace() {
        assert_eq!(
            check(
                NcmpChecker,
                "-9223372036854775808\t0\r\n9223372036854775807",
                "-9223372036854775808 0 9223372036854775807"
            )
            .await,
            true
        );
    }

    #[tokio::test]
    async fn rejects_invalid_or_out_of_range_numbers() {
        for invalid in [
            "",
            "01",
            "+1",
            "-0",
            "1.0",
            "9223372036854775808",
            "-9223372036854775809",
        ] {
            assert_eq!(check(NcmpChecker, invalid, invalid).await, false);
        }
    }

    #[tokio::test]
    async fn checks_order_and_length() {
        for output in ["2 1", "1", "1 2 3"] {
            assert_eq!(check(NcmpChecker, output, "1 2").await, false);
        }
    }
}
