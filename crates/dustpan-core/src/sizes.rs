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

/// The digits at the start of `text`, and what follows them.
pub(crate) fn digits(text: &str) -> (&str, &str) {
    text.split_at(text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len()))
}

/// '2GB' -> 2147483648. A bare number is bytes. None when it is not a size.
pub fn read(text: &str) -> Option<u64> {
    let (number, left) = digits(text);
    if number.is_empty() {
        return None;
    }
    let power = ["", "b", "kb", "mb", "gb", "tb", "pb"]
        .iter()
        .position(|unit| left.eq_ignore_ascii_case(unit))?
        .saturating_sub(1);
    let number = number.parse::<u64>().ok()?;
    number.checked_mul(1 << (10 * power))
}
