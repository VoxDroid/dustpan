//! How the engine reads a disk. `RealDisk` is the computer's, `MemoryDisk` a made-up one.

use std::io::{self, Read};

use crate::{paths, win};

/// Offline, or fetched as soon as somebody opens or reads it.
const CLOUD: u32 = 0x1000 | 0x0004_0000 | 0x0040_0000;
const FOLDER: u32 = 0x10;
const REPARSE: u32 = 0x400;
const FIXED: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// A plain file or folder.
    Plain,
    /// A symbolic link or a junction.
    Link,
    /// Cloud files and other things that only look like files.
    Special,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub folder: bool,
    pub link: Link,
    pub size: u64,
    /// Written or created, whichever is later, in seconds since 1970.
    pub changed: f64,
    pub born: f64,
}

pub trait Disk: Send + Sync {
    /// Entries of a folder. Fails when it cannot be read.
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>>;
    /// The Entry for one path, or None when nothing is there.
    fn look(&self, path: &str) -> io::Result<Option<Entry>>;
    /// The first `limit` bytes of a file.
    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>>;
    /// True on a drive that is built in, not a stick or a share.
    fn is_local(&self, path: &str) -> bool;
    /// The path Windows itself uses for this. Another one means a second name.
    fn real(&self, path: &str) -> io::Result<String>;
}

/// The computer's own disks. Links are never followed.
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

fn seconds(ticks: u64) -> f64 {
    let since = i128::from(ticks) - 116_444_736_000_000_000;
    since.div_euclid(10_000_000) as f64 + since.rem_euclid(10_000_000) as f64 * 1e-7
}

/// An Entry from what Windows says about a file, without following links.
fn entry(name: String, path: String, attributes: u32, size: u64, written: u64, created: u64) -> Entry {
    let mut link = Link::Plain;
    if attributes & REPARSE != 0 {
        link = Link::Link;
    }
    if attributes & CLOUD != 0 && link == Link::Plain {
        link = Link::Special;
    }
    let folder = attributes & FOLDER != 0;
    let born = seconds(created);
    let size = if folder || link != Link::Plain { 0 } else { size };
    Entry {
        name,
        path,
        folder,
        link,
        size,
        changed: seconds(written).max(born),
        born,
    }
}

/// The Entry of what the standard library read.
fn from_metadata(name: String, path: String, meta: &std::fs::Metadata) -> Entry {
    use std::os::windows::fs::MetadataExt;
    entry(
        name,
        path,
        meta.file_attributes(),
        meta.file_size(),
        meta.last_write_time(),
        meta.creation_time(),
    )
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
        match win::stat(path) {
            Ok(raw) => Ok(Some(entry(
                paths::name(path).to_string(),
                path.to_string(),
                raw.attributes,
                raw.size,
                raw.written,
                raw.created,
            ))),
            // Nothing there, or a file where a folder was meant.
            Err(error) if matches!(error.raw_os_error(), Some(2 | 3 | 267)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>> {
        let file = std::fs::File::open(path)?;
        let mut data = Vec::with_capacity(limit);
        file.take(limit as u64).read_to_end(&mut data)?;
        Ok(data)
    }

    fn is_local(&self, path: &str) -> bool {
        let root: String = path.chars().take(3).collect();
        win::drive_type(&root) == FIXED
    }

    fn real(&self, path: &str) -> io::Result<String> {
        win::final_path(path)
    }
}

/// Where a path really leads, as far as it exists; like Python's `os.path.realpath`.
pub fn real_path(path: &str) -> String {
    let mut full = paths::tidy(path);
    if !paths::lettered(&full) && !full.starts_with("\\\\") {
        if let Ok(here) = std::env::current_dir() {
            full = paths::tidy(&paths::join(&here.to_string_lossy(), &full));
        }
    }
    let mut tail: Vec<String> = Vec::new();
    loop {
        if let Ok(real) = win::final_path(&full) {
            full = real;
            break;
        }
        let up = paths::parent(&full);
        if up == full {
            break;
        }
        tail.push(paths::name(&full).to_string());
        full = up;
    }
    for name in tail.iter().rev() {
        full = paths::join(&full, name);
    }
    paths::tidy(&full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_files_are_special() {
        assert_eq!(
            entry("x".into(), "D:\\x".into(), 0x0040_0020, 5, 0, 0).link,
            Link::Special
        );
    }
}
