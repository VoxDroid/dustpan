//! Reading folders.

use std::io;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub folder: bool,
    pub size: u64,
}

/// What is in a folder. Fails when it cannot be read.
pub fn list(folder: &str) -> io::Result<Vec<Entry>> {
    std::fs::read_dir(folder)?
        .map(|found| {
            let found = found?;
            let meta = found.metadata()?;
            let name = found.file_name().to_string_lossy().into_owned();
            Ok(Entry {
                path: format!("{folder}\\{name}"),
                name,
                folder: meta.is_dir(),
                size: if meta.is_dir() { 0 } else { meta.len() },
            })
        })
        .collect()
}
