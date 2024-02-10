//! What can go, and the evidence each kind needs.
//!
//! A name alone is never enough: every rule also asks for evidence in or next to
//! the folder. Each rule names the page or the source it rests on.

use std::cell::OnceCell;
use std::io;
use std::sync::OnceLock;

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
    test: Test,
}

#[derive(Debug)]
pub struct Rule {
    pub key: &'static str,
    pub title: &'static str,
    /// Folder names it can apply to; empty means any.
    pub names: &'static [&'static str],
    pub needs: Vec<Need>,
    pub rebuild: &'static str,
    pub source: &'static str,
}

impl Rule {
    pub fn fits(&self, name: &str) -> bool {
        self.names.is_empty() || self.names.contains(&name)
    }

    /// The evidence, or the reason of the first piece that is not there.
    pub fn check(&self, look: &Look) -> io::Result<Result<Vec<Evidence>, String>> {
        let mut found = Vec::new();
        for need in &self.needs {
            match need.met(look)? {
                Some(evidence) => found.push(evidence),
                None => return Ok(Err(format!("no {}", need.text))),
            }
        }
        Ok(Ok(found))
    }

    /// The first piece of evidence that is not there.
    pub fn missing(&self, look: &Look) -> io::Result<Option<String>> {
        Ok(self.check(look)?.err())
    }
}

/// What there is to see around one path. Reads only what is asked for.
pub struct Look<'a> {
    pub disk: &'a dyn Disk,
    pub path: String,
    inside: OnceCell<Vec<Entry>>,
    beside: OnceCell<std::sync::Arc<Vec<Entry>>>,
}

impl std::fmt::Debug for Look<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Look")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl<'a> Look<'a> {
    pub fn new(disk: &'a dyn Disk, path: &str) -> Self {
        Look {
            disk,
            path: path.to_string(),
            inside: OnceCell::new(),
            beside: OnceCell::new(),
        }
    }

    pub fn inside(&self) -> io::Result<&[Entry]> {
        if self.inside.get().is_none() {
            let found = self.disk.list(&self.path)?;
            let _ = self.inside.set(found);
        }
        Ok(self.inside.get().map_or(&[], Vec::as_slice))
    }

    pub fn beside(&self) -> io::Result<&[Entry]> {
        if self.beside.get().is_none() {
            let found = self.disk.list(&paths::parent(&self.path))?;
            let _ = self.beside.set(found.into());
        }
        Ok(self.beside.get().map_or(&[], |v| v.as_slice()))
    }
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
    fn met(&self, look: &Look) -> io::Result<Option<Evidence>> {
        let text = self.text;
        Ok(match self.test {
            Test::Beside(names) => named(files(look.beside()?), names).and_then(|e| seen(text, Some(e))),
            Test::Inside(names) => named(files(look.inside()?), names).and_then(|e| seen(text, Some(e))),
        })
    }
}

const CARGO_CLEAN: &str = "https://doc.rust-lang.org/cargo/commands/cargo-clean.html";

fn all() -> Vec<Rule> {
    vec![Rule {
        key: "rust-target",
        title: "Rust build",
        names: &["target"],
        needs: vec![
            Need {
                text: "Cargo.toml next to it",
                test: Test::Beside(&["Cargo.toml"]),
            },
            Need {
                text: ".rustc_info.json in it",
                test: Test::Inside(&[".rustc_info.json"]),
            },
        ],
        rebuild: "cargo build",
        source: CARGO_CLEAN,
    }]
}

/// Every rule there is, in the order they are asked.
pub fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(all)
}

pub fn by_key(key: &str) -> Option<&'static Rule> {
    rules().iter().find(|rule| rule.key == key)
}
