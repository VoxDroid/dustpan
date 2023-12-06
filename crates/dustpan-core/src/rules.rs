//! What can go, and the evidence for it.
//!
//! A name alone is never enough: a folder also has to show that it is what it is
//! called.

use std::io;

use crate::disk::Disk;
use crate::paths;

/// What shows that `path` is a Rust build, or why it is not taken for one: the name
/// target, a Cargo.toml next to it and the note cargo leaves inside.
pub fn rust_build(disk: &dyn Disk, path: &str) -> io::Result<Result<Vec<&'static str>, String>> {
    if paths::name(path) != "target" {
        return Ok(Err("another name".into()));
    }
    if !has(disk, &paths::parent(path), "Cargo.toml")? {
        return Ok(Err("no Cargo.toml next to it".into()));
    }
    if !has(disk, path, ".rustc_info.json")? {
        return Ok(Err("no .rustc_info.json in it".into()));
    }
    Ok(Ok(vec!["Cargo.toml next to it", ".rustc_info.json in it"]))
}

/// Is there a file of this name directly in the folder?
fn has(disk: &dyn Disk, folder: &str, name: &str) -> io::Result<bool> {
    Ok(disk.list(folder)?.iter().any(|e| !e.folder && e.name == name))
}
