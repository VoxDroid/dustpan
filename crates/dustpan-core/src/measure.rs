//! Add up what is inside a folder.

use std::io;

use crate::disk::Disk;

/// The bytes of everything below a folder.
pub fn measure(disk: &dyn Disk, folder: &str) -> io::Result<u64> {
    let mut total = 0;
    for item in disk.list(folder)? {
        total += if item.folder {
            measure(disk, &item.path)?
        } else {
            item.size
        };
    }
    Ok(total)
}
