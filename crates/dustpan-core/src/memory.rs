//! A disk that only exists in memory: the tests use it, and a demo can run on it.
//! It is also its own `Hands`, so that cleaning it changes it and nothing else.

use std::collections::{HashMap, HashSet};
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::ages::DAY;
use crate::disk::{Disk, Entry, Identity, Link};
use crate::paths;
use crate::recycle::{Hands, NotRecycled, RecycleError};

#[derive(Debug, Clone)]
struct Node {
    entry: Entry,
    id: u128,
    data: std::sync::Arc<[u8]>,
    /// Somebody said how old this one is.
    aged: bool,
}

#[derive(Debug, Default)]
struct State {
    nodes: HashMap<String, Node>,
    /// The keys of what is directly in each folder, in the order it was added.
    below: HashMap<String, Vec<String>>,
    locked: HashSet<String>,
    aliases: HashMap<String, String>,
    next: u128,
    /// The age in days of folders that nobody gave one.
    folder_age: Option<f64>,
}

#[derive(Debug)]
pub struct MemoryDisk {
    state: RwLock<State>,
    number: u64,
    now: f64,
}

static DISKS: AtomicU64 = AtomicU64::new(1);
/// How old things are, in days, when nothing else is said.
const AGE: f64 = 100.0;

/// The moment this many days before `now`.
fn before(now: f64, days: f64) -> f64 {
    now - days * DAY as f64
}

impl State {
    fn add(&mut self, now: f64, path: &str, folder: bool, link: Link, size: u64, data: &[u8]) {
        let key = paths::key(path);
        if self.nodes.contains_key(&key) {
            return;
        }
        self.next += 1;
        let age = self
            .folder_age
            .filter(|_| folder && link == Link::Plain)
            .unwrap_or(AGE);
        let entry = Entry {
            name: paths::name(path).to_string(),
            path: path.to_string(),
            folder,
            link,
            size,
            changed: before(now, age),
            born: 0.0,
        };
        self.nodes.insert(
            key.clone(),
            Node {
                entry,
                id: self.next,
                data: data.into(),
                aged: false,
            },
        );
        if folder && link == Link::Plain {
            self.below.entry(key.clone()).or_default();
        }
        let up = paths::parent(path);
        if up != path {
            self.add(now, &up, true, Link::Plain, 0, &[]);
            self.below.entry(paths::key(&up)).or_default().push(key);
        }
    }

    /// Take one thing and all below it out, and give it back.
    fn take(&mut self, path: &str) -> Vec<(String, Node)> {
        let key = paths::key(path);
        let mut out = Vec::new();
        let mut todo = vec![key.clone()];
        while let Some(key) = todo.pop() {
            todo.extend(self.below.remove(&key).unwrap_or_default());
            if let Some(node) = self.nodes.remove(&key) {
                out.push((key, node));
            }
        }
        if let Some(inside) = self.below.get_mut(&paths::key(&paths::parent(path))) {
            inside.retain(|k| *k != key);
        }
        out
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
            number: DISKS.fetch_add(1, Ordering::Relaxed),
            now,
        }
    }

    fn read_state(&self) -> RwLockReadGuard<'_, State> {
        self.state.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self) -> RwLockWriteGuard<'_, State> {
        self.state.write().unwrap_or_else(PoisonError::into_inner)
    }

    fn add(&self, path: &str, folder: bool, link: Link, size: u64, data: &[u8]) {
        self.write().add(self.now, path, folder, link, size, data);
    }

    /// A file of this size, without contents.
    pub fn file(&self, path: &str, size: u64) {
        self.add(path, false, Link::Plain, size, &[]);
    }

    /// A file with these contents.
    pub fn file_with(&self, path: &str, data: &[u8]) {
        self.add(path, false, Link::Plain, data.len() as u64, data);
    }

    /// A file that says it has this size, whatever the length of its contents.
    pub fn file_sized(&self, path: &str, size: u64, data: &[u8]) {
        self.add(path, false, Link::Plain, size, data);
    }

    pub fn folder(&self, path: &str) {
        self.add(path, true, Link::Plain, 0, &[]);
    }

    pub fn link(&self, path: &str) {
        self.add(path, true, Link::Link, 0, &[]);
    }

    /// A cloud file, or something else that only looks like a file.
    pub fn special(&self, path: &str) {
        self.add(path, false, Link::Special, 0, &[]);
    }

    /// A folder that cannot be read.
    pub fn lock(&self, path: &str) {
        self.write().locked.insert(paths::key(path));
    }

    /// Windows calls this path something else.
    pub fn alias(&self, path: &str, real: &str) {
        self.write().aliases.insert(paths::key(path), real.to_string());
    }

    pub fn set_age(&self, path: &str, days: f64) {
        let changed = before(self.now, days);
        if let Some(node) = self.write().nodes.get_mut(&paths::key(path)) {
            node.entry.changed = changed;
            node.aged = true;
        }
    }

    /// The age of every folder that `set_age` was not called for, there already or
    /// made later. Links keep theirs.
    pub fn set_folder_age(&self, days: f64) {
        let changed = before(self.now, days);
        let mut state = self.write();
        state.folder_age = Some(days);
        for node in state.nodes.values_mut() {
            if node.entry.folder && node.entry.link == Link::Plain && !node.aged {
                node.entry.changed = changed;
            }
        }
    }

    pub fn set_born(&self, path: &str, born: f64) {
        if let Some(node) = self.write().nodes.get_mut(&paths::key(path)) {
            node.entry.born = born;
        }
    }

    /// A git index in `repo` that holds these names.
    pub fn git_index(&self, repo: &str, names: &[&str]) {
        self.file_with(
            &paths::join(&paths::join(repo, ".git"), "index"),
            &index(names, 2, &[]),
        );
    }

    /// Take one thing and everything below it away. False when nothing was there.
    pub fn delete_all(&self, path: &str) -> bool {
        !self.write().take(path).is_empty()
    }
}

