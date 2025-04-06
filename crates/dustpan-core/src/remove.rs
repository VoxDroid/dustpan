//! Deletes one file or folder for good, without ever leaving it.

use crate::recycle::Hands;
use crate::strerror;

/// Delete `path` and everything in it.
pub fn remove(hands: &dyn Hands, path: &str) -> Result<(), String> {
    let doomed = hands
        .everything(path)
        .map_err(|error| format!("cannot be read: {}", strerror(&error)))?;
    for (item, folder) in doomed {
        hands
            .delete(&item, folder)
            .map_err(|error| format!("it was not all deleted from {path}: {}", strerror(&error)))?;
    }
    Ok(())
}
