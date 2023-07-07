//! Ages: how long ago something changed.

pub const HOUR: u64 = 3600;
pub const DAY: u64 = 24 * HOUR;

/// A rough age, rounded down: '5 hours', '3 days'.
pub fn show(seconds: f64) -> String {
    if seconds < HOUR as f64 {
        return "just now".into();
    }
    let (unit, word) = if seconds < DAY as f64 {
        (HOUR, "hour")
    } else {
        (DAY, "day")
    };
    let count = (seconds / unit as f64).floor() as u64;
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}
