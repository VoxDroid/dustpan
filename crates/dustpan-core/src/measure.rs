//! Add up what is inside a folder.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;

use crate::disk::{Disk, Entry, Link};
use crate::watch::{pool, Cancelled, Watch};

/// Explorer likes to add the .txt
pub const KEEP: [&str; 2] = [".dustpan-keep", ".dustpan-keep.txt"];

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measure {
    pub size: u64,
    pub files: u64,
    pub folders: u64,
    pub changed: f64,
    /// Links and junctions, counted but never followed.
    pub links: u64,
    /// Cloud files and other things that only look like files.
    pub special: u64,
    /// Folders that could not be read.
    pub locked: u64,
    /// Git repositories.
    pub repos: u64,
    /// .dustpan-keep files.
    pub keeps: u64,
    /// Stopped early, so the rest means nothing.
    pub cut: bool,
}

impl Measure {
    fn add(&mut self, other: &Measure) {
        self.size = self.size.saturating_add(other.size);
        self.files += other.files;
        self.folders += other.folders;
        self.changed = self.changed.max(other.changed);
        self.links += other.links;
        self.special += other.special;
        self.locked += other.locked;
        self.repos += other.repos;
        self.keeps += other.keeps;
    }

    /// Count one thing. True when its folder has to be opened.
    fn count(&mut self, item: &Entry, newest: f64, top: bool) -> bool {
        self.changed = self.changed.max(item.changed);
        let name = item.name.to_lowercase();
        if name == ".git" {
            self.repos += 1;
        }
        if item.changed > newest {
            self.cut = true;
            return false;
        }
        if KEEP.contains(&name.as_str()) {
            self.keeps += 1;
        }
        match item.link {
            Link::Link => self.links += 1,
            Link::Special => self.special += 1,
            Link::Plain if !item.folder => {
                self.files += 1;
                self.size = self.size.saturating_add(item.size);
            }
            Link::Plain => {
                self.folders += u64::from(!top);
                return true;
            }
        }
        false
    }
}

/// A folder with `head`, `objects` and `refs` is a repository without a work tree.
fn bare(folder: &Entry, inside: &[Entry]) -> u64 {
    let has = |wanted: &str| inside.iter().any(|e| e.name.to_lowercase() == wanted);
    u64::from(has("head") && has("objects") && has("refs") && folder.name.to_lowercase() != ".git")
}

/// Measure one Entry with everything below it. Links are never followed.
///
/// Stops at the first thing that changed after `newest`: then the answer is no
/// already, and only `changed` is of use.
pub fn measure(disk: &dyn Disk, top: &Entry, newest: f64) -> Measure {
    let never = AtomicBool::new(false);
    watched(disk, top, newest, &Watch::new(&never)).unwrap_or_default()
}

/// Like `measure` with nothing to stop at, for a job that can be cancelled.
pub fn measure_until(disk: &dyn Disk, top: &Entry, cancel: &AtomicBool) -> Result<Measure, Cancelled> {
    watched(disk, top, f64::INFINITY, &Watch::new(cancel)).ok_or(Cancelled)
}

/// None when cancelled: half a measure would pass checks it should not.
pub(crate) fn watched(disk: &dyn Disk, top: &Entry, newest: f64, watch: &Watch) -> Option<Measure> {
    let mut total = Measure {
        changed: top.changed,
        ..Measure::default()
    };
    if !total.count(top, newest, true) {
        return Some(total);
    }
    if newest == f64::INFINITY {
        // Nothing stops early, and sums do not care about the order.
        let shared = Mutex::new(total);
        let stopped = AtomicBool::new(false);
        pool().scope(|scope| open(scope, disk, top.clone(), &shared, &stopped, watch));
        if stopped.load(Ordering::SeqCst) {
            return None;
        }
        return Some(shared.into_inner().unwrap_or_else(PoisonError::into_inner));
    }
    // Which new thing is met first is part of the answer, so this goes one by one.
    let mut todo = vec![];
    let mut next = Some(top.clone());
    loop {
        if watch.cancelled() {
            return None;
        }
        if let Some(folder) = next.take() {
            match disk.list(&folder.path) {
                Err(_) => total.locked += 1,
                Ok(inside) => {
                    watch.folder(&folder.path, files(&inside), bytes(&inside));
                    total.repos += bare(&folder, &inside);
                    todo.extend(inside);
                }
            }
        }
        let Some(item) = todo.pop() else {
            return Some(total);
        };
        if total.count(&item, newest, false) {
            next = Some(item);
        }
        if total.cut {
            return Some(total);
        }
    }
}

fn files(inside: &[Entry]) -> u64 {
    inside.iter().filter(|e| !e.folder).count() as u64
}

fn bytes(inside: &[Entry]) -> u64 {
    inside.iter().map(|e| e.size).sum()
}

fn open<'s>(
    scope: &rayon::Scope<'s>,
    disk: &'s dyn Disk,
    folder: Entry,
    total: &'s Mutex<Measure>,
    stopped: &'s AtomicBool,
    watch: &'s Watch,
) {
    if watch.cancelled() {
        stopped.store(true, Ordering::SeqCst);
        return;
    }
    let mut here = Measure::default();
    match disk.list(&folder.path) {
        Err(_) => here.locked += 1,
        Ok(inside) => {
            watch.folder(&folder.path, files(&inside), bytes(&inside));
            here.repos += bare(&folder, &inside);
            for item in inside {
                if here.count(&item, f64::INFINITY, false) {
                    scope.spawn(move |scope| open(scope, disk, item, total, stopped, watch));
                }
            }
        }
    }
    total.lock().unwrap_or_else(PoisonError::into_inner).add(&here);
}
