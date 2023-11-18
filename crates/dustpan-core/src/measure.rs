//! Add up what is inside a folder.

use std::sync::atomic::AtomicBool;

use crate::disk::{Disk, Entry, Link};
use crate::watch::{Cancelled, Watch};

/// Explorer likes to add the .txt
pub const KEEP: [&str; 2] = [".dustpan-keep", ".dustpan-keep.txt"];

#[derive(Debug, Clone, Default, PartialEq)]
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
