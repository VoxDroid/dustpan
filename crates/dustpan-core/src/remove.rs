//! Deletes one file or folder for good, without ever leaving it.
//!
//! Links and junctions inside are removed as links; what they point to stays.

use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::disk::{Disk, Identity};
use crate::recycle::Hands;
use crate::{paths, strerror, win};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveError {
    /// Nothing was deleted.
    NotRemoved(String),
    /// It did not work out completely; the message says what is left where.
    Partly(String),
    /// The cancel flag was set; the message says what is left where.
    Stopped { message: String, done: bool },
}

impl std::fmt::Display for RemoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemoveError::NotRemoved(why) | RemoveError::Partly(why) => f.write_str(why),
            RemoveError::Stopped { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for RemoveError {}

/// Delete `path` if it still is the thing that was looked at.
///
/// It gets the name `aside` first, which is one from `aside_name`. Windows refuses that while a program has a
/// file in it open. Running programs do not stop it, so they are looked for.
/// When something is in use, the old name comes back and nothing is lost.
pub fn remove(
    hands: &dyn Hands,
    disk: &dyn Disk,
    path: &str,
    aside: &str,
    identity: Identity,
    cancel: &AtomicBool,
) -> Result<(), RemoveError> {
    let held = || cancel.load(Ordering::SeqCst);
    if held() {
        return Err(RemoveError::Stopped {
            message: String::new(),
            done: false,
        });
    }
    match delete(hands, disk, path, aside, identity, cancel) {
        Err(RemoveError::NotRemoved(message) | RemoveError::Partly(message)) if held() => {
            Err(RemoveError::Stopped { message, done: false })
        }
        Err(error) => Err(error),
        Ok(()) if held() => Err(RemoveError::Stopped {
            message: String::new(),
            done: true,
        }),
        Ok(()) => Ok(()),
    }
}

/// A name next to `path` that nobody uses. It is written down before it is given, so
/// that the history knows where the rest is when the power fails half-way.
pub fn aside_name(path: &str) -> std::io::Result<String> {
    let mut random = [0u8; 8];
    win::random(&mut random)?;
    let mut name = String::from(".dustpan-");
    for byte in random {
        let _ = write!(name, "{byte:02x}");
    }
    Ok(paths::join(&paths::parent(path), &name))
}

/// A thing under its other name. Until its deletion begins it gets the old one back,
/// also when something panics on the way.
struct Aside<'a> {
    hands: &'a dyn Hands,
    path: &'a str,
    aside: &'a str,
    whole: bool,
}

impl Aside<'_> {
    fn back(&mut self) -> std::io::Result<()> {
        self.whole = false;
        self.hands.rename(self.aside, self.path)
    }
}

impl Drop for Aside<'_> {
    fn drop(&mut self) {
        if self.whole {
            let _ = self.back();
        }
    }
}

fn delete(
    hands: &dyn Hands,
    disk: &dyn Disk,
    path: &str,
    aside: &str,
    identity: Identity,
    cancel: &AtomicBool,
) -> Result<(), RemoveError> {
    let held = || cancel.load(Ordering::SeqCst);
    let in_use = |error: std::io::Error| {
        RemoveError::NotRemoved(format!("in use or not allowed: {}", strerror(&error)))
    };
    hands.rename(path, aside).map_err(in_use)?;
    let mut thing = Aside {
        hands,
        path,
        aside,
        whole: true,
    };
    let mut back = || {
        thing.back().map_err(|_| {
            let message = format!("nothing was deleted, but it is now called {aside}");
            if held() {
                RemoveError::Stopped { message, done: false }
            } else {
                RemoveError::Partly(message)
            }
        })
    };
    let checked = (|| {
        if disk.identity(aside)? != identity {
            return Ok((String::from("something else has taken its place"), Vec::new()));
        }
        let doomed = hands.everything(aside)?;
        Ok((running(hands, &doomed, cancel), doomed))
    })();
    let (why, doomed) = match checked {
        Ok(checked) => checked,
        Err(error) => {
            let error: std::io::Error = error;
            back()?;
            return Err(RemoveError::NotRemoved(format!(
                "cannot be read: {}",
                strerror(&error)
            )));
        }
    };
    if held() {
        back()?;
        return Err(RemoveError::Stopped {
            message: String::new(),
            done: false,
        });
    }
    if !why.is_empty() {
        back()?;
        return Err(RemoveError::NotRemoved(why));
    }
    thing.whole = false;
    let mut failed = 0u64;
    for (item, folder) in doomed {
        if held() {
            let message = format!("What is left of {path} is in {aside}");
            return Err(RemoveError::Stopped { message, done: false });
        }
        if hands.delete(&item, folder).is_err() {
            failed += 1;
        }
    }
    if failed > 0 {
        let message = format!("{failed} items could not be deleted, what is left is in {aside}");
        return Err(RemoveError::Partly(message));
    }
    Ok(())
}

/// Programs that update themselves rename what is running to .old or the like.
fn is_program(name: &str) -> bool {
    // Python's case blind match also takes the long s for an s.
    let name = name.to_lowercase().replace('\u{17f}', "s");
    let inside = ["exe", "dll", "pyd", "node", "ocx", "scr", "com", "sys"]
        .iter()
        .any(|ending| {
            let ending = format!(".{ending}");
            name.match_indices(&ending).any(|(at, _)| {
                let after = &name[at + ending.len()..];
                after.is_empty() || after.starts_with('.')
            })
        });
    inside
        || [".old", ".bak", ".tmp"]
            .iter()
            .any(|ending| name.ends_with(ending))
}

/// Why a program or library among these cannot go now, or ''.
pub(crate) fn running(hands: &dyn Hands, items: &[(String, bool)], cancel: &AtomicBool) -> String {
    for (item, _) in items {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        if is_program(paths::name(item)) && hands.is_busy(item) {
            return format!("{} is running or read-only", paths::name(item));
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_counts_as_a_program() {
        for name in [
            "a.exe",
            "a.EXE",
            "a.dll.1",
            "a.exe.old",
            "x.tmp",
            "more.com",
            "a.sys",
        ] {
            assert!(super::is_program(name), "{name}");
        }
        for name in ["shop-com.au.txt", "exe", "a.exes", "a.old.txt", "notes.txt"] {
            assert!(!super::is_program(name), "{name}");
        }
    }
}
