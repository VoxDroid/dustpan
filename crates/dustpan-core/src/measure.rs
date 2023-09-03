//! Add up what is inside a folder.

use std::io;

use crate::disk::{Disk, Entry};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Measure {
    pub size: u64,
    pub files: u64,
    pub folders: u64,
    pub changed: f64,
}

impl Measure {
    /// Count one thing. True when its folder has to be opened.
    fn count(&mut self, item: &Entry, top: bool) -> bool {
        self.changed = self.changed.max(item.changed);
        if item.folder {
            self.folders += u64::from(!top);
            return true;
        }
        self.files += 1;
        self.size = self.size.saturating_add(item.size);
        false
    }
}

/// Measure one Entry with everything below it. Links are never followed.
pub fn measure(disk: &dyn Disk, top: &Entry) -> io::Result<Measure> {
    let mut total = Measure {
        changed: top.changed,
        ..Measure::default()
    };
    if total.count(top, true) {
        walk(disk, &top.path, &mut total)?;
    }
    Ok(total)
}

fn walk(disk: &dyn Disk, folder: &str, total: &mut Measure) -> io::Result<()> {
    for item in disk.list(folder)? {
        if total.count(&item, false) {
            walk(disk, &item.path, total)?;
        }
    }
    Ok(())
}
