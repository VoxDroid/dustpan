//! `dustpan`: the command line.

use std::io;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use dustpan_cli::{run, Env};
use dustpan_core::Places;

fn main() -> ExitCode {
    dustpan_core::show_cloud_files();
    let Ok(args) = std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect::<Result<Vec<_>, _>>()
    else {
        eprintln!("A name that is not valid text cannot be looked at.");
        return ExitCode::from(2);
    };
    let (mut out, mut err) = (io::stdout(), io::stderr());
    let code = run(
        &args,
        Env {
            places: &Places::from_system,
            out: &mut out,
            err: &mut err,
            cancel: &AtomicBool::new(false),
        },
    );
    ExitCode::from(code)
}
