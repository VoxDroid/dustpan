//! Where things are on this computer.

use crate::{paths, win};

#[derive(Debug, Clone, Default)]
pub struct Places {
    pub profile: String,
    pub local: String,
    /// `(name, folder that must never go)`, in the order they are asked.
    pub keep: Vec<(String, String)>,
    /// Nothing inside these is ours.
    pub system: Vec<String>,
    /// Application data: only by a rule about that spot.
    pub data: Vec<String>,
    /// Synced folders.
    pub cloud: Vec<String>,
}

impl Places {
    /// Read them from the environment.
    pub fn from_system() -> Places {
        let var = |name: &str| std::env::var(name).map_or_else(|_| String::new(), |v| paths::tidy(&v));
        let profile = var("USERPROFILE");
        let mut keep = vec![("profile".to_string(), profile.clone())];
        // These are often moved to another drive, so Windows is asked where they are.
        for (name, id) in MOVABLE {
            if let Some(path) = win::known_folder(id).filter(|p| !p.is_empty()) {
                keep.push((name.to_string(), paths::tidy(&path)));
            }
        }
        let local = var("LOCALAPPDATA");
        keep.push(("local".to_string(), local.clone()));
        let system = [
            "SystemRoot",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramData",
            "PUBLIC",
        ];
        Places {
            system: system.into_iter().map(var).filter(|p| !p.is_empty()).collect(),
            data: vec![local.clone(), var("APPDATA"), paths::join(&profile, "AppData")],
            cloud: Some(var("OneDrive"))
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect(),
            local,
            keep,
            profile,
        }
    }
}

const MOVABLE: [(&str, u128); 6] = [
    ("desktop", 0xB4BFCC3A_DB2C_424C_B029_7FE99A87C641),
    ("documents", 0xFDD39AD0_238F_46AF_ADB4_6C85480369C7),
    ("downloads", 0x374DE290_123F_4565_9164_39C4925E467B),
    ("pictures", 0x33E28130_4E1E_4676_835A_98395C3BC3BB),
    ("music", 0x4BD8D571_6D19_48D3_BE97_422220080E43),
    ("videos", 0x18989B1D_99B5_455B_841C_AB7C74E4DDFC),
];
