//! The made-up computer of somebody called Sam, for looking around and for screenshots.

use std::collections::HashMap;
use std::sync::OnceLock;

use dustpan_core::{examine, paths, MemoryDisk, Places};
use serde::Deserialize;

const DATA: &str = include_str!("../../demo.json");

#[derive(Deserialize)]
struct Data {
    home: String,
    places: HashMap<String, String>,
    /// Path, size, days since it changed, and what is in it when that matters.
    files: Vec<(String, u64, f64, Option<String>)>,
    links: Vec<String>,
    cloud: Vec<String>,
    locked: Vec<String>,
    git: HashMap<String, Vec<String>>,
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
