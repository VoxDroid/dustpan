//! Tells what on a Windows drive can go, and why.
//!
//! When in doubt it refuses: a folder that stays costs some space, a folder that
//! goes by mistake costs somebody's work.

#![deny(missing_debug_implementations)]

pub mod ages;
pub mod disk;
pub mod guard;
pub mod measure;
pub mod memory;
pub mod paths;
pub mod places;
pub mod sizes;
pub mod table;

pub use disk::{Disk, Entry, Link, RealDisk};
pub use guard::Guard;
pub use measure::{measure, Measure};
pub use memory::MemoryDisk;
pub use places::Places;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
