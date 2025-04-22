//! Deletes one file or folder for good, without ever leaving it.

use std::fmt::Write as _;

use crate::disk::{Disk, Identity};
use crate::recycle::Hands;
use crate::{paths, strerror, win};

/// Delete `path` if it still is the thing that was looked at.
///
/// It gets another name first. Windows refuses that while a program has a
/// file in it open.
/// When something is in use, the old name comes back and nothing is lost.
pub fn remove(hands: &dyn Hands, disk: &dyn Disk, path: &str, identity: Identity) -> Result<(), String> {
    let in_use = |error: std::io::Error| format!("in use or not allowed: {}", strerror(&error));
    let aside = aside_name(path).map_err(in_use)?;
    hands.rename(path, &aside).map_err(in_use)?;
    let back = || {
        hands
            .rename(&aside, path)
            .map_err(|_| format!("nothing was deleted, but it is now called {aside}"))
    };
    let checked = (|| {
        if disk.identity(&aside)? != identity {
            return Ok(None);
        }
        hands.everything(&aside).map(Some)
    })();
    let doomed = match checked {
        Ok(Some(doomed)) => doomed,
        Ok(None) => {
            back()?;
            return Err("something else has taken its place".into());
        }
        Err(error) => {
            let error: std::io::Error = error;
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

fn aside_name(path: &str) -> std::io::Result<String> {
    let mut random = [0u8; 8];
    win::random(&mut random)?;
    let mut name = String::from(".dustpan-");
    for byte in random {
        let _ = write!(name, "{byte:02x}");
    }
    Ok(paths::join(&paths::parent(path), &name))
}
