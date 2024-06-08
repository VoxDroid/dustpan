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

struct Run<'a> {
    places: &'a dyn Fn() -> Result<Places, NoPlaces>,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
}

macro_rules! say {
    ($run:expr) => {{ let _ = writeln!($run.out); }};
    ($run:expr, $($part:tt)*) => {{ let _ = writeln!($run.out, $($part)*); }};
}

const HELP: &str = "usage: dustpan command ...

  rules              list what can be cleaned and the evidence it needs
  why <path>         explain why a folder would or would not be offered";

/// Returns the exit code.
pub fn run(words: &[String], env: Env) -> u8 {
    let Env { places, out, err } = env;
    let mut run = Run { places, out, err };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["why", path] => run.why(path),
        ["rules"] => run.rules(),
        [] | ["-h" | "--help"] => {
            say!(run, "{HELP}");
            Ok(0)
        }
        _ => Err(HELP.to_string()),
    };
    let _ = run.out.flush();
    match done {
        Ok(code) => code,
        Err(text) => {
            let _ = writeln!(run.err, "{text}");
            1
        }
    }
}

impl Run<'_> {
    fn examiner(&self) -> Result<Examiner, String> {
        let places = (self.places)().map_err(|e| e.to_string())?;
        let examiner = Examiner::new(Arc::new(RealDisk::new()), Guard::new(places), now());
        Ok(examiner)
    }

    fn rules(&mut self) -> Result<u8, String> {
        say!(self, "{}", report::rules(rules()).join("\n"));
        Ok(0)
    }

    fn why(&mut self, path: &str) -> Result<u8, String> {
        let examiner = self.examiner()?;
        let fitting: Vec<_> = rules()
            .iter()
            .filter(|rule| !rule.names.is_empty() && rule.fits(paths::name(path)))
            .collect();
        let answers: Vec<Answer> = fitting.iter().map(|rule| examiner.examine(rule, path)).collect();
        if let Some(find) = answers.iter().find_map(Answer::find) {
            say!(self, "It may go: {}.", find.rule.title);
            return Ok(0);
        }
        for answer in &answers {
            if let Answer::Left(left) = answer {
                say!(self, "It stays: {}.", left.why);
            }
        }
        if answers.is_empty() {
            say!(self, "It stays: dustpan does not know what this is.");
        }
        Ok(0)
    }
}
