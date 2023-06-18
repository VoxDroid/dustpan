//! Sizes in bytes, and how people write them.

/// 1536 -> '1.5 KB'. One decimal.
pub fn show(size: u64) -> String {
    if size < 1024 {
        return format!("{size} B");
    }
    format!("{:.1} KB", size as f64 / 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(show(12), "12 B");
        assert_eq!(show(1536), "1.5 KB");
    }
}
