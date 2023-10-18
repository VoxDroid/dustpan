//! Says no. Every path goes through here before anything may touch it.
//!
//! `refuse` gives the reason a path must be left alone, or None when it may go.
//! When in doubt it refuses: a folder that stays costs some space, a folder that
//! goes by mistake costs somebody's work.

use std::io;

use crate::disk::{Disk, Link};
use crate::{paths, places::Places};

/// Folders that Windows keeps at the top of a drive.
const TOP: [&str; 18] = [
    "$recycle.bin",
    "system volume information",
    "recovery",
    "boot",
    "efi",
    "windows",
    "windows.old",
    "windowsapps",
    "program files",
    "program files (x86)",
    "programdata",
    "perflogs",
    "$windows.~bt",
    "$windows.~ws",
    "$winreagent",
    "msocache",
    "documents and settings",
    "config.msi",
];

#[derive(Debug, Clone)]
pub struct Guard {
    pub places: Places,
}

impl Guard {
    pub fn new(places: Places) -> Self {
        Guard { places }
    }

    /// `home` is the one folder a rule is about; with `each`, the things directly in it.
    pub fn refuse(&self, path: &str, home: Option<&str>, each: bool) -> Option<String> {
        if !paths::lettered(path) || paths::tidy(path) != path {
            return Some("not a full path on a drive".into());
        }
        if paths::odd(path) {
            return Some("a name Windows may read differently".into());
        }
        if paths::depth(path) < 2 {
            return Some("too close to the top of the drive".into());
        }
        if let Some((name, _)) = self
            .places
            .keep
            .iter()
            .find(|(_, place)| paths::within(place, path))
        {
            return Some(format!("holds {name}"));
        }
        if let Some(shut) = self.shut(path) {
            return Some(shut.into());
        }
        if let Some(home) = home {
            // Application data is only ever touched where a rule points at it.
            let there = if each {
                paths::parent(path)
            } else {
                path.to_string()
            };
            return (paths::key(&there) != paths::key(home)).then(|| "not where the rule says".into());
        }
        self.private(path).map(Into::into)
    }

    /// The reason not to look below this path at all.
    pub fn closed(&self, path: &str) -> Option<&'static str> {
        self.shut(path).or_else(|| self.private(path))
    }

    /// Places that no rule may ever touch.
    fn shut(&self, path: &str) -> Option<&'static str> {
        let after: String = path.chars().skip(3).collect();
        let first = after.split('\\').next().unwrap_or("").to_lowercase();
        let inside = |places: &[String]| places.iter().any(|place| paths::within(path, place));
        if TOP.contains(&first.as_str()) || inside(&self.places.system) {
            return Some("belongs to Windows or to installed programs");
        }
        if inside(&self.places.cloud) {
            return Some("in a synced folder");
        }
        let users = paths::parent(&self.places.profile);
        if paths::within(path, &users)
            && paths::key(path) != paths::key(&users)
            && !paths::within(path, &self.places.profile)
        {
            return Some("belongs to another user");
        }
        None
    }

    /// Places where programs keep their own things.
    fn private(&self, path: &str) -> Option<&'static str> {
        if self.places.data.iter().any(|place| paths::within(path, place)) {
            return Some("application data");
        }
        let profile = paths::key(&self.places.profile);
        std::iter::once(path.to_string())
            .chain(paths::above(path))
            .any(|folder| {
                paths::key(&paths::parent(&folder)) == profile && paths::name(&folder).starts_with('.')
            })
            .then_some("settings of a program")
    }

    /// The reason a path is not what it seems on the disk.
    pub fn linked(&self, disk: &dyn Disk, path: &str) -> io::Result<Option<&'static str>> {
        let Some(found) = disk.look(path)? else {
            return Ok(Some("gone"));
        };
        if found.link != Link::Plain {
            return Ok(Some("a link"));
        }
        for folder in paths::above(path) {
            if disk.look(&folder)?.map_or(true, |step| step.link != Link::Plain) {
                return Ok(Some("reached through a link"));
            }
        }
        if !disk.is_local(path) {
            return Ok(Some("not on a built-in drive"));
        }
        // Short names like PROGRA~1 and drives made with subst end here.
        if paths::key(&disk.real(path)?) != paths::key(path) {
            return Ok(Some("only another name for something else"));
        }
        Ok(None)
    }
}
