//! Moves one file or folder to the Recycle Bin, or fails without touching it.
//!
//! This uses IFileOperation, the interface behind Explorer's own delete. Windows
//! quietly deletes for good what does not fit in the bin, so a listener goes
//! along: just before the deletion it sees whether the item will be recycled, and
//! stops everything when it will not.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{paths, win};

/// TSF_DELETE_RECYCLE_IF_POSSIBLE
pub const WILL_RECYCLE: u32 = 0x80;

/// What the listener was told.
#[derive(Debug, Clone, Default)]
pub(crate) struct Heard {
    pub allowed: bool,
    pub result: Option<i32>,
    pub bin_path: String,
}

/// The one question before a deletion: is it this very item, on its way to the bin?
pub(crate) fn may_go(wanted_key: &str, stopped: bool, flags: u32, item: &str) -> bool {
    !stopped && flags & WILL_RECYCLE != 0 && paths::key(item) == wanted_key
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotRecycled(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecycleError {
    Not(NotRecycled),
    /// The cancel flag was set. Whether the item went has to be looked up.
    Stopped,
}

impl std::fmt::Display for NotRecycled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NotRecycled {}

/// Recycle one item. Returns where it is in the bin.
///
/// The cancel flag is looked at by the listener, so that setting it stops Windows
/// before the deletion; either way the answer is then `Stopped`.
pub fn recycle(path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(RecycleError::Stopped);
    }
    let answer = on_windows(path, cancel);
    if cancel.load(Ordering::SeqCst) {
        return Err(RecycleError::Stopped);
    }
    answer.map_err(|why| RecycleError::Not(NotRecycled(why)))
}

fn on_windows(path: &str, cancel: &AtomicBool) -> Result<String, String> {
    let answer = win::recycle::run(path, paths::key(path), cancel);
    verdict(answer, || win::exists(&paths::wide(path)))
}

/// What the answer of Windows means: where the thing is now, or why it stayed.
fn verdict(
    answer: Result<Heard, win::recycle::Trouble>,
    still_there: impl FnOnce() -> bool,
) -> Result<String, String> {
    use win::recycle::Trouble;
    match answer {
        Ok(heard) if heard.result.is_some_and(|r| r >= 0) && !heard.bin_path.is_empty() => Ok(heard.bin_path),
        Ok(_) => Err(if still_there() {
            "Windows did not move it to the Recycle Bin".into()
        } else {
            "it is gone, but Windows does not say that it is in the Recycle Bin".into()
        }),
        Err(Trouble::NotReady) => Err("Windows could not get ready".into()),
        Err(Trouble::NoBin) => Err("the Recycle Bin cannot be reached".into()),
        Err(Trouble::NotFound) => Err("Windows cannot find it; the path may be too long".into()),
        Err(Trouble::OtherPath) => Err("Windows understands this path differently".into()),
        Err(Trouble::Failed(code, heard)) => Err(if heard.allowed || heard.result.is_some() {
            format!(
                "it may be in use, or hold paths that are too long (Windows error {:#010x})",
                code as u32
            )
        } else {
            "it does not go to the Recycle Bin, it may be too big for it".into()
        }),
    }
}

/// Everything that changes a disk. The real one is `System`; `MemoryDisk` has its own,
/// so that a demo can never reach the real disk.
pub trait Hands: Sync {
    /// True when nothing may be cleaned because of administrator rights.
    fn elevated(&self) -> bool;
    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError>;
    /// False only when nothing is there.
    fn exists(&self, path: &str) -> bool;
    fn create_folder(&self, path: &str) -> io::Result<()>;
    /// Another name, never replacing anything.
    fn rename(&self, from: &str, to: &str) -> io::Result<()>;
    fn remove_empty_folder(&self, path: &str) -> io::Result<()>;
    /// Delete one file, one empty folder or one link for good.
    fn delete(&self, path: &str, folder: bool) -> io::Result<()>;
    /// `(path, is it a folder)` with what is inside a folder before the folder.
    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>>;
    /// True for a program or library that cannot be written, as while it runs.
    fn is_busy(&self, path: &str) -> bool;
}

/// The real computer.
#[derive(Debug, Clone, Copy, Default)]
pub struct System;

const FOLDER: u32 = 0x10;
const REPARSE: u32 = 0x400;

impl Hands for System {
    fn elevated(&self) -> bool {
        win::is_admin()
    }

    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
        recycle(path, cancel)
    }

    fn exists(&self, path: &str) -> bool {
        win::exists(&paths::wide(path))
    }

    fn create_folder(&self, path: &str) -> io::Result<()> {
        win::create_folder(&paths::wide(path))
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        win::rename(&paths::wide(from), &paths::wide(to))
    }

    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        win::remove_empty_folder(&paths::wide(path))
    }

    fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
        let path = paths::wide(path);
        match win::delete_by_handle(&path) {
            // Drives that do not know this call. A folder with something in it is refused
            // here too, and so is a read-only file.
            Err(error) if matches!(error.raw_os_error(), Some(1 | 50 | 87)) => {
                if folder {
                    win::remove_empty_folder(&path)
                } else {
                    win::delete_file(&path)
                }
            }
            other => other,
        }
    }

    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        let mut out = Vec::new();
        let mut todo = vec![top.to_string()];
        while let Some(path) = todo.pop() {
            let attributes = win::stat(&paths::wide(&path))?.attributes;
            let folder = attributes & FOLDER != 0;
            out.push((path.clone(), folder));
            if folder && attributes & REPARSE == 0 {
                let pattern = format!("{}\\*", paths::wide(&path).trim_end_matches('\\'));
                for item in win::search(&pattern)? {
                    // A name that cannot be written down cannot be checked either.
                    let name = String::from_utf16(&item.name)
                        .map_err(|_| io::Error::other("a name that is not valid text"))?;
                    let below = paths::join(&path, &name);
                    // Plain files need no second look; anything else goes on the list.
                    if item.attributes & (FOLDER | REPARSE) != 0 {
                        todo.push(below);
                    } else {
                        out.push((below, false));
                    }
                }
            }
        }
        out.reverse();
        Ok(out)
    }

    fn is_busy(&self, path: &str) -> bool {
        win::open_for_writing(&paths::wide(path)).is_err()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_answer_of_windows_has_its_words() {
        use win::recycle::Trouble;
        let heard = |allowed, result, bin: &str| Heard {
            allowed,
            result,
            bin_path: bin.into(),
        };
        assert_eq!(
            verdict(Ok(heard(true, Some(0), "D:\\bin\\x")), || false),
            Ok("D:\\bin\\x".into())
        );
        for (answer, there, said) in [
            (Ok(heard(true, Some(-1), "x")), true, "did not move it"),
            (Ok(heard(true, Some(0), "")), false, "it is gone"),
            (Err(Trouble::NotReady), true, "could not get ready"),
            (Err(Trouble::NoBin), true, "cannot be reached"),
            (Err(Trouble::NotFound), true, "cannot find it"),
            (Err(Trouble::OtherPath), true, "differently"),
            (
                Err(Trouble::Failed(-1, heard(true, None, ""))),
                true,
                "0xffffffff",
            ),
            (Err(Trouble::Failed(5, heard(false, Some(0), ""))), true, "in use"),
            (
                Err(Trouble::Failed(5, heard(false, None, ""))),
                true,
                "too big for it",
            ),
        ] {
            let why = verdict(answer, || there).unwrap_err();
            assert!(why.contains(said), "{why}");
        }
    }

    #[test]
    fn nothing_goes_without_the_recycle_flag() {
        let wanted = paths::key("D:\\a\\b");
        assert!(!may_go(&wanted, false, 0, "D:\\a\\b"));
        assert!(may_go(&wanted, false, WILL_RECYCLE, "D:\\a\\b"));
        assert!(may_go(&wanted, false, WILL_RECYCLE, "d:\\A\\B"));
    }

    #[test]
    fn nothing_else_goes_and_nothing_after_a_stop() {
        let wanted = paths::key("D:\\a\\b");
        for other in ["D:\\a", "D:\\a\\bc", ""] {
            assert!(!may_go(&wanted, false, WILL_RECYCLE, other), "{other}");
        }
        assert!(!may_go(&wanted, true, WILL_RECYCLE, "D:\\a\\b"));
    }

    #[test]
    fn a_path_that_is_not_there() {
        let path = std::env::temp_dir().join("dustpan-nothing-here").join("nothing");
        let answer = recycle(path.to_str().unwrap(), &AtomicBool::new(false));
        assert!(matches!(answer, Err(RecycleError::Not(_))), "{answer:?}");
    }

    /// Windows asks the listener for real; a no must leave the file where it is.
    #[test]
    fn a_no_from_the_listener_leaves_the_file() {
        if std::env::var_os("DUSTPAN_TEST_RECYCLE").is_none_or(|v| v.is_empty()) {
            eprintln!("skipped: DUSTPAN_TEST_RECYCLE is not set");
            return;
        }
        let folder = std::env::temp_dir().join(format!("dustpan-listener-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let folder = crate::disk::real_path(folder.to_str().unwrap());
        let file = format!("{folder}\\dustpan-test");
        std::fs::write(&file, b"x").unwrap();
        // Stopped, and a listener that waits for another path.
        for (stopped, wanted) in [(true, paths::key(&file)), (false, paths::key(&folder))] {
            let answer = win::recycle::run(&file, wanted, &AtomicBool::new(stopped));
            let heard = match answer {
                Ok(heard) => heard,
                Err(win::recycle::Trouble::Failed(_, heard)) => heard,
                Err(other) => panic!("{other:?}"),
            };
            assert!(!heard.allowed && heard.bin_path.is_empty(), "{heard:?}");
            assert!(std::path::Path::new(&file).is_file());
        }
        std::fs::remove_file(&file).unwrap();
        std::fs::remove_dir(&folder).unwrap();
    }

    #[test]
    fn a_set_flag_means_nothing_is_tried() {
        let answer = recycle("D:\\a\\b", &AtomicBool::new(true));
        assert_eq!(answer, Err(RecycleError::Stopped));
    }
}
