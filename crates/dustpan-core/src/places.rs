//! Where things are on this computer.

use crate::paths;

#[derive(Debug, Clone, Default)]
pub struct Places {
    pub profile: String,
    /// `(name, folder that must never go)`, in the order they are asked.
    pub keep: Vec<(String, String)>,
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
        keep.push(("local".to_string(), var("LOCALAPPDATA")));
        Places { keep, profile }
    }
}
