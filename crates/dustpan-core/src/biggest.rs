//! What takes the most space in a folder, whether it can be cleaned or not.

use std::sync::atomic::AtomicBool;

use crate::disk::Disk;
use crate::measure::measure_until;
use crate::watch::Cancelled;

/// One line of `top`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    pub size: u64,
    pub folder: bool,
}

/// Everything directly in `root` with all that is in it, largest first.
pub fn list(
    disk: &dyn Disk,
    root: &str,
    progress: &dyn Fn(&str),
    cancel: &AtomicBool,
) -> Result<Vec<Line>, Cancelled> {
    let mut lines = Vec::new();
    for entry in disk.list(root).unwrap_or_default() {
        progress(&entry.path);
        lines.push(Line {
            size: measure_until(disk, &entry, cancel)?.size,
            folder: entry.folder,
            name: entry.name,
        });
    }
    lines.sort_by_cached_key(|line| (std::cmp::Reverse(line.size), line.name.to_lowercase()));
    Ok(lines)
}
