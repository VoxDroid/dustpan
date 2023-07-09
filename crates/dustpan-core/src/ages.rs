//! Ages: how long ago something changed.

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
