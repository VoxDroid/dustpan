//! The made-up computer of somebody called Sam, for looking around and for screenshots.

use std::collections::HashMap;
use std::io;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use dustpan_core::recycle::{Hands, RecycleError};
use dustpan_core::{Disk, Entry, Identity, MemoryDisk, Places, examine, paths};
use serde::Deserialize;

use crate::view::Drive;

const DATA: &str = include_str!("../../demo.json");
const GB: u64 = 1 << 30;
/// What was deleted for good, so that the drive gets emptier like a real one.
static FREED: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize)]
struct Data {
    home: String,
    places: HashMap<String, String>,
    drive: DriveData,
    /// Path, size, days since it changed, and what is in it when that matters.
    files: Vec<(String, u64, f64, Option<String>)>,
    links: Vec<String>,
    cloud: Vec<String>,
    locked: Vec<String>,
    git: HashMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct DriveData {
    total: u64,
    free: u64,
}

pub struct Demo {
    pub disk: MemoryDisk,
    pub places: Places,
}

/// Time stands still on a made-up computer, or its files would grow old while somebody looks.
pub fn now() -> f64 {
    static NOW: OnceLock<f64> = OnceLock::new();
    *NOW.get_or_init(examine::now)
}

fn data() -> Data {
    serde_json::from_str(DATA).expect("demo.json is part of the program")
}

pub fn load() -> Demo {
    let data = data();
    let disk = MemoryDisk::new(now());
    disk.set_folder_age(4000.0);
    for (path, size, days, text) in &data.files {
        match text {
            Some(text) => disk.file_sized(path, *size, text.as_bytes()),
            None => disk.file(path, *size),
        }
        disk.set_age(path, *days);
    }
    data.links.iter().for_each(|path| disk.link(path));
    data.cloud.iter().for_each(|path| disk.special(path));
    data.locked.iter().for_each(|path| disk.lock(path));
    for (top, names) in &data.git {
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        disk.git_index(top, &names);
    }
    let app_data = paths::join(&data.home, "AppData");
    let mut keep: Vec<(String, String)> = data.places.clone().into_iter().collect();
    keep.sort();
    keep.insert(0, ("profile".into(), data.home.clone()));
    let places = Places {
        local: paths::join(&app_data, "Local"),
        keep,
        system: ["C:\\Windows", "C:\\Program Files", "C:\\ProgramData"]
            .map(String::from)
            .to_vec(),
        data: vec![app_data],
        cloud: data.places.get("onedrive").cloned().into_iter().collect(),
        downloads: data.places.get("downloads").cloned().unwrap_or_default(),
        profile: data.home,
    };
    Demo { disk, places }
}

pub fn drives() -> Vec<Drive> {
    let DriveData { total, free } = data().drive;
    let drive = |root: &str, label: &str, total, free| Drive {
        root: root.into(),
        label: label.into(),
        total,
        free,
    };
    vec![
        drive("C:\\", "System", total, free + FREED.load(Ordering::Relaxed)),
        drive("D:\\", "Archive", 1863 * GB, 412 * GB),
        drive("E:\\", "Scratch", 465 * GB, 391 * GB),
    ]
}

/// The made-up disk at the pace of a real one.
pub struct Paced {
    disk: MemoryDisk,
    list: Duration,
    recycle: Duration,
}

impl Paced {
    pub fn new(disk: MemoryDisk, slow: bool) -> Self {
        let ms = |ms| Duration::from_millis(if slow { ms } else { 0 });
        Paced {
            disk,
            list: ms(45),
            recycle: ms(1600),
        }
    }
}

fn pause(time: Duration) {
    if !time.is_zero() {
        std::thread::sleep(time);
    }
}

impl Disk for Paced {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        pause(self.list);
        self.disk.list(folder)
    }

    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        self.disk.look(path)
    }

    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>> {
        self.disk.read(path, limit)
    }

    fn identity(&self, path: &str) -> io::Result<Identity> {
        self.disk.identity(path)
    }

    fn is_local(&self, path: &str) -> bool {
        self.disk.is_local(path)
    }

    fn real(&self, path: &str) -> io::Result<String> {
        self.disk.real(path)
    }
}

impl Hands for Paced {
    fn elevated(&self) -> bool {
        self.disk.elevated()
    }

    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
        pause(self.recycle);
        self.disk.recycle(path, cancel)
    }

    fn exists(&self, path: &str) -> bool {
        self.disk.exists(path)
    }

    fn create_folder(&self, path: &str) -> io::Result<()> {
        self.disk.create_folder(path)
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.disk.rename(from, to)
    }

    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        self.disk.remove_empty_folder(path)
    }

    fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
        let size = self
            .disk
            .look(path)?
            .filter(|entry| !entry.folder)
            .map_or(0, |entry| entry.size);
        self.disk.delete(path, folder)?;
        FREED.fetch_add(size, Ordering::Relaxed);
        Ok(())
    }

    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        self.disk.everything(top)
    }

    fn is_busy(&self, path: &str) -> bool {
        self.disk.is_busy(path)
    }
}
