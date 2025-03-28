//! `dustpan`: the command line.

use std::io::{self, BufRead, IsTerminal};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use dustpan_cli::{run, Env};
use dustpan_core::{Places, System};

static CANCEL: AtomicBool = AtomicBool::new(false);
/// Set while waiting for an answer, when nothing is under way.
static ASKING: AtomicBool = AtomicBool::new(false);

fn stop() {
    CANCEL.store(true, Ordering::SeqCst);
    // Windows does not interrupt the read, and there is nothing to tidy up.
    if ASKING.load(Ordering::SeqCst) {
        eprintln!("\nStopped.");
        std::process::exit(130);
    }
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
    let mut input = || {
        ASKING.store(true, Ordering::SeqCst);
        let mut line = String::new();
        let read = io::stdin().lock().read_line(&mut line);
        ASKING.store(false, Ordering::SeqCst);
        match read {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_string()),
        }
    };
    let (mut out, mut err) = (io::stdout(), io::stderr());
    let code = run(
        &args,
        Env {
            places: &Places::from_system,
            out: &mut out,
            err: &mut err,
            input: &mut input,
            console: dustpan_core::at_a_console(),
            progress: io::stderr().is_terminal(),
            hands: &System,
            cancel: &CANCEL,
        },
    );
    ExitCode::from(code)
}
