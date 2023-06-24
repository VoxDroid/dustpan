//! Sizes in bytes, and how people write them.

const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

/// 1536 -> '1.5 KB'. One decimal.
pub fn show(size: u64) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    let mut value = size as f64 / 1024.0;
    let mut power = 1;
    while power < UNITS.len() - 1 && value >= 1024.0 {
        value /= 1024.0;
        power += 1;
    }
    format!("{value:.1} {}", UNITS[power])
}
