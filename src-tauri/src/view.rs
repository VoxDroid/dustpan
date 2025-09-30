//! What the window is told. The other half is in src/lib/contract.ts.

use dustpan_core::paths;
use dustpan_core::report::{self, Row};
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

/// One line of the log: a find, or many small ones of one kind.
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
    pub parts: usize,
}

impl Find {
    pub fn new(id: u32, row: &Row, base: &str) -> Self {
        let first = &row.finds[0];
        let rule = first.rule;
        let many = row.finds.len() > 1;
        let folder = paths::parent(&first.path);
        Find {
            id,
            rule: rule.key,
            title: rule.title,
            name: name(row),
            path: if many { folder.clone() } else { first.path.clone() },
            place: report::short(if many { &folder } else { &first.path }, base),
            size: row.size(),
            files: row.finds.iter().map(|f| f.measure.files).sum(),
            parts: row.finds.len(),
        }
    }
}

/// What somebody would call it: the project a build belongs to, not `target`.
fn name(row: &Row) -> String {
    let first = &row.finds[0];
    let rule = first.rule;
    let count = report::thousands(row.finds.len());
    if row.finds.len() > 1 {
        return format!("{count} places");
    }
    let own = match (rule.home, rule.each) {
        (Some(_), false) => return rule.title.to_string(),
        (Some(_), true) => paths::name(&first.path).to_string(),
        (None, _) => paths::name(&paths::parent(&first.path)).to_string(),
    };
    report::visible(&own)
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ScanEvent {
    Done { finds: Vec<Find> },
}
