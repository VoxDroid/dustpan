//! What has been found, and what may be cleaned.
//!
//! The window only ever sends numbers and a token back, never a path. What a number
//! means is looked up here, among the things the engine itself has found.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::computer::Computer;

pub struct Session {
    pub computer: Computer,
    busy: AtomicBool,
}

/// While this lives, nothing else can start.
pub struct Busy<'a>(&'a Session);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::SeqCst);
    }
}

impl Session {
    pub fn new(computer: Computer) -> Self {
        Session {
            computer,
            busy: AtomicBool::new(false),
        }
    }

    /// Starts a job, unless one is running.
    pub fn start(&self) -> Result<Busy<'_>, String> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err("Dustpan is still busy with something else.".into());
        }
        Ok(Busy(self))
    }
}
