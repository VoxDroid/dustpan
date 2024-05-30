//! `dustpan`: the command line.

use std::io;
use std::process::ExitCode;

use dustpan_cli::run;
use dustpan_core::Places;

fn main() -> ExitCode {
    dustpan_core::show_cloud_files();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = io::stdout();
    let code = run(&args, &Places::from_system, &mut out);
    ExitCode::from(code)
}
