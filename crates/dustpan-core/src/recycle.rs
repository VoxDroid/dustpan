//! Moves one file or folder to the Recycle Bin, or fails without touching it.
//!
//! This uses IFileOperation, the interface behind Explorer's own delete. Windows
//! quietly deletes for good what does not fit in the bin, so a listener goes
//! along: just before the deletion it sees whether the item will be recycled, and
//! stops everything when it will not.

use std::path::Path;

use crate::win;

/// TSF_DELETE_RECYCLE_IF_POSSIBLE
pub const WILL_RECYCLE: u32 = 0x80;

/// The one question before a deletion: is it this very item, on its way to the bin?
pub(crate) fn may_go(wanted: &str, flags: u32, item: &str) -> bool {
    flags & WILL_RECYCLE != 0 && item == wanted
}

/// Recycle one item.
pub fn recycle(path: &str) -> Result<(), String> {
    match win::recycle::run(path) {
        Ok(()) if !Path::new(path).exists() => Ok(()),
        Ok(()) => Err("Windows did not move it to the Recycle Bin".into()),
        Err(code) => Err(format!("Windows error {:#010x}", code as u32)),
    }
}
