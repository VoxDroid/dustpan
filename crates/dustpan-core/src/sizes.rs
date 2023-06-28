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
