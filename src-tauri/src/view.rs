//! What the window is told. The other half is in src/lib/contract.ts.

use dustpan_core::paths;
use dustpan_core::report;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    pub root: String,
    pub label: String,
    pub total: u64,
    pub free: u64,
}

impl From<dustpan_core::DriveInfo> for Drive {
    fn from(drive: dustpan_core::DriveInfo) -> Self {
        Drive {
            root: drive.root,
            label: drive.label,
            total: drive.total,
            free: drive.free,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub version: &'static str,
    pub demo: bool,
    pub home: String,
    pub drives: Vec<Drive>,
}

/// One line of the log.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Find {
    pub id: u32,
    pub rule: &'static str,
    pub title: &'static str,
    pub name: String,
    pub path: String,
    pub place: String,
    pub size: u64,
    pub files: u64,
}

impl Find {
    pub fn new(id: u32, find: &dustpan_core::Find, base: &str) -> Self {
        Find {
            id,
            rule: find.rule.key,
            title: find.rule.title,
            name: name(find),
            path: find.path.clone(),
            place: report::short(&find.path, base),
            size: find.measure.size,
            files: find.measure.files,
        }
    }
}

/// What somebody would call it: the project a build belongs to, not `target`.
fn name(find: &dustpan_core::Find) -> String {
    let own = match (find.rule.home, find.rule.each) {
        (Some(_), false) => return find.rule.title.to_string(),
        (Some(_), true) => paths::name(&find.path).to_string(),
        (None, _) => paths::name(&paths::parent(&find.path)).to_string(),
    };
    report::visible(&own)
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ScanEvent {
    Done { finds: Vec<Find> },
}
