//! Deletes one file or folder for good, without ever leaving it.

use crate::recycle::Hands;
use crate::{paths, strerror};

/// Delete `path` and everything in it.
///
/// It gets another name first. Windows refuses that while a program has a
/// file in it open.
/// When something is in use, the old name comes back and nothing is lost.
pub fn remove(hands: &dyn Hands, path: &str) -> Result<(), String> {
    let in_use = |error: std::io::Error| format!("in use or not allowed: {}", strerror(&error));
    let aside = aside_name(path);
    hands.rename(path, &aside).map_err(in_use)?;
    let back = || {
        hands
            .rename(&aside, path)
            .map_err(|_| format!("nothing was deleted, but it is now called {aside}"))
    };
    let doomed = match hands.everything(&aside) {
        Ok(doomed) => doomed,
        Err(error) => {
            back()?;
            return Err(format!("cannot be read: {}", strerror(&error)));
        }
    };
    for (item, folder) in doomed {
        hands
            .delete(&item, folder)
            .map_err(|error| format!("what is left is in {aside}: {}", strerror(&error)))?;
    }
    Ok(())
}

fn aside_name(path: &str) -> String {
    let name = format!(".dustpan-{}", std::process::id());
    paths::join(&paths::parent(path), &name)
}
