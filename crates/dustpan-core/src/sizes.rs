//! Sizes in bytes, and how people write them.

const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

/// 1536 -> '1.5 KB'. One decimal below 100, none from there on.
pub fn show(size: u64) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    let size = u128::from(size);
    let (mut unit, mut power) = (1024u128, 1);
    while power < UNITS.len() - 1 && size * 2 >= unit * 2047 {
        (unit, power) = (unit * 1024, power + 1);
    }
    let tenths = (size * 20 + unit) / (unit * 2);
    if tenths >= 1000 {
        return format!("{} {}", (size * 2 + unit) / (unit * 2), UNITS[power]);
    }
    format!("{}.{} {}", tenths / 10, tenths % 10, UNITS[power])
}

/// White space as Python counts it.
pub(crate) fn space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// The digits at the start of `text`, and what follows them.
pub(crate) fn digits(text: &str) -> (&str, &str) {
    text.split_at(text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len()))
}

/// '1.5 GB' -> 1610612736. A bare number is bytes. None when it is not a size.
pub fn read(text: &str) -> Option<u64> {
    let (whole, mut left) = digits(text.trim_start_matches(space));
    if whole.is_empty() {
        return None;
    }
    let mut rest = "";
    if let Some(after) = left.strip_prefix('.') {
        (rest, left) = digits(after);
        if rest.is_empty() {
            return None;
        }
    }
    left = left.trim_start_matches(space);
    let mut power = 0;
    if let Some(found) = left
        .chars()
        .next()
        .and_then(|c| "kmgtp".find(c.to_ascii_lowercase()))
    {
        (power, left) = (found + 1, &left[1..]);
    }
    left = left
        .strip_prefix(['b', 'B'])
        .unwrap_or(left)
        .trim_start_matches(space);
    if !left.is_empty() {
        return None;
    }
    let rest = &rest[..rest.len().min(20)];
    let scale = 10u128.pow(rest.len() as u32);
    // Absurdly large numbers become the largest there is.
    let number = format!("{whole}{rest}").parse::<u128>().unwrap_or(u128::MAX);
    let bytes = number.saturating_mul(1u128 << (10 * power)) / scale;
    Some(u64::try_from(bytes).unwrap_or(u64::MAX))
}
