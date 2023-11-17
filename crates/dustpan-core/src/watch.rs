//! Stopping a job.

use std::sync::atomic::{AtomicBool, Ordering};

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
