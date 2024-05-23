//! The commands, away from `main` so that the tests can run them.

#![deny(unsafe_op_in_unsafe_fn, missing_debug_implementations)]

use std::io::Write;

use dustpan_core::report;
use dustpan_core::rules;

/// Returns the exit code.
pub fn run(words: &[String], out: &mut dyn Write) -> u8 {
    if words != ["rules"] {
        let _ = writeln!(out, "usage: dustpan rules");
        return 2;
    }
    let _ = writeln!(out, "{}", report::rules(rules()).join("\n"));
    0
}
