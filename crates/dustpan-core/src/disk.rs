//! How the engine reads a disk.

use std::io;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub folder: bool,
    pub size: u64,
}

pub trait Disk: Send + Sync {
    /// Entries of a folder. Fails when it cannot be read.
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>>;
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
    Entry {
        name,
        path,
        folder: meta.is_dir(),
        size: if meta.is_dir() { 0 } else { meta.len() },
    }
}

impl Disk for RealDisk {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        let base = format!("{folder}\\");
        std::fs::read_dir(folder)?
            .map(|found| {
                let found = found?;
                let name = found.file_name().to_string_lossy().into_owned();
                let path = format!("{base}{name}");
                Ok(from_metadata(name, path, &found.metadata()?))
            })
            .collect()
    }
}
