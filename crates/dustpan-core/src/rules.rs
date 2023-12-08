//! What can go, and the evidence for it.
//!
//! A name alone is never enough: a folder also has to show that it is what it is
//! called.

use std::io;

use crate::disk::{Disk, Entry};
use crate::examine::Evidence;
use crate::paths;

/// The evidence that `path` is a Rust build, or why it is not taken for one: the
/// name target, a Cargo.toml next to it and the note cargo leaves inside.
pub fn rust_build(disk: &dyn Disk, path: &str) -> io::Result<Result<Vec<Evidence>, String>> {
    if paths::name(path) != "target" {
        return Ok(Err("another name".into()));
    }
    let Some(project) = file(disk, &paths::parent(path), "Cargo.toml")? else {
        return Ok(Err("no Cargo.toml next to it".into()));
    };
    let Some(note) = file(disk, path, ".rustc_info.json")? else {
        return Ok(Err("no .rustc_info.json in it".into()));
    };
    Ok(Ok(vec![
        Evidence {
            text: "Cargo.toml next to it".into(),
            file: Some(project.name),
        },
        Evidence {
            text: ".rustc_info.json in it".into(),
            file: Some(note.name),
        },
    ]))
}

/// The file of this name directly in a folder.
fn file(disk: &dyn Disk, folder: &str, name: &str) -> io::Result<Option<Entry>> {
    Ok(disk
        .list(folder)?
        .into_iter()
        .find(|e| !e.folder && e.name == name))
}
