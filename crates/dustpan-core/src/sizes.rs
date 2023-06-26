//! Sizes in bytes, and how people write them.

const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

/// 1536 -> '1.5 KB'. One decimal below 100, none from there on.
pub fn show(size: u64) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    let mut value = size as f64 / 1024.0;
    let mut power = 1;
    while power < UNITS.len() - 1 && value >= 1023.5 {
        value /= 1024.0;
        power += 1;
    }
    if value >= 99.95 {
        format!("{value:.0} {}", UNITS[power])
    } else {
        format!("{value:.1} {}", UNITS[power])
    }
}
