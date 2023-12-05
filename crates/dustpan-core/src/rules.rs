//! What can go, and the evidence for it.
//!
//! A name alone is never enough: a folder also has to show that it is what it is
//! called.

use std::io;

use crate::disk::Disk;
use crate::paths;

/// True for a Rust build: a folder called target, with a Cargo.toml next to it and
/// the note cargo leaves inside.
pub fn rust_build(disk: &dyn Disk, path: &str) -> io::Result<bool> {
    Ok(paths::name(path) == "target"
        && has(disk, &paths::parent(path), "Cargo.toml")?
        && has(disk, path, ".rustc_info.json")?)
}

/// Is there a file of this name directly in the folder?
fn has(disk: &dyn Disk, folder: &str, name: &str) -> io::Result<bool> {
    Ok(disk.list(folder)?.iter().any(|e| !e.folder && e.name == name))
}
