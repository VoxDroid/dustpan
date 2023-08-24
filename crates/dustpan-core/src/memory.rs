//! A disk that only exists in memory: the tests use it, and a demo can run on it.

use std::collections::BTreeMap;
use std::io;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::disk::{Disk, Entry, Link};
use crate::paths;

#[derive(Debug, Default)]
struct State {
    /// Everything there is, by the key of its path.
    nodes: BTreeMap<String, Entry>,
}

#[derive(Debug)]
pub struct MemoryDisk {
    state: RwLock<State>,
    now: f64,
}

impl State {
    fn add(&mut self, now: f64, path: &str, folder: bool, link: Link, size: u64) {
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
            changed: now,
        };
        self.nodes.insert(key, entry);
        let up = paths::parent(path);
        if up != path {
            self.add(now, &up, true, Link::Plain, 0);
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
            state: RwLock::default(),
            now,
        }
    }

    fn read_state(&self) -> RwLockReadGuard<'_, State> {
        self.state.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self) -> RwLockWriteGuard<'_, State> {
        self.state.write().unwrap_or_else(PoisonError::into_inner)
    }

    fn add(&self, path: &str, folder: bool, link: Link, size: u64) {
        self.write().add(self.now, path, folder, link, size);
    }

    /// A file of this size, without contents.
    pub fn file(&self, path: &str, size: u64) {
        self.add(path, false, Link::Plain, size);
    }

    pub fn folder(&self, path: &str) {
        self.add(path, true, Link::Plain, 0);
    }

    pub fn link(&self, path: &str) {
        self.add(path, true, Link::Link, 0);
    }
}

impl Disk for MemoryDisk {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        let state = self.read_state();
        let key = paths::key(folder);
        if !state
            .nodes
            .get(&key)
            .is_some_and(|e| e.folder && e.link == Link::Plain)
        {
            return Err(missing());
        }
        Ok(state
            .nodes
            .iter()
            .filter(|(k, e)| **k != key && paths::key(&paths::parent(&e.path)) == key)
            .map(|(_, e)| e.clone())
            .collect())
    }

    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        Ok(self.read_state().nodes.get(&paths::key(path)).cloned())
    }
}