impl Disk for MemoryDisk {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        let state = self.read_state();
        let key = paths::key(folder);
        if state.locked.contains(&key) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Access is denied",
            ));
        }
        let inside = state.below.get(&key).ok_or_else(missing)?;
        Ok(inside
            .iter()
            .filter_map(|k| state.nodes.get(k))
            .map(|n| n.entry.clone())
            .collect())
    }

    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        Ok(self
            .read_state()
            .nodes
            .get(&paths::key(path))
            .map(|n| n.entry.clone()))
    }

    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>> {
        let state = self.read_state();
        let node = state
            .nodes
            .get(&paths::key(path))
            .filter(|n| !n.entry.folder)
            .ok_or_else(missing)?;
        Ok(node.data[..node.data.len().min(limit)].to_vec())
    }

    fn identity(&self, path: &str) -> io::Result<Identity> {
        let state = self.read_state();
        let node = state.nodes.get(&paths::key(path)).ok_or_else(missing)?;
        Ok(Identity(self.number, node.id))
    }

    /// X, Y and Z are sticks and shares.
    fn is_local(&self, path: &str) -> bool {
        !path.starts_with(['X', 'Y', 'Z'])
    }

    fn real(&self, path: &str) -> io::Result<String> {
        Ok(self
            .read_state()
            .aliases
            .get(&paths::key(path))
            .cloned()
            .unwrap_or_else(|| path.to_string()))
    }
}

impl Hands for MemoryDisk {
    fn elevated(&self) -> bool {
        false
    }

    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
        if cancel.load(Ordering::SeqCst) {
            return Err(RecycleError::Stopped);
        }
        if !self.delete_all(path) {
            return Err(RecycleError::Not(NotRecycled("Windows cannot find it".into())));
        }
        Ok(format!("Recycle Bin\\{}", paths::name(path)))
    }

    fn exists(&self, path: &str) -> bool {
        self.read_state().nodes.contains_key(&paths::key(path))
    }

    fn create_folder(&self, path: &str) -> io::Result<()> {
        if self.exists(path) {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        self.folder(path);
        Ok(())
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        let mut state = self.write();
        if !state.nodes.contains_key(&paths::key(from)) {
            return Err(missing());
        }
        if state.nodes.contains_key(&paths::key(to))
            || !state.below.contains_key(&paths::key(&paths::parent(to)))
        {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        let mut taken = state.take(from);
        // Folders come before what is in them.
        taken.sort_by_key(|(key, _)| key.len());
        let cut = paths::tidy(from).chars().count();
        for (_, mut node) in taken {
            let rest: String = node.entry.path.chars().skip(cut).collect();
            node.entry.path = format!("{to}{rest}");
            node.entry.name = paths::name(&node.entry.path).to_string();
            let key = paths::key(&node.entry.path);
            if node.entry.folder && node.entry.link == Link::Plain {
                state.below.entry(key.clone()).or_default();
            }
            state
                .below
                .entry(paths::key(&paths::parent(&node.entry.path)))
                .or_default()
                .push(key.clone());
            state.nodes.insert(key, node);
        }
        Ok(())
    }

    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        let mut state = self.write();
        if state
            .below
            .get(&paths::key(path))
            .is_some_and(|inside| !inside.is_empty())
        {
            return Err(io::ErrorKind::DirectoryNotEmpty.into());
        }
        if state.take(path).is_empty() {
            Err(missing())
        } else {
            Ok(())
        }
    }

    fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
        if folder {
            self.remove_empty_folder(path)
        } else if self.delete_all(path) {
            Ok(())
        } else {
            Err(missing())
        }
    }

    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        let state = self.read_state();
        let mut out = Vec::new();
        let mut todo = vec![paths::key(top)];
        while let Some(key) = todo.pop() {
            let node = state.nodes.get(&key).ok_or_else(missing)?;
            out.push((node.entry.path.clone(), node.entry.folder));
            todo.extend(state.below.get(&key).into_iter().flatten().cloned());
        }
        out.reverse();
        Ok(out)
    }

    fn is_busy(&self, _: &str) -> bool {
        false
    }
}

/// The bytes of a git index of version 2, 3 or 4 that holds these names.
pub fn index(names: &[&str], version: u32, extra: &[u8]) -> Vec<u8> {
    let mut names: Vec<&[u8]> = names.iter().map(|n| n.as_bytes()).collect();
    names.sort_unstable();
    let mut data = b"DIRC".to_vec();
    data.extend(version.to_be_bytes());
    data.extend((names.len() as u32).to_be_bytes());
    let mut last: &[u8] = b"";
    for name in names {
        let start = data.len();
        data.extend([0; 24]);
        data.extend(0o100644u32.to_be_bytes());
        data.extend([0; 32]);
        data.extend((name.len().min(0xFFF) as u16).to_be_bytes());
        if version == 4 {
            let same = last.iter().zip(name).take_while(|(a, b)| a == b).count();
            data.extend(number(last.len() - same));
            data.extend(&name[same..]);
            data.push(0);
            last = name;
        } else {
            let size = (data.len() - start + name.len() + 8) / 8 * 8;
            data.extend(name);
            data.resize(start + size, 0);
        }
    }
    data.extend(extra);
    // The checksum at the end is not looked at.
    data.extend([0; 20]);
    data
}

fn number(mut value: usize) -> Vec<u8> {
    let mut out = vec![(value & 127) as u8];
    value >>= 7;
    while value > 0 {
        value -= 1;
        out.push((value & 127) as u8 | 128);
        value >>= 7;
    }
    out.reverse();
    out
}
