//! Keeps a list of everything that was cleaned.

use std::io::{self, Write as _};

use crate::examine::Find;
use crate::paths;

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

fn line(how: &str, find: &Find) -> String {
    let mut out = format!(
        "{{\"how\": {}, \"rule\": {}, \"path\": {}, \"size\": {}",
        quoted(how),
        quoted(find.rule.key),
        quoted(&find.path),
        find.measure.size
    );
    out.push('}');
    out
}

impl Log {
    /// Called before and after, so a crash leaves a trace.
    pub fn add(&self, how: &str, finds: &[&Find]) -> io::Result<()> {
        std::fs::create_dir_all(paths::parent(&self.path))?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        for find in finds {
            writeln!(file, "{}", line(how, find))?;
        }
        Ok(())
    }
}
