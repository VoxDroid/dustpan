//! Moves one file or folder to the Recycle Bin, or fails without touching it.
//!
//! This uses IFileOperation, the interface behind Explorer's own delete. Windows
//! quietly deletes for good what does not fit in the bin, so a listener goes
//! along: just before the deletion it sees whether the item will be recycled, and
//! stops everything when it will not.

use crate::win;

/// TSF_DELETE_RECYCLE_IF_POSSIBLE
pub const WILL_RECYCLE: u32 = 0x80;

/// What the listener was told.
#[derive(Debug, Clone, Default)]
pub(crate) struct Heard {
    pub bin_path: String,
}

/// The one question before a deletion: is it this very item, on its way to the bin?
pub(crate) fn may_go(wanted: &str, flags: u32, item: &str) -> bool {
    flags & WILL_RECYCLE != 0 && item == wanted
}

/// Recycle one item. Returns where it is in the bin.
pub fn recycle(path: &str) -> Result<String, String> {
    match win::recycle::run(path) {
        Ok(heard) if !heard.bin_path.is_empty() => Ok(heard.bin_path),
        Ok(_) => Err("Windows did not move it to the Recycle Bin".into()),
        Err(code) => Err(format!("Windows error {:#010x}", code as u32)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_goes_without_the_recycle_flag() {
        let wanted = "D:\\a\\b";
        assert!(!may_go(wanted, 0, "D:\\a\\b"));
        assert!(may_go(wanted, WILL_RECYCLE, "D:\\a\\b"));
    }

    #[test]
    fn a_path_that_is_not_there() {
        let path = std::env::temp_dir().join("dustpan-nothing-here").join("nothing");
        let answer = recycle(path.to_str().unwrap());
        assert!(answer.is_err(), "{answer:?}");
    }
}
