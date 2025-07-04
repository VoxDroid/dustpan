//! The drives there are, and showing things in Explorer. Nothing here changes anything.

use std::io;

use crate::win;

/// A built-in drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveInfo {
    /// Like `C:\\`
    pub root: String,
    /// The name of the volume; may be empty.
    pub label: String,
    /// Bytes, as this user may use them.
    pub total: u64,
    pub free: u64,
}

/// The built-in drives that can be read. A locked one is left out.
pub fn drives() -> Vec<DriveInfo> {
    win::fixed_drives()
        .into_iter()
        .filter_map(|root| {
            let (total, free) = win::space(&root).ok()?;
            let label = win::volume_label(&root);
            Some(DriveInfo {
                root,
                label,
                total,
                free,
            })
        })
        .collect()
}

/// Open the folder that holds `path` in Explorer, with `path` selected. Nothing is run.
pub fn show_in_explorer(path: &str) -> io::Result<()> {
    win::select_in_explorer(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drive_windows_is_on_is_listed() {
        let system = std::env::var("SystemDrive").unwrap() + "\\";
        let found = drives();
        assert!(found.iter().any(|d| d.root.eq_ignore_ascii_case(&system)));
        assert!(found
            .iter()
            .all(|d| d.root.len() == 3 && d.free <= d.total && d.total > 0));
    }
}
