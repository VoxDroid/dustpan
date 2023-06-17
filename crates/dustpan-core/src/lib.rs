//! Tells what on a Windows drive can go, and why.

/// 1536 -> '1 KB'.
pub fn show_size(size: u64) -> String {
    if size < 1024 {
        format!("{size} B")
    } else {
        format!("{} KB", size / 1024)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(show_size(12), "12 B");
        assert_eq!(show_size(1536), "1 KB");
    }
}
