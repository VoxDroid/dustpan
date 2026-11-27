//! The drives there are, and showing things in Explorer. Nothing here changes anything.

use std::io;

use serde::Serialize;

use crate::{paths, win};

/// A built-in drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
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

/// Only a full path on a drive: the shell also takes names for things that are no files.
fn plain(path: &str) -> io::Result<()> {
    if paths::lettered(path) && paths::tidy(path) == path {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a full path on a drive",
        ))
    }
}

/// Open the folder that holds `path` in Explorer, with `path` selected. Nothing is run.
pub fn show_in_explorer(path: &str) -> io::Result<()> {
    plain(path)?;
    win::select_in_explorer(path)
}

/// Open the Recycle Bin in Explorer.
pub fn open_recycle_bin() -> io::Result<()> {
    win::open_shell_folder("shell:RecycleBinFolder")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drive_windows_is_on_is_listed() {
        let system = std::env::var("SystemDrive").unwrap() + "\\";
        let found = drives();
        assert!(found.iter().any(|d| d.root.eq_ignore_ascii_case(&system)));
        assert!(
            found
                .iter()
                .all(|d| d.root.len() == 3 && d.free <= d.total && d.total > 0)
        );
    }

    #[test]
    fn only_full_paths_are_shown() {
        for path in [
            "",
            "x",
            "shell:RecycleBinFolder",
            "\\\\server\\share",
            "C:/a",
            "C:\\a\\..\\b",
        ] {
            assert!(show_in_explorer(path).is_err(), "{path}");
        }
    }

    /// Stops short of opening a window.
    #[test]
    fn the_shell_knows_what_it_is_asked_for() {
        let here = std::env::temp_dir();
        assert!(win::shell_knows(&crate::disk::real_path(here.to_str().unwrap())).unwrap());
        assert!(win::shell_knows("shell:RecycleBinFolder").unwrap());
        assert!(win::shell_knows("C:\\dustpan-nothing-here\\nothing").is_err());
        assert!(show_in_explorer("C:\\dustpan-nothing-here\\nothing").is_err());
    }
}
