//! A disk that only exists in memory: the tests use it, and a demo can run on it.

use std::collections::BTreeMap;
use std::io;

use crate::disk::{Disk, Entry, Link};
use crate::paths;

#[derive(Debug)]
pub struct MemoryDisk {
    /// Everything there is, by the key of its path.
    nodes: BTreeMap<String, Entry>,
    now: f64,
}

impl MemoryDisk {
    fn add(&mut self, path: &str, folder: bool, link: Link, size: u64) {
        let key = paths::key(path);
        if self.nodes.contains_key(&key) {
            return;
        }
        let entry = Entry {
            name: paths::name(path).to_string(),
            path: path.to_string(),
            folder,
            link,
            size,
            changed: self.now,
        };
        self.nodes.insert(key, entry);
        let up = paths::parent(path);
        if up != path {
            self.add(&up, true, Link::Plain, 0);
        }
    }
}

fn missing() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "No such file or folder")
}

impl MemoryDisk {
    /// `now` is the moment ages are counted back from.
    pub fn new(now: f64) -> Self {
        MemoryDisk {
            nodes: BTreeMap::new(),
            now,
        }
    }

    /// A file of this size, without contents.
    pub fn file(&mut self, path: &str, size: u64) {
        self.add(path, false, Link::Plain, size);
    }

    pub fn folder(&mut self, path: &str) {
        self.add(path, true, Link::Plain, 0);
    }

    pub fn link(&mut self, path: &str) {
        self.add(path, true, Link::Link, 0);
    }
}

impl Disk for MemoryDisk {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        let key = paths::key(folder);
        if !self
            .nodes
            .get(&key)
            .is_some_and(|e| e.folder && e.link == Link::Plain)
        {
            return Err(missing());
        }
        Ok(self
            .nodes
            .iter()
            .filter(|(k, e)| **k != key && paths::key(&paths::parent(&e.path)) == key)
            .map(|(_, e)| e.clone())
            .collect())
    }

    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        Ok(self.nodes.get(&paths::key(path)).cloned())
    }
}
