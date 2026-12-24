// HcmpChecker: Single huge integer
// Based on hcmp.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/hcmp.cpp)

use super::Checker;
use super::helpers::{is_integer, single_token};
use async_trait::async_trait;

pub struct HcmpChecker;

impl HcmpChecker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for HcmpChecker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(match (single_token(output), single_token(answer)) {
            (Some(o), Some(a)) => o == a && is_integer(a),
            _ => false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn compares_arbitrary_length_signed_integers() {
        let huge = format!("-{}", "9".repeat(1000));
        assert_eq!(check(HcmpChecker, &huge, &huge).await, true);
        assert_eq!(check(HcmpChecker, " 0\n", "0").await, true);
        assert_eq!(check(HcmpChecker, "123", "-123").await, false);
    }

    #[tokio::test]
    async fn requires_one_canonical_integer() {
        for invalid in ["", "-", "-0", "00", "01", "+1", "1.0", "1 2"] {
            assert_eq!(check(HcmpChecker, invalid, invalid).await, false);
        }
        assert_eq!(check(HcmpChecker, "1 2", "1").await, false);
    }
}
