//! Cancelling, counting and the threads that do the reading.

use std::sync::atomic::{AtomicBool, Ordering};

/// The cancel flag was set; there is no answer, not even a partial one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("stopped")
    }
}

impl std::error::Error for Cancelled {}

#[derive(Debug)]
pub(crate) struct Watch<'a> {
    cancel: &'a AtomicBool,
}

impl<'a> Watch<'a> {
    pub fn new(cancel: &'a AtomicBool) -> Self {
        Watch { cancel }
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}
