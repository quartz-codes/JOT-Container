// FcmpChecker: lines, doesn't ignore whitespaces
// Based on fcmp.cpp of Codeforces (https://github.com/MikeMirzayanov/testlib/blob/master/checkers/fcmp.cpp)

use super::Checker;
use async_trait::async_trait;

pub struct FcmpChecker;

impl FcmpChecker {
    pub fn new() -> Self {
        Self
    }
}

// testlib's readString discards standalone carriage returns as well as CR in CRLF.
fn line_bytes(line: &str) -> impl Iterator<Item = u8> + '_ {
    line.bytes().filter(|&b| b != b'\r')
}

#[async_trait]
impl Checker for FcmpChecker {
    async fn check(
        &self,
        _input: &str,
        output: &str,
        answer: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let mut output = output.lines();
        let mut answer = answer.lines();

        // fcmp skips one final empty answer line, but not a line containing spaces.
        if answer
            .clone()
            .next_back()
            .is_some_and(|a| line_bytes(a).next().is_none())
        {
            answer.next_back();
        }

        loop {
            match (output.next(), answer.next()) {
                (Some(o), Some(a)) => {
                    if !line_bytes(o).eq(line_bytes(a)) {
                        return Ok(false);
                    }
                }
                (None, None) => return Ok(true),
                // testlib reads an empty line at EOF and permits only blanks after the answer.
                (None, Some(a)) if line_bytes(a).next().is_none() => continue,
                (Some(o), None) if o.trim_matches([' ', '\t', '\r']).is_empty() => continue,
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
    async fn compares_whitespace_exactly() {
        assert_eq!(check(FcmpChecker, " 1  2\t", " 1  2\t").await, true);
        for output in [" 1 2", "1  2", "1\t2", "1 2 "] {
            assert_eq!(check(FcmpChecker, output, "1 2").await, false);
        }
    }

    #[tokio::test]
    async fn accepts_different_line_endings() {
        assert_eq!(check(FcmpChecker, "1\r\n2", "1\n2\n").await, true);
        assert_eq!(check(FcmpChecker, "1\n2\n", "1\r\n2").await, true);
        assert_eq!(check(FcmpChecker, "1\r2", "12").await, true);
    }

    #[tokio::test]
    async fn preserves_internal_blank_lines() {
        assert_eq!(check(FcmpChecker, "1\n\n2", "1\n\n2").await, true);
        assert_eq!(check(FcmpChecker, "1\n2", "1\n\n2").await, false);
        assert_eq!(check(FcmpChecker, "1\n\n2", "1\n2").await, false);
    }

    #[tokio::test]
    async fn rejects_different_missing_or_extra_content() {
        assert_eq!(check(FcmpChecker, "1\n3", "1\n2").await, false);
        assert_eq!(check(FcmpChecker, "1", "1\n2").await, false);
        assert_eq!(check(FcmpChecker, "1\n2", "1").await, false);
        assert_eq!(check(FcmpChecker, "1", "").await, false);
    }

    #[tokio::test]
    async fn allows_only_blanks_after_the_last_compared_line() {
        assert_eq!(check(FcmpChecker, "", "").await, true);
        assert_eq!(check(FcmpChecker, "1", "1\n\n").await, true);
        assert_eq!(check(FcmpChecker, "1\n \t\n", "1\n\n").await, true);
        assert_eq!(check(FcmpChecker, "1\n \t\n", "1\n\n\n").await, false);
        assert_eq!(check(FcmpChecker, "1\n\u{a0}", "1").await, false);
    }
}
