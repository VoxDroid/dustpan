//! The commands. `main` gives them the real computer; the tests a made-up one.

#![deny(unsafe_op_in_unsafe_fn, missing_debug_implementations)]

use std::io::Write;
use std::sync::Arc;

use dustpan_core::examine::now;
use dustpan_core::report;
use dustpan_core::{paths, rules, Answer, Examiner, Guard, NoPlaces, Places, RealDisk};

/// Everything a command gets from the outside.
pub struct Env<'a> {
    pub places: &'a dyn Fn() -> Result<Places, NoPlaces>,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
}

impl std::fmt::Debug for Env<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Env").finish_non_exhaustive()
    }
}

const HELP: &str = "usage: dustpan command ...

  rules              list what can be cleaned and the evidence it needs
  why <path>         explain why a folder would or would not be offered";

/// Returns the exit code.
pub fn run(words: &[String], env: Env) -> u8 {
    let Env { places, out, err } = env;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["why", path] => why(path, places, out),
        ["rules"] => {
            let _ = writeln!(out, "{}", report::rules(rules()).join("\n"));
            Ok(())
        }
        [] | ["-h" | "--help"] => {
            let _ = writeln!(out, "{HELP}");
            Ok(())
        }
        _ => Err(HELP.to_string()),
    };
    let _ = out.flush();
    match done {
        Ok(()) => 0,
        Err(text) => {
            let _ = writeln!(err, "{text}");
            1
        }
    }
}

fn why(path: &str, places: &dyn Fn() -> Result<Places, NoPlaces>, out: &mut dyn Write) -> Result<(), String> {
    let places = places().map_err(|e| e.to_string())?;
    let examiner = Examiner::new(Arc::new(RealDisk::new()), Guard::new(places), now());
    let fitting: Vec<_> = rules()
        .iter()
        .filter(|rule| !rule.names.is_empty() && rule.fits(paths::name(path)))
        .collect();
    let answers: Vec<Answer> = fitting.iter().map(|rule| examiner.examine(rule, path)).collect();
    if let Some(find) = answers.iter().find_map(Answer::find) {
        let _ = writeln!(out, "It may go: {}.", find.rule.title);
        return Ok(());
    }
    for answer in &answers {
        if let Answer::Left(left) = answer {
            let _ = writeln!(out, "It stays: {}.", left.why);
        }
    }
    if answers.is_empty() {
        let _ = writeln!(out, "It stays: dustpan does not know what this is.");
    }
    Ok(())
}
