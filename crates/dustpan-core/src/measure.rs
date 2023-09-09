//! Add up what is inside a folder.

use crate::disk::{Disk, Entry, Link};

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
}

impl Measure {
    /// Count one thing. True when its folder has to be opened.
    fn count(&mut self, item: &Entry, top: bool) -> bool {
        self.changed = self.changed.max(item.changed);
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

/// Measure one Entry with everything below it. Links are never followed.
pub fn measure(disk: &dyn Disk, top: &Entry) -> Measure {
    let mut total = Measure {
        changed: top.changed,
        ..Measure::default()
    };
    if !total.count(top, true) {
        return total;
    }
    let mut todo = vec![];
    let mut next = Some(top.clone());
    loop {
        if let Some(folder) = next.take() {
            match disk.list(&folder.path) {
                Err(_) => total.locked += 1,
                Ok(inside) => {
                    todo.extend(inside);
                }
            }
        }
        let Some(item) = todo.pop() else {
            return total;
        };
        if total.count(&item, false) {
            next = Some(item);
        }
    }
}
