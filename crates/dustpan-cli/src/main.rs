//! `dustpan`: the command line.

use std::io::{self, IsTerminal};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use dustpan_cli::{run, Env};
use dustpan_core::Places;

static CANCEL: AtomicBool = AtomicBool::new(false);
fn stop() {
    CANCEL.store(true, Ordering::SeqCst);
}

fn main() -> ExitCode {
    dustpan_core::show_cloud_files();
    if let Err(error) = dustpan_core::on_ctrl_c(stop) {
        eprintln!("{}", dustpan_core::strerror(&error));
        return ExitCode::from(1);
    }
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
            progress: io::stderr().is_terminal(),
            cancel: &CANCEL,
        },
    );
    ExitCode::from(code)
}
