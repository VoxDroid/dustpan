//! A made-up computer to go with `MemoryDisk`, as in the reference tests.
#![allow(dead_code)]

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use dustpan_core::recycle::{Hands, RecycleError};
use dustpan_core::{Disk, Examiner, Guard, MemoryDisk, Places};

pub const NOW: f64 = 1_600_000_000.0;
pub const DAY: f64 = 86400.0;
pub const HOME: &str = "C:\\Users\\sam";

/// The computer of somebody called Sam.
pub fn places() -> Places {
    let home = HOME.to_string();
    let local = format!("{home}\\AppData\\Local");
    let keep = [
        ("profile", home.clone()),
        ("documents", format!("{home}\\Documents")),
        ("downloads", format!("{home}\\Downloads")),
        ("desktop", format!("{home}\\Desktop")),
        ("pictures", "D:\\Pictures".into()),
        ("local", local.clone()),
        ("the folder you are in", format!("{home}\\Documents\\here")),
    ];
    Places {
        profile: home.clone(),
        local,
        keep: keep.into_iter().map(|(n, p)| (n.to_string(), p)).collect(),
        system: [
            "C:\\Windows",
            "C:\\Program Files",
            "C:\\Program Files (x86)",
            "C:\\ProgramData",
            "C:\\Users\\Public",
        ]
        .map(String::from)
        .to_vec(),
        data: vec![format!("{home}\\AppData")],
        cloud: vec![format!("{home}\\OneDrive")],
        downloads: format!("{home}\\Downloads"),
    }
}

pub enum What<'a> {
    Size(u64),
    Text(&'a str),
}

/// A disk with these files; folders follow from them.
pub fn disk<S: AsRef<str>>(files: &[(S, What)]) -> MemoryDisk {
    let disk = MemoryDisk::new(NOW);
    for (path, what) in files {
        match what {
            What::Size(size) => disk.file(path.as_ref(), *size),
            What::Text(text) => disk.file_with(path.as_ref(), text.as_bytes()),
        }
    }
    disk
}

/// Files of one byte each.
pub fn small<S: AsRef<str>>(paths: &[S]) -> MemoryDisk {
    let disk = MemoryDisk::new(NOW);
    for path in paths {
        disk.file(path.as_ref(), 1);
    }
    disk
}

pub fn examiner(disk: Arc<dyn Disk>) -> Examiner {
    Examiner::new(disk, Guard::new(places()), NOW)
}

/// Records what would go, and changes nothing.
#[derive(Default)]
pub struct Recorder {
    pub gone: Mutex<Vec<(&'static str, String)>>,
    pub refuse: Option<String>,
}

impl Recorder {
    pub fn gone(&self) -> Vec<(&'static str, String)> {
        self.gone.lock().unwrap().clone()
    }
}

impl Hands for Recorder {
    fn elevated(&self) -> bool {
        false
    }
    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
        if cancel.load(Ordering::SeqCst) {
            return Err(RecycleError::Stopped);
        }
        if let Some(why) = &self.refuse {
            return Err(RecycleError::Not(dustpan_core::NotRecycled(why.clone())));
        }
        self.gone.lock().unwrap().push(("bin", path.to_string()));
        Ok("bin".into())
    }
    fn exists(&self, _: &str) -> bool {
        false
    }
    fn create_folder(&self, _: &str) -> io::Result<()> {
        Ok(())
    }
    /// Deleting for good starts by giving another name.
    fn rename(&self, from: &str, _: &str) -> io::Result<()> {
        self.gone.lock().unwrap().push(("ever", from.to_string()));
        Err(io::ErrorKind::PermissionDenied.into())
    }
    fn remove_empty_folder(&self, _: &str) -> io::Result<()> {
        Ok(())
    }
    fn delete(&self, _: &str, _: bool) -> io::Result<()> {
        Ok(())
    }
    fn everything(&self, _: &str) -> io::Result<Vec<(String, bool)>> {
        Ok(Vec::new())
    }
    fn is_busy(&self, _: &str) -> bool {
        false
    }
}
