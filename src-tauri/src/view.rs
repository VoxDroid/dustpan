//! What the window is told. The other half is in src/lib/contract.ts.

use dustpan_core::biggest::Sort;
use dustpan_core::report::{self, Row};
use dustpan_core::{Evidence, Left as Kept, Level, paths};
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
    pub admin: bool,
    pub home: String,
    pub drives: Vec<Drive>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Piece {
    pub name: String,
    pub size: u64,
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
    pub changed: f64,
    pub level: Level,
    pub evidence: Vec<Evidence>,
    pub rebuild: &'static str,
    pub source: &'static str,
    pub parts: usize,
    pub biggest: Vec<Piece>,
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
            path: if many { folder } else { first.path.clone() },
            place: if many {
                places(row, base)
            } else {
                report::short(&first.path, base)
            },
            size: row.size(),
            files: row.finds.iter().map(|f| f.measure.files).sum(),
            changed: row.changed() * 1000.0,
            level: rule.level,
            evidence: first.evidence.clone(),
            rebuild: rule.rebuild,
            source: rule.source,
            parts: row.finds.len(),
            biggest: if many { pieces(row, base, 3) } else { Vec::new() },
        }
    }
}

/// The biggest things that a line stands for.
pub fn pieces(row: &Row, base: &str, most: usize) -> Vec<Piece> {
    let mut finds: Vec<_> = row.finds.iter().collect();
    finds.sort_by_key(|f| std::cmp::Reverse(f.measure.size));
    finds
        .into_iter()
        .take(most)
        .map(|f| Piece {
            name: report::short(&f.path, base),
            size: f.measure.size,
        })
        .collect()
}

/// What somebody would call it: the project a build belongs to, not `target`.
fn name(row: &Row) -> String {
    let first = &row.finds[0];
    let rule = first.rule;
    let count = report::thousands(row.finds.len());
    if row.finds.len() > 1 {
        return match rule.key {
            "old-temp" => format!("{count} small things"),
            "crash-dumps" => format!("{count} crash dumps"),
            "python-bytecode" => format!("bytecode in {count} places"),
            _ => format!("{count} places"),
        };
    }
    let own = match (rule.home, rule.each) {
        (Some(_), false) => return rule.title.to_string(),
        (Some(_), true) => paths::name(&first.path).to_string(),
        (None, _) => paths::name(&paths::parent(&first.path)).to_string(),
    };
    report::visible(&own)
}

/// Where many things are: their one folder, or the first names on the way to them.
fn places(row: &Row, base: &str) -> String {
    let mut folders: Vec<String> = row
        .finds
        .iter()
        .map(|f| report::short(&paths::parent(&f.path), base))
        .collect();
    folders.sort_unstable();
    folders.dedup();
    if let [only] = folders.as_slice() {
        return only.clone();
    }
    let mut tops: Vec<&str> = folders
        .iter()
        .map(|f| f.split('\\').next().unwrap_or(f))
        .collect();
    tops.dedup();
    let more = tops.len().saturating_sub(4);
    tops.truncate(4);
    let more = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    format!("{}{more}", tops.join(", "))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Left {
    pub name: String,
    pub path: String,
    pub place: String,
    pub title: &'static str,
    pub why: String,
}

impl Left {
    pub fn new(left: &Kept, base: &str) -> Self {
        Left {
            name: report::visible(paths::name(&paths::parent(&left.path))),
            place: report::short(&left.path, base),
            path: left.path.clone(),
            title: left.rule.title,
            why: left.why.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cache {
    pub title: &'static str,
    pub path: String,
    pub size: u64,
    pub command: &'static str,
    pub source: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ScanEvent {
    Progress {
        folders: u64,
        files: u64,
        bytes: u64,
        r#where: String,
    },
    Find {
        find: Find,
    },
    Done {
        finds: Vec<Find>,
        left: Vec<Left>,
        caches: Vec<Cache>,
        seconds: f64,
        stopped: bool,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Walked {
    pub folders: u64,
    pub files: u64,
    pub bytes: u64,
    pub r#where: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Way {
    Recycle,
    Delete,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checked {
    pub id: u32,
    /// Why it stays, or a part of it.
    pub why: String,
    pub goes: Way,
    /// How many things of this line may go, and their size.
    pub count: usize,
    pub size: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub token: String,
    pub items: Vec<Checked>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CleanEvent {
    Working {
        id: u32,
    },
    Result {
        id: u32,
        done: bool,
        text: String,
        gone: usize,
        size: u64,
        /// Something of it did not go, and is not where it was either.
        moved: bool,
        /// The line as it is now, unless nothing of it is left.
        left: Option<Box<Find>>,
    },
    Done {
        stopped: bool,
        drives: Vec<Drive>,
    },
}

#[derive(Debug, Serialize)]
pub struct Vein {
    pub rule: &'static str,
    pub size: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub folder: bool,
    pub find: Option<u32>,
    pub veins: Vec<Vein>,
    pub mostly: Option<Sort>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rest {
    pub count: usize,
    pub size: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub path: String,
    pub size: u64,
    pub parts: Vec<Part>,
    pub rest: Rest,
    pub locked: u64,
}
