//! Where things are on this computer.

use crate::paths;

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
        for name in ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos"] {
            keep.push((name.to_lowercase(), paths::join(&profile, name)));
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
