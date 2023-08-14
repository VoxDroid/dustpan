//! A folder of our own in the temp folder, gone again at the end.
#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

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
        Temp(path.to_str().unwrap().to_string())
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
}

impl Drop for Temp {
    fn drop(&mut self) {
        // Links are removed as links, so nothing outside is reached.
        let _ = std::fs::remove_dir_all(format!("\\\\?\\{}", self.0));
    }
}
