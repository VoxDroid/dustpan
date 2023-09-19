//! Says no. Every path goes through here before anything may touch it.
//!
//! `refuse` gives the reason a path must be left alone, or None when it may go.
//! When in doubt it refuses: a folder that stays costs some space, a folder that
//! goes by mistake costs somebody's work.

use crate::paths;

/// Why the path must be left alone.
pub fn refuse(path: &str) -> Option<&'static str> {
    if !paths::lettered(path) || paths::tidy(path) != path {
        return Some("not a full path on a drive");
    }
    if paths::odd(path) {
        return Some("a name Windows may read differently");
    }
    if paths::depth(path) < 2 {
        return Some("too close to the top of the drive");
    }
    None
}
