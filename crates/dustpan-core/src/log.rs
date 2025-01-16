//! Keeps a list of everything that was cleaned.

use std::io::{self, Write as _};

use crate::examine::Find;
use crate::{paths, win};

#[derive(Debug, Clone)]
pub struct Log {
    pub path: String,
}

impl Log {
    pub fn new(folder: &str) -> Self {
        Log {
            path: paths::join(folder, "history.jsonl"),
        }
    }
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn line(time: &str, how: &str, find: &Find) -> String {
    let mut out = format!(
        "{{\"time\": {}, \"how\": {}, \"rule\": {}, \"path\": {}, \"size\": {}",
        quoted(time),
        quoted(how),
        quoted(find.rule.key),
        quoted(&find.path),
        find.measure.size
    );
    out.push('}');
    out
}

fn stamp() -> String {
    let [year, month, day, hour, minute, second] = win::local_time();
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

impl Log {
    /// Called before and after, so a crash leaves a trace.
    pub fn add(&self, how: &str, finds: &[&Find]) -> io::Result<()> {
        std::fs::create_dir_all(paths::parent(&self.path))?;
        let now = stamp();
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        let text: String = finds.iter().map(|find| line(&now, how, find) + "\n").collect();
        file.write_all(text.as_bytes())
    }
}
