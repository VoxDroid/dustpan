//! Keeps a list of everything that was cleaned.

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::sync::{Mutex, PoisonError};

use crate::examine::Find;
use crate::{paths, win};

/// Where the cleaner writes down what it does. Called before and after, so a crash
/// leaves a trace.
pub trait History: Sync {
    fn add(&self, how: &str, finds: &[&Find], note: &str) -> io::Result<()>;
}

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

/// A JSON string with only plain characters in it, as Python writes it.
fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for unit in text.encode_utf16() {
        match unit {
            0x22 => out.push_str("\\\""),
            0x5C => out.push_str("\\\\"),
            0x0A => out.push_str("\\n"),
            0x0D => out.push_str("\\r"),
            0x09 => out.push_str("\\t"),
            0x08 => out.push_str("\\b"),
            0x0C => out.push_str("\\f"),
            0x20..=0x7F => out.push(char::from(unit as u8)),
            _ => {
                let _ = write!(out, "\\u{unit:04x}");
            }
        }
    }
    out.push('"');
    out
}

fn line(time: &str, how: &str, find: &Find, note: &str) -> String {
    let mut out = format!(
        "{{\"time\": {}, \"how\": {}, \"rule\": {}, \"path\": {}, \"size\": {}",
        quoted(time),
        quoted(how),
        quoted(find.rule.key),
        quoted(&find.path),
        find.measure.size
    );
    if !note.is_empty() {
        let _ = write!(out, ", \"note\": {}", quoted(note));
    }
    out.push('}');
    out
}

fn stamp() -> String {
    let [year, month, day, hour, minute, second] = win::local_time();
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

impl History for Log {
    fn add(&self, how: &str, finds: &[&Find], note: &str) -> io::Result<()> {
        std::fs::create_dir_all(paths::parent(&self.path))?;
        let now = stamp();
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        let text: String = finds
            .iter()
            .map(|find| line(&now, how, find, note) + "\r\n")
            .collect();
        file.write_all(text.as_bytes())
    }
}

/// Keeps the lines in memory, for a demo.
#[derive(Debug, Default)]
pub struct MemoryLog(Mutex<Vec<String>>);

impl MemoryLog {
    pub fn lines(&self) -> Vec<String> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl History for MemoryLog {
    fn add(&self, how: &str, finds: &[&Find], note: &str) -> io::Result<()> {
        let now = stamp();
        let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        lines.extend(finds.iter().map(|find| line(&now, how, find, note)));
        Ok(())
    }
}
