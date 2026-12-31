//! How the engine reads a disk. `RealDisk` is the computer's, `MemoryDisk` a made-up one.

use std::io::{self, Read};

use serde::Serialize;

use crate::{paths, win};

/// Offline, or fetched as soon as somebody opens or reads it.
const CLOUD: u32 = 0x1000 | 0x0004_0000 | 0x0040_0000;
const FOLDER: u32 = 0x10;
const REPARSE: u32 = 0x400;
const SYMLINK: u32 = 0xA000_000C;
const MOUNT_POINT: u32 = 0xA000_0003;
const FIXED: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    /// A plain file or folder.
    Plain,
    /// A symbolic link or a junction.
    Link,
    /// Cloud files and other things that only look like files.
    Special,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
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

/// Which file or folder something is, whatever it is called.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Identity(pub u64, pub u128);

pub trait Disk: Send + Sync {
    /// Entries of a folder. Fails when it cannot be read.
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>>;
    /// The Entry for one path, or None when nothing is there.
    fn look(&self, path: &str) -> io::Result<Option<Entry>>;
    /// The first `limit` bytes of a file.
    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>>;
    fn identity(&self, path: &str) -> io::Result<Identity>;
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
        win::show_cloud_files();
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
fn entry(name: String, path: String, raw: &win::Raw) -> Entry {
    let mut link = Link::Plain;
    if raw.attributes & REPARSE != 0 {
        link = if raw.tag == SYMLINK || raw.tag == MOUNT_POINT {
            Link::Link
        } else {
            Link::Special
        };
    }
    if raw.attributes & CLOUD != 0 && link == Link::Plain {
        link = Link::Special;
    }
    let folder = raw.attributes & FOLDER != 0;
    let born = seconds(raw.created);
    let size = if folder || link != Link::Plain {
        0
    } else {
        raw.size
    };
    Entry {
        name,
        path,
        folder,
        link,
        size,
        changed: seconds(raw.written).max(born),
        born,
    }
}

/// Names with these cannot exist, and a search would read them as patterns.
fn pattern_like(path: &str) -> bool {
    paths::narrow(path).chars().any(|c| "*?<>\"".contains(c))
}

impl Disk for RealDisk {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        if pattern_like(folder) {
            return Err(io::Error::from_raw_os_error(123));
        }
        let base = format!("{}\\", folder.trim_end_matches('\\'));
        let pattern = format!("{}\\*", paths::wide(folder).trim_end_matches('\\'));
        Ok(win::search(&pattern)?
            .iter()
            .map(|raw| match String::from_utf16(&raw.name) {
                Ok(name) => entry(name.clone(), format!("{base}{name}"), raw),
                // A name that is not valid text: whatever holds it is left alone.
                Err(_) => {
                    let name = String::from_utf16_lossy(&raw.name);
                    let mut odd = entry(name.clone(), format!("{base}{name}"), raw);
                    (odd.link, odd.size) = (Link::Special, 0);
                    odd
                }
            })
            .collect())
    }

    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        match win::stat(&paths::wide(path)) {
            Ok(raw) => Ok(Some(entry(paths::name(path).to_string(), path.to_string(), &raw))),
            // Nothing there, or a file where a folder was meant.
            Err(error) if matches!(error.raw_os_error(), Some(2 | 3 | 267)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>> {
        let file = std::fs::File::open(paths::wide(path))?;
        // Asking for more than there is would reserve memory for all of it.
        let length = file.metadata()?.len().min(limit as u64);
        let mut data = Vec::with_capacity(length as usize);
        file.take(length).read_to_end(&mut data)?;
        Ok(data)
    }

    fn identity(&self, path: &str) -> io::Result<Identity> {
        let (volume, file) = win::identity(&paths::wide(path))?;
        Ok(Identity(volume, file))
    }

    fn is_local(&self, path: &str) -> bool {
        let root: String = path.chars().take(3).collect();
        win::drive_type(&root) == FIXED
    }

    fn real(&self, path: &str) -> io::Result<String> {
        win::final_path(&paths::wide(path))
    }
}

/// Where a path really leads, as far as it exists; like Python's `os.path.realpath`.
pub fn real_path(path: &str) -> String {
    let mut full = paths::tidy(path);
    if !paths::lettered(&full)
        && !full.starts_with("\\\\")
        && let Ok(here) = std::env::current_dir()
    {
        full = paths::tidy(&paths::join(&here.to_string_lossy(), &full));
    }
    let mut tail: Vec<String> = Vec::new();
    loop {
        let spelled = if full.len() < 248 {
            full.clone()
        } else {
            paths::wide(&full)
        };
        if let Ok(real) = win::final_path(&spelled) {
            full = real
                .strip_prefix("UNC\\")
                .map_or_else(|| real.clone(), |share| format!("\\\\{share}"));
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
    fn a_path_from_here_is_made_whole() {
        // Only looked at; there is no such thing here.
        let real = real_path("dustpan-no-such-thing");
        assert!(paths::lettered(&real) || real.starts_with("\\\\"), "{real}");
        assert!(real.ends_with("\\dustpan-no-such-thing"));
    }

    #[test]
    fn cloud_files_are_special() {
        let raw = win::Raw {
            name: Vec::new(),
            attributes: 0x0040_0020,
            tag: 0,
            size: 5,
            written: 0,
            created: 0,
        };
        assert_eq!(entry("x".into(), "D:\\x".into(), &raw).link, Link::Special);
    }

    #[test]
    fn links_and_other_reparse_points() {
        let raw = |tag| win::Raw {
            name: Vec::new(),
            attributes: 0x410,
            tag,
            size: 0,
            written: 0,
            created: 0,
        };
        assert_eq!(
            entry("x".into(), "D:\\x".into(), &raw(MOUNT_POINT)).link,
            Link::Link
        );
        assert_eq!(entry("x".into(), "D:\\x".into(), &raw(SYMLINK)).link, Link::Link);
        assert_eq!(
            entry("x".into(), "D:\\x".into(), &raw(0x8000_001B)).link,
            Link::Special
        );
    }
}
