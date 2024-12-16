//! The same odd pieces of text, made at random, given to the reference implementation
//! and to this one: both must say the same, to the letter.
//!
//! Set DUSTPAN_REFERENCE to the folder that holds the reference package to run it.

use std::io::Write as _;
use std::process::{Command, Stdio};

use dustpan_core::paths;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len())]
    }
}

fn our_text(value: &str) -> Vec<String> {
    vec![
        paths::tidy(value),
        paths::parent(value),
        paths::name(value).to_string(),
        paths::join("C:\\a\\b", value),
        paths::key(value),
    ]
}

fn strange_text(random: &mut Random) -> String {
    let pieces = [
        "C:", "d:", "D:\\", "\\", "\\\\", "/", ".", "..", "a", "B", " ", "  ", "con", "nul", "com1", "lpt",
        ":", "*", "?", "server", "UNC", "1", "2", "12", "-", ",", "k", "kb", "M", "w", "y", "d", "ä", "ß",
        "Σ", "İ", "\t", "0",
    ];
    (0..random.below(9)).map(|_| *random.pick(&pieces)).collect()
}

#[test]
fn says_what_the_reference_says() {
    let Some(reference) = std::env::var_os("DUSTPAN_REFERENCE") else {
        eprintln!("skipped: DUSTPAN_REFERENCE is not set");
        return;
    };
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let texts: Vec<String> = (0..20_000).map(|_| strange_text(&mut random)).collect();

    let job = serde_json::json!({ "texts": texts }).to_string();
    let driver = concat!(env!("CARGO_MANIFEST_DIR"), "\\tests\\driver.py");
    let mut python = Command::new("python")
        .args(["-B", "-X", "utf8", driver])
        .arg(reference)
        .env("COLUMNS", "80")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python is needed for this test");
    let mut input = python.stdin.take().unwrap();
    let writer = std::thread::spawn(move || input.write_all(job.as_bytes()).unwrap());
    let out = python.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(out.status.success(), "the reference failed");
    let theirs: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();

    let mut wrong = Vec::new();
    for (i, value) in texts.iter().enumerate() {
        let mine = our_text(value);
        let their: Vec<String> = serde_json::from_value(theirs["texts"][i].clone()).unwrap();
        if mine != their {
            wrong.push(format!("{value:?}\n  reference {their:?}\n  this      {mine:?}"));
        }
    }
    println!("{} texts", texts.len());
    let count = wrong.len();
    wrong.truncate(8);
    assert!(
        wrong.is_empty(),
        "{count} differ, the first:\n{}",
        wrong.join("\n")
    );
}
