//! Reads git's index, to leave alone what somebody has committed.
//!
//! Git itself is not started: running it inside a folder can run programs that
//! the folder's own settings ask for. The format is described in
//! <https://git-scm.com/docs/index-format>.

use std::io;

use crate::disk::Disk;
use crate::paths;

/// The length of a SHA-1 hash.
const HASH: usize = 20;

/// An index or a `.git` that cannot be understood counts as one that cannot be read.
fn unreadable<T>(why: impl Into<String>) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::InvalidData, why.into()))
}

fn number32(data: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

fn zero(data: &[u8], at: usize, end: usize) -> Option<usize> {
    data.get(at..end)?.iter().position(|&b| b == 0).map(|i| i + at)
}

/// All paths in an index file.
pub fn names(data: &[u8]) -> io::Result<Vec<String>> {
    if data.len() < 12 + HASH || &data[..4] != b"DIRC" {
        return unreadable("not an index");
    }
    let (version, count) = (number32(data, 4), number32(data, 8));
    if version != 2 {
        return unreadable(format!("index version {version}"));
    }
    let end = data.len() - HASH;
    let mut out: Vec<String> = Vec::new();
    let mut at = 12usize;
    for _ in 0..count {
        let start = at;
        at += 40 + HASH + 2;
        if at > end {
            return unreadable("cut short");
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
        if !kind[0].is_ascii_uppercase() {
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

/// `(top of the work tree, index file)` of the repository around `path`.
pub fn find(disk: &dyn Disk, path: &str) -> io::Result<Option<(String, String)>> {
    for folder in paths::above(path) {
        let Some(dot) = disk.look(&paths::join(&folder, ".git"))? else {
            continue;
        };
        if !dot.folder {
            return unreadable("a .git that is a file");
        }
        return Ok(Some((folder, paths::join(&dot.path, "index"))));
    }
    Ok(None)
}

/// True when git keeps `path`, or anything below it, in its index.
pub fn tracked(disk: &dyn Disk, path: &str) -> io::Result<bool> {
    let Some((top, index)) = find(disk, path)? else {
        return Ok(false);
    };
    if disk.look(&index)?.is_none() {
        return unreadable("its index is missing");
    }
    let data = disk.read(&index, usize::MAX)?;
    let known = names(&data)?;
    let below: String = path.chars().skip(top.chars().count()).collect();
    let here = below.trim_matches('\\').replace('\\', "/");
    let inside = format!("{here}/");
    let has = |name: &String| *name == here || name.starts_with(&inside);
    Ok(known.iter().any(has))
}
