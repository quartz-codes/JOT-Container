// LcmpChecker: lines, ignores whitespaces
// Based on lcmp.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/lcmp.cpp)

use super::Checker;
use async_trait::async_trait;

pub struct LcmpChecker;

impl LcmpChecker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Checker for LcmpChecker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let mut output = output.trim_end().lines();
        let mut answer = answer.trim_end().lines();

        loop {
            match (output.next(), answer.next()) {
                (Some(o), Some(a)) => {
                    if !o.split_ascii_whitespace().eq(a.split_ascii_whitespace()) {
                        return Ok(false);
                    }
                }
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
    async fn ignores_spacing_between_tokens_and_at_line_edges() {
        assert_eq!(check(LcmpChecker, "1 2", "1 2").await, true);
        assert_eq!(check(LcmpChecker, "1     2\n", "1 2").await, true);
        assert_eq!(
            check(LcmpChecker, "1     2 3\n 4 5", "1 2 3\n4 5").await,
            true
        );
        assert_eq!(check(LcmpChecker, "\t1\t2  \r\n3", "1 2\n3").await, true);
    }

    #[tokio::test]
    async fn rejects_tokens_moved_across_line_boundaries() {
        for output in ["1     2 3\n 4 5", "1     2 3\n\n 4 5"] {
            assert_eq!(check(LcmpChecker, output, "1 2\n3 4 5").await, false);
        }
    }

    #[tokio::test]
    async fn preserves_internal_blank_lines() {
        let output = "1     2\n\n3   4     5         \n";
        assert_eq!(check(LcmpChecker, output, "1 2\n\n3 4 5").await, true);
        assert_eq!(check(LcmpChecker, "1\n2", "1\n\n2").await, false);
        assert_eq!(check(LcmpChecker, "1\n\n2", "1\n2").await, false);
    }

    #[tokio::test]
    async fn rejects_missing_or_extra_lines_after_a_matching_prefix() {
        assert_eq!(check(LcmpChecker, "1 2", "1 2\n\n3 4 5").await, false);
        assert_eq!(check(LcmpChecker, "1 2\n3 4 5", "1 2").await, false);
    }

    #[tokio::test]
    async fn compares_token_text_order_and_count_within_each_line() {
        for output in ["A b", "b a", "a", "a b c", "ab"] {
            assert_eq!(check(LcmpChecker, output, "a b").await, false);
        }
    }

    #[tokio::test]
    async fn ignores_trailing_blank_lines_even_for_empty_answers() {
        assert_eq!(check(LcmpChecker, "1\n \t\n", "1").await, true);
        assert_eq!(check(LcmpChecker, " \n\t", "").await, true);
        assert_eq!(check(LcmpChecker, "", "1").await, false);
    }
}
