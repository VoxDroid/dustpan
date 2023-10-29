//! A folder of our own in the temp folder, gone again at the end.
#![allow(dead_code)]

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use dustpan_core::disk::real_path;

pub struct Temp(pub String);

impl Temp {
    pub fn new() -> Temp {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let name = format!(
            "dustpan-test-{}-{}-{nanos:x}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let path: PathBuf = std::env::temp_dir().join(name);
        std::fs::create_dir(&path).unwrap();
        Temp(real_path(path.to_str().unwrap()))
    }

    pub fn path(&self, name: &str) -> String {
        format!("{}\\{name}", self.0)
    }

    /// Write a file, making the folders over it.
    pub fn write(&self, name: &str, data: &[u8]) -> String {
        let path = self.path(name);
        std::fs::create_dir_all(dustpan_core::paths::parent(&path)).unwrap();
        std::fs::write(&path, data).unwrap();
        path
    }

    pub fn folder(&self, name: &str) -> String {
        let path = self.path(name);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    /// Names directly in a folder below, sorted.
    pub fn names(&self, name: &str) -> Vec<String> {
        let path = if name.is_empty() {
            self.0.clone()
        } else {
            self.path(name)
        };
        let mut names: Vec<String> = std::fs::read_dir(path)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        // Links are removed as links, so nothing outside is reached.
        let _ = std::fs::remove_dir_all(format!("\\\\?\\{}", self.0));
    }
}

pub fn exists(path: &str) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// A junction at `door` that leads to `target`.
pub fn junction(target: &str, door: &str) {
    let status = Command::new("cmd")
        .args(["/c", "mklink", "/J", door, target])
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "mklink failed");
}
