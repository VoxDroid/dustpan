//! Ages: how long ago something changed.

use crate::sizes::{digits, space};

pub const HOUR: u64 = 3600;
pub const DAY: u64 = 24 * HOUR;

/// A rough age, rounded down: '5 hours', '3 days', '2 years'.
pub fn show(seconds: f64) -> String {
    if seconds < HOUR as f64 {
        return "just now".into();
    }
    let (unit, word) = [
        (365 * DAY, "year"),
        (30 * DAY, "month"),
        (DAY, "day"),
        (HOUR, "hour"),
    ]
    .into_iter()
    .find(|&(unit, _)| seconds >= unit as f64)
    .unwrap_or((HOUR, "hour"));
    let count = (seconds / unit as f64).floor() as u64;
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}

/// '2w' -> 14 days. Takes d, w, m and y; a bare number is days.
pub fn read(text: &str) -> Option<u64> {
    let (number, left) = digits(text.trim_start_matches(space));
    if number.is_empty() {
        return None;
    }
    let left = left.trim_start_matches(space);
    let (days, left) = match left.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('d') => (1, &left[1..]),
        Some('w') => (7, &left[1..]),
        Some('m') => (30, &left[1..]),
        Some('y') => (365, &left[1..]),
        _ => (1, left),
    };
    if !left.trim_start_matches(space).is_empty() {
        return None;
    }
    Some(number.parse::<u64>().unwrap_or(u64::MAX).saturating_mul(days))
}

pub fn ago(seconds: f64) -> String {
    let age = show(seconds);
    if age == "just now" {
        age
    } else {
        age + " ago"
    }
}
