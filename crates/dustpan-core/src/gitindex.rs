//! Reads git's index, to leave alone what somebody has committed.
//!
//! Git itself is not started: running it inside a folder can run programs that
//! the folder's own settings ask for. The format is described in
//! <https://git-scm.com/docs/index-format>.

use std::io;

use crate::disk::{Disk, Link};
use crate::{paths, sizes::space};

const LIMIT: usize = 256 << 20;

/// Why nothing can be said about what git has.
#[derive(Debug)]
pub enum Error {
    /// An index or a `.git` that cannot be understood.
    Unreadable(String),
    Io(io::Error),
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Unreadable(why) => f.write_str(why),
            Error::Io(error) => f.write_str(&crate::strerror(error)),
        }
    }
}

impl std::error::Error for Error {}

fn unreadable<T>(why: &str) -> Result<T, Error> {
    Err(Error::Unreadable(why.into()))
}

fn number32(data: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

fn zero(data: &[u8], at: usize, end: usize) -> Option<usize> {
    data.get(at..end)?.iter().position(|&b| b == 0).map(|i| i + at)
}

/// All paths in an index file. `hash_size` is 20 for SHA-1 and 32 for SHA-256.
pub fn names(data: &[u8], hash_size: usize) -> Result<Vec<String>, Error> {
    if data.len() < 12 + hash_size || &data[..4] != b"DIRC" {
        return unreadable("not an index");
    }
    let (version, count) = (number32(data, 4), number32(data, 8));
    if !(2..=4).contains(&version) {
        return Err(Error::Unreadable(format!("index version {version}")));
    }
    let end = data.len() - hash_size;
    let mut out: Vec<String> = Vec::new();
    let mut at = 12usize;
    let mut last: Vec<u8> = Vec::new();
    for _ in 0..count {
        let start = at;
        at += 40 + hash_size + 2;
        if at > end {
            return unreadable("cut short");
        }
        let mode = number32(data, start + 24);
        if ![0o4, 0o10, 0o12, 0o16].contains(&(mode >> 12)) {
            return unreadable("a strange file mode");
        }
        let flags = u16::from_be_bytes([data[at - 2], data[at - 1]]);
        if flags & 0x4000 != 0 {
            if version == 2 {
                return unreadable("flags that version 2 does not have");
            }
            at += 2;
        }
        if version == 4 {
            let (strip, after) = number(data, at, end)?;
            at = after;
            let Some(stop) = zero(data, at, end).filter(|_| strip <= last.len() as u64) else {
                return unreadable("a broken name");
            };
            last.truncate(last.len() - strip as usize);
            last.extend_from_slice(&data[at..stop]);
            at = stop + 1;
            out.push(String::from_utf8_lossy(&last).into_owned());
            continue;
        }
        let Some(stop) = zero(data, at, end).filter(|&stop| stop > at) else {
            return unreadable("a broken name");
        };
        out.push(String::from_utf8_lossy(&data[at..stop]).into_owned());
        at = start + (stop - start + 8) / 8 * 8;
    }
    while at < end {
        // Extensions: four letters and a length. Small letters must be understood.
        if at + 8 > end {
            return unreadable("a broken extension");
        }
        let kind = &data[at..at + 4];
        if kind != b"sdir" && !kind[0].is_ascii_uppercase() {
            return unreadable("an extension that must be understood");
        }
        at = at
            .saturating_add(8)
            .saturating_add(number32(data, at + 4) as usize);
    }
    if at != end {
        return unreadable("cut short");
    }
    Ok(out)
}

/// The variable width number that version 4 puts before each name.
fn number(data: &[u8], mut at: usize, end: usize) -> Result<(u64, usize), Error> {
    let mut value: u64 = 0;
    let mut first = true;
    while at < end {
        // Too big to be a length is caught by the caller.
        value = if first {
            0
        } else {
            value.saturating_add(1).saturating_mul(128)
        };
        value = value.saturating_add(u64::from(data[at] & 127));
        first = false;
        at += 1;
        if data[at - 1] & 128 == 0 {
            return Ok((value, at));
        }
    }
    unreadable("a broken number")
}

/// `(top of the work tree, index file)` of the repository around `path`.
pub fn find(disk: &dyn Disk, path: &str) -> Result<Option<(String, String)>, Error> {
    for folder in paths::above(path) {
        let Some(dot) = disk.look(&paths::join(&folder, ".git"))? else {
            continue;
        };
        if dot.folder {
            return Ok(Some((folder, paths::join(&dot.path, "index"))));
        }
        let text = String::from_utf8_lossy(&disk.read(&dot.path, 4096)?).into_owned();
        let text = text.trim_matches(space);
        let Some(there) = text.strip_prefix("gitdir: ").filter(|_| dot.link == Link::Plain) else {
            return unreadable("a .git file that points nowhere");
        };
        let there = paths::tidy(&paths::join(&folder, &there.replace('/', "\\")));
        return Ok(Some((folder, paths::join(&there, "index"))));
    }
    Ok(None)
}

/// True for a repository without a single commit, which has no index yet.
fn new(disk: &dyn Disk, folder: &str) -> Result<bool, Error> {
    let Some(head) = disk.look(&paths::join(folder, "HEAD"))? else {
        return Ok(false);
    };
    if !disk.read(&head.path, 100)?.starts_with(b"ref: ") {
        return Ok(false);
    }
    // Anything ever added or fetched is in `objects`; a new one has two empty folders there.
    let objects = paths::join(folder, "objects");
    if disk.look(&paths::join(folder, "commondir"))?.is_some() || disk.look(&objects)?.is_none() {
        return Ok(false);
    }
    for e in disk.list(&objects)? {
        let empty = e.folder
            && e.link == Link::Plain
            && (e.name == "info" || e.name == "pack")
            && disk.list(&e.path)?.is_empty();
        if !empty {
            return Ok(false);
        }
    }
    Ok(true)
}

/// True when git keeps `path`, or anything below it, in its index.
///
/// Every repository on the way up is asked, not only the nearest one.
pub fn tracked(disk: &dyn Disk, path: &str) -> Result<bool, Error> {
    let mut path = path.to_string();
    loop {
        let Some((top, index)) = find(disk, &path)? else {
            return Ok(false);
        };
        if disk.look(&index)?.is_none() {
            if !new(disk, &paths::parent(&index))? {
                return unreadable("its index is missing");
            }
        } else {
            let data = disk.read(&index, LIMIT)?;
            let known = match names(&data, 20) {
                Ok(known) => known,
                Err(_) => names(&data, 32)?, // repositories that use SHA-256
            };
            let below: String = path.chars().skip(top.chars().count()).collect();
            let here = below.trim_matches('\\').replace('\\', "/").to_lowercase();
            let inside = format!("{here}/");
            let has = |name: String| {
                name == here || name.starts_with(&inside) || name.ends_with('/') && here.starts_with(&name)
            };
            if known.iter().any(|name| has(name.to_lowercase())) {
                return Ok(true);
            }
        }
        path = top;
    }
}
