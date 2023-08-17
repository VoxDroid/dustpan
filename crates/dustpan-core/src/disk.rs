//! How the engine reads a disk.

use std::io;

use crate::paths;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub folder: bool,
    pub size: u64,
    /// Last written, in seconds since 1970.
    pub changed: f64,
}

pub trait Disk: Send + Sync {
    /// Entries of a folder. Fails when it cannot be read.
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>>;
    /// The Entry for one path, or None when nothing is there.
    fn look(&self, path: &str) -> io::Result<Option<Entry>>;
}

/// The computer's own disks.
#[derive(Debug, Clone, Copy)]
pub struct RealDisk(());

impl RealDisk {
    #[must_use]
    pub fn new() -> Self {
        RealDisk(())
    }
}

impl Default for RealDisk {
    fn default() -> Self {
        Self::new()
    }
}

/// An Entry of what the standard library read.
fn from_metadata(name: String, path: String, meta: &std::fs::Metadata) -> Entry {
    let changed = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0.0, |since| since.as_secs_f64());
    Entry {
        name,
        path,
        folder: meta.is_dir(),
        size: if meta.is_dir() { 0 } else { meta.len() },
        changed,
    }
}

impl Disk for RealDisk {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        let base = format!("{}\\", folder.trim_end_matches('\\'));
        std::fs::read_dir(folder)?
            .map(|found| {
                let found = found?;
                let name = found.file_name().to_string_lossy().into_owned();
                let path = format!("{base}{name}");
                Ok(from_metadata(name, path, &found.metadata()?))
            })
            .collect()
    }

    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        match std::fs::metadata(path) {
            Ok(meta) => Ok(Some(from_metadata(
                paths::name(path).to_string(),
                path.to_string(),
                &meta,
            ))),
            // Nothing there, or a file where a folder was meant.
            Err(error) if matches!(error.raw_os_error(), Some(2 | 3 | 267)) => Ok(None),
            Err(error) => Err(error),
        }
    }
}
