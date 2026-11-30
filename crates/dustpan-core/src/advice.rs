//! Caches that have an owner: dustpan shows them but never touches them.
//!
//! Their own tools know what is still needed, and some of them (uv, for one) say
//! that nobody else may change the folder. So here is only where they are and the
//! command that empties them.

use std::io;

use serde::Serialize;

use crate::disk::{Disk, Entry, Link};
use crate::{paths, places::Places};

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cache {
    pub title: &'static str,
    /// True when it is below the local application data, else below the profile.
    pub local: bool,
    pub below: &'static [&'static str],
    pub command: &'static str,
    pub source: &'static str,
}

impl Cache {
    pub fn path(&self, places: &Places) -> String {
        let base = if self.local {
            &places.local
        } else {
            &places.profile
        };
        self.below
            .iter()
            .fold(base.clone(), |path, name| paths::join(&path, name))
    }
}

const fn cache(
    title: &'static str,
    local: bool,
    below: &'static [&'static str],
    command: &'static str,
    source: &'static str,
) -> Cache {
    Cache {
        title,
        local,
        below,
        command,
        source,
    }
}

const NUGET: &str =
    "https://learn.microsoft.com/en-us/nuget/consume-packages/managing-the-global-packages-and-cache-folders";

pub const CACHES: [Cache; 9] = [
    cache(
        "pip",
        true,
        &["pip", "Cache"],
        "pip cache purge",
        "https://pip.pypa.io/en/stable/topics/caching/",
    ),
    cache(
        "Yarn 1",
        true,
        &["Yarn", "Cache"],
        "yarn cache clean",
        "https://classic.yarnpkg.com/lang/en/docs/cli/cache/",
    ),
    cache(
        "NuGet packages",
        false,
        &[".nuget", "packages"],
        "dotnet nuget locals global-packages --clear",
        NUGET,
    ),
    cache(
        "NuGet downloads",
        true,
        &["NuGet", "v3-cache"],
        "dotnet nuget locals http-cache --clear",
        NUGET,
    ),
    cache(
        "Go builds",
        true,
        &["go-build"],
        "go clean -cache",
        "https://pkg.go.dev/cmd/go",
    ),
    cache(
        "Go modules",
        false,
        &["go", "pkg", "mod"],
        "go clean -modcache",
        "https://pkg.go.dev/cmd/go",
    ),
    cache(
        "pnpm store",
        true,
        &["pnpm", "store"],
        "pnpm store prune",
        "https://pnpm.io/cli/store",
    ),
    cache(
        "Playwright browsers",
        true,
        &["ms-playwright"],
        "npx playwright uninstall --all",
        "https://playwright.dev/docs/browsers",
    ),
    cache(
        "uv",
        true,
        &["uv", "cache"],
        "uv cache clean",
        "https://docs.astral.sh/uv/concepts/cache/",
    ),
];

/// The caches that exist here.
pub fn present(disk: &dyn Disk, places: &Places) -> io::Result<Vec<(Cache, Entry)>> {
    let mut out = Vec::new();
    for cache in CACHES {
        if let Some(entry) = disk.look(&cache.path(places))?
            && entry.folder
            && entry.link == Link::Plain
        {
            out.push((cache, entry));
        }
    }
    Ok(out)
}
