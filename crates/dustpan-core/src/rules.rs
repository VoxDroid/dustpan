//! What can go, and the evidence each kind needs.
//!
//! A name alone is never enough: every rule also asks for evidence in or next to
//! the folder.

use std::io;

use crate::disk::{Disk, Entry};
use crate::examine::Evidence;
use crate::paths;

#[derive(Debug)]
enum Test {
    Beside(&'static [&'static str]),
    Inside(&'static [&'static str]),
}

#[derive(Debug)]
pub struct Need {
    /// What must be there.
    pub text: &'static str,
    /// What to say when it is not.
    pub lacking: &'static str,
    test: Test,
}

fn files(entries: &[Entry]) -> impl Iterator<Item = &Entry> + Clone {
    entries.iter().filter(|e| !e.folder)
}

/// The first of the wanted names that is among these.
fn named<'e>(among: impl Iterator<Item = &'e Entry> + Clone, wanted: &[&str]) -> Option<&'e Entry> {
    wanted
        .iter()
        .find_map(|&name| among.clone().find(|e| e.name == name))
}

fn seen(text: &str, file: Option<&Entry>) -> Option<Evidence> {
    Some(Evidence {
        text: text.to_string(),
        file: file.map(|e| e.name.clone()),
    })
}

impl Need {
    fn met(&self, disk: &dyn Disk, path: &str) -> io::Result<Option<Evidence>> {
        let text = self.text;
        Ok(match self.test {
            Test::Beside(names) => {
                named(files(&disk.list(&paths::parent(path))?), names).and_then(|e| seen(text, Some(e)))
            }
            Test::Inside(names) => named(files(&disk.list(path)?), names).and_then(|e| seen(text, Some(e))),
        })
    }
}

const RUST_BUILD: [Need; 2] = [
    Need {
        text: "Cargo.toml next to it",
        lacking: "no Cargo.toml next to it",
        test: Test::Beside(&["Cargo.toml"]),
    },
    Need {
        text: ".rustc_info.json in it",
        lacking: "no .rustc_info.json in it",
        test: Test::Inside(&[".rustc_info.json"]),
    },
];

/// The evidence that `path` is a Rust build, or why it is not taken for one.
pub fn rust_build(disk: &dyn Disk, path: &str) -> io::Result<Result<Vec<Evidence>, String>> {
    if paths::name(path) != "target" {
        return Ok(Err("another name".into()));
    }
    let mut found = Vec::new();
    for need in &RUST_BUILD {
        match need.met(disk, path)? {
            Some(evidence) => found.push(evidence),
            None => return Ok(Err(need.lacking.to_string())),
        }
    }
    Ok(Ok(found))
}
