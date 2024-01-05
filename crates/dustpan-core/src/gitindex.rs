//! Reads git's index, to leave alone what somebody has committed.
//!
//! Git itself is not started: running it inside a folder can run programs that
//! the folder's own settings ask for. The format is described in
//! <https://git-scm.com/docs/index-format>.

use std::io;

/// The length of a SHA-1 hash.
const HASH: usize = 20;

/// An index or a `.git` that cannot be understood counts as one that cannot be read.
fn unreadable<T>(why: impl Into<String>) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::InvalidData, why.into()))
}

fn number32(data: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

/// All paths in an index file of version 2.
pub fn names(data: &[u8]) -> io::Result<Vec<String>> {
    if data.len() < 12 + HASH || &data[..4] != b"DIRC" {
        return unreadable("not an index");
    }
    let (version, count) = (number32(data, 4), number32(data, 8));
    if version != 2 {
        return unreadable(format!("index version {version}"));
    }
    let mut out = Vec::new();
    let mut at = 12;
    for _ in 0..count {
        // What git knows about the file, its hash and two bytes of flags come first.
        let name = at + 40 + HASH + 2;
        let Some(length) = data[name..].iter().position(|&b| b == 0) else {
            return unreadable("a broken name");
        };
        out.push(String::from_utf8_lossy(&data[name..name + length]).into_owned());
        // Each entry is filled up with zeros to a multiple of eight.
        at += (name + length - at + 8) / 8 * 8;
    }
    Ok(out)
}
