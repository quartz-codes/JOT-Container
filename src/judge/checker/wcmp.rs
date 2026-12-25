// WcmpChecker: Sequence of tokens
// Based on wcmp.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/wcmp.cpp)

use super::Checker;
use super::helpers::tokens;
use async_trait::async_trait;

pub struct WcmpChecker;

impl WcmpChecker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for WcmpChecker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(tokens(output).eq(tokens(answer)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::checker::check;

    #[tokio::test]
    async fn ignores_token_separators_and_line_boundaries() {
        assert_eq!(check(WcmpChecker, "  a\tb\r\n\n42 ", "a b 42").await, true);
        assert_eq!(check(WcmpChecker, "", " \n").await, true);
    }

    #[tokio::test]
    async fn compares_token_text_order_and_count() {
        for output in ["A b", "b a", "a", "a b c", "a\u{a0}b", "ab"] {
            assert_eq!(check(WcmpChecker, output, "a b").await, false);
        }
        assert_eq!(check(WcmpChecker, "01", "1").await, false);
    }
}
