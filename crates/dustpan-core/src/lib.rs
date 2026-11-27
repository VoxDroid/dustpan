//! Finds what eats a Windows drive, and cleans only what somebody confirms.
//!
//! When in doubt it refuses: a folder that stays costs some space, a folder that
//! goes by mistake costs somebody's work.

#![deny(unsafe_op_in_unsafe_fn, missing_debug_implementations)]

pub mod advice;
pub mod ages;
pub mod biggest;
pub mod clean;
pub mod disk;
pub mod examine;
pub mod gitindex;
pub mod guard;
pub mod log;
pub mod measure;
pub mod memory;
pub mod paths;
pub mod pick;
pub mod places;
pub mod recycle;
pub mod remove;
pub mod report;
pub mod rules;
pub mod scan;
pub mod shell;
pub mod sizes;
pub mod table;
mod together;
mod watch;
#[allow(unsafe_code)]
mod win;

pub use clean::{Cleaner, Outcome, Stopped};
pub use disk::{Disk, Entry, Identity, Link, RealDisk};
pub use examine::{Answer, Evidence, Examiner, Find, Left};
pub use guard::Guard;
pub use log::{History, Log, MemoryLog};
pub use measure::{Measure, measure, measure_until};
pub use memory::MemoryDisk;
pub use places::{NoPlaces, Places};
pub use recycle::{Hands, NotRecycled, RecycleError, System};
pub use rules::{Level, Rule, rules};
pub use scan::{scan, scan_all, scan_homes};
pub use shell::{DriveInfo, drives, open_recycle_bin, show_in_explorer};
pub use together::Together;
pub use watch::{Cancelled, Counts, Progress};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Ask Windows not to pass off cloud files as plain ones. Call this first thing;
/// `RealDisk::new` does it too.
pub fn show_cloud_files() {
    win::show_cloud_files();
}

/// True when this process runs with administrator rights.
pub fn is_admin() -> bool {
    win::is_admin()
}

/// True when both input and output are a console window, so that somebody is there.
pub fn at_a_console() -> bool {
    win::at_a_console()
}

/// Calls `stop` whenever Ctrl+C or Ctrl+Break is pressed in the console, instead of
/// letting Windows end the process.
pub fn on_ctrl_c(stop: fn()) -> std::io::Result<()> {
    win::on_ctrl_c(stop)
}

/// What Windows says about an error, without the number.
pub fn strerror(error: &std::io::Error) -> String {
    let mut text = error.to_string();
    if let Some(code) = error.raw_os_error() {
        let end = format!(" (os error {code})");
        if let Some(cut) = text.strip_suffix(&end) {
            text = cut.trim_end_matches(|c: char| c <= ' ' || c == '.').to_string();
        }
    }
    text
}
