pub(super) fn tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split([' ', '\t', '\r', '\n'])
        .filter(|s| !s.is_empty())
}

pub(super) fn single_token(text: &str) -> Option<&str> {
    let mut words = tokens(text);
    let first = words.next()?;
    words.next().is_none().then_some(first)
}

pub(super) fn is_integer(token: &str) -> bool {
    let digits = token.strip_prefix('-').unwrap_or(token);
    token == "0"
        || (!digits.is_empty()
            && !digits.starts_with('0')
            && digits.bytes().all(|b| b.is_ascii_digit()))
}

pub(super) fn same_yes_no(o: &str, a: &str) -> bool {
    (a.eq_ignore_ascii_case("yes") || a.eq_ignore_ascii_case("no")) && o.eq_ignore_ascii_case(a)
}

pub(super) fn compare_numbers(
    output: &str,
    answer: &str,
    matches: impl Fn(&str, &str) -> bool,
) -> bool {
    let mut output = tokens(output);
    let mut answer = tokens(answer);
    let mut seen = false;
    loop {
        match (output.next(), answer.next()) {
            (Some(o), Some(a)) if matches(o, a) => seen = true,
            (None, None) => return seen,
            _ => return false,
        }
    }
}

pub(super) fn compare_doubles(output: &str, answer: &str, epsilon: f64) -> bool {
    // testlib's doubleCompare adds a small margin before both error checks.
    let epsilon = epsilon + 1e-15;
    compare_numbers(output, answer, |o, a| {
        let (Ok(o), Ok(a)) = (o.parse::<f64>(), a.parse::<f64>()) else {
            return false;
        };
        if !o.is_finite() || !a.is_finite() {
            return false;
        }
        let x = a * (1.0 - epsilon);
        let y = a * (1.0 + epsilon);
        (o - a).abs() <= epsilon || (x.min(y)..=x.max(y)).contains(&o)
    })
}
