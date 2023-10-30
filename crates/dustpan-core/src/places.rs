//! Where things are on this computer.

use crate::{disk::real_path, paths, win};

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
    pub downloads: String,
}

impl Places {
    /// The user's own temp folder. A TEMP that points elsewhere is ignored.
    pub fn temp(&self) -> String {
        paths::join(&self.local, "Temp")
    }

    /// Ask Windows.
    pub fn from_system() -> Result<Places, NoPlaces> {
        from(win::known_folder)
    }
}

/// Windows did not say where the important folders are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoPlaces(pub String);

impl std::fmt::Display for NoPlaces {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Windows does not say where these are: {}", self.0)
    }
}

impl std::error::Error for NoPlaces {}

const KNOWN: [(&str, u128); 16] = [
    ("profile", 0x5E6C858F_0E22_4760_9AFE_EA3317B67173),
    ("desktop", 0xB4BFCC3A_DB2C_424C_B029_7FE99A87C641),
    ("documents", 0xFDD39AD0_238F_46AF_ADB4_6C85480369C7),
    ("downloads", 0x374DE290_123F_4565_9164_39C4925E467B),
    ("pictures", 0x33E28130_4E1E_4676_835A_98395C3BC3BB),
    ("music", 0x4BD8D571_6D19_48D3_BE97_422220080E43),
    ("videos", 0x18989B1D_99B5_455B_841C_AB7C74E4DDFC),
    ("local", 0xF1B32785_6FBA_4FCF_9D55_7B8E7F157091),
    ("roaming", 0x3EB685DB_65F9_4CF6_A03A_E3EF65729F3D),
    ("locallow", 0xA520A1A4_1780_4FF6_BD18_167343C5AF16),
    ("programdata", 0x62AB5D82_FDC1_4DC3_A9DD_070D1D495D97),
    ("programs", 0x905E63B6_C1BF_494E_B29C_65B732D3D21A),
    ("programs86", 0x7C5A40EF_A0FB_4BFC_874A_C0F2E0B9FA8E),
    ("windows", 0xF38BF404_1D43_42F2_9305_67DE0B28FC23),
    ("public", 0xDFDF76A2_C82A_4D63_906A_5644AC457385),
    ("onedrive", 0xA52BBA46_E9E1_435F_B3D9_28DAA648C0F6),
];

fn from(ask: impl Fn(u128) -> Option<String>) -> Result<Places, NoPlaces> {
    let known: Vec<(&str, String)> = KNOWN
        .iter()
        .filter_map(|&(name, id)| Some((name, ask(id).filter(|p| !p.is_empty())?)))
        .map(|(name, path)| (name, real_path(&path)))
        .collect();
    let get = |wanted: &str| {
        known
            .iter()
            .find(|(name, _)| *name == wanted)
            .map(|(_, path)| path.clone())
    };
    let mut missing: Vec<&str> = [
        "profile",
        "local",
        "roaming",
        "windows",
        "programs",
        "programdata",
    ]
    .into_iter()
    .filter(|name| get(name).is_none())
    .collect();
    if !missing.is_empty() {
        missing.sort_unstable();
        return Err(NoPlaces(missing.join(", ")));
    }
    let mut keep: Vec<(String, String)> = known.iter().map(|(n, p)| ((*n).to_string(), p.clone())).collect();
    let here = std::env::current_dir().map(|p| real_path(&p.to_string_lossy()));
    let own = std::env::current_exe().map(|p| paths::parent(&real_path(&p.to_string_lossy())));
    // Without knowing where it runs, it cannot keep clear of it.
    let (Ok(here), Ok(own)) = (here, own) else {
        return Err(NoPlaces("the folder you are in".into()));
    };
    keep.push(("the folder you are in".into(), here));
    keep.push(("dustpan itself".into(), own));
    let mut cloud: Vec<String> = get("onedrive").into_iter().collect();
    for variable in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(value) = std::env::var_os(variable).filter(|v| !v.is_empty()) {
            cloud.push(real_path(&value.to_string_lossy()));
        }
    }
    let profile = get("profile").unwrap_or_default();
    let mut data: Vec<String> = ["local", "roaming", "locallow"]
        .into_iter()
        .filter_map(get)
        .collect();
    data.push(paths::join(&profile, "AppData"));
    Ok(Places {
        local: get("local").unwrap_or_default(),
        system: ["windows", "programs", "programs86", "programdata", "public"]
            .into_iter()
            .filter_map(get)
            .collect(),
        downloads: get("downloads").unwrap_or_default(),
        keep,
        data,
        cloud,
        profile,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_answer_is_an_error() {
        assert!(super::from(|_| None).is_err());
    }
}
