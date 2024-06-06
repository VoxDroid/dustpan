//! `dustpan`: the command line.

use std::io;
use std::process::ExitCode;

use dustpan_cli::{run, Env};
use dustpan_core::Places;

fn main() -> ExitCode {
    dustpan_core::show_cloud_files();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut out, mut err) = (io::stdout(), io::stderr());
    let code = run(
        &args,
        Env {
            places: &Places::from_system,
            out: &mut out,
            err: &mut err,
        },
    );
    ExitCode::from(code)
}
