//! `dustpan`: the command line.

use std::io;
use std::process::ExitCode;

use dustpan_cli::run;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = io::stdout();
    let code = run(&args, &mut out);
    ExitCode::from(code)
}
