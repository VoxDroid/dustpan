//! The commands, away from `main` so that the tests can run them.

#![deny(unsafe_op_in_unsafe_fn, missing_debug_implementations)]

use std::io::Write;

use dustpan_core::report;
use dustpan_core::rules;

const HELP: &str = "usage: dustpan command ...

  rules              list what can be cleaned and the evidence it needs";

/// Returns the exit code.
pub fn run(words: &[String], out: &mut dyn Write) -> u8 {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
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
    match done {
        Ok(()) => 0,
        Err(text) => {
            let _ = writeln!(out, "{text}");
            1
        }
    }
}
