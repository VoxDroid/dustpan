//! A made-up computer to go with `MemoryDisk`, as in the reference tests.
#![allow(dead_code)]

use dustpan_core::MemoryDisk;

pub const NOW: f64 = 1_600_000_000.0;
pub const DAY: f64 = 86400.0;

pub enum What<'a> {
    Size(u64),
    Text(&'a str),
}

/// A disk with these files; folders follow from them.
pub fn disk<S: AsRef<str>>(files: &[(S, What)]) -> MemoryDisk {
    let disk = MemoryDisk::new(NOW);
    for (path, what) in files {
        match what {
            What::Size(size) => disk.file(path.as_ref(), *size),
            What::Text(text) => disk.file_with(path.as_ref(), text.as_bytes()),
        }
    }
    disk
}

/// Files of one byte each.
pub fn small<S: AsRef<str>>(paths: &[S]) -> MemoryDisk {
    let disk = MemoryDisk::new(NOW);
    for path in paths {
        disk.file(path.as_ref(), 1);
    }
    disk
}
