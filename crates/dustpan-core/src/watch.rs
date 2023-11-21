//! Cancelling, counting and the threads that do the reading.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use rayon::{ThreadPool, ThreadPoolBuilder};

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

/// Threads of our own, with room on their stacks for work that waits on other work.
pub(crate) fn pool() -> &'static ThreadPool {
    static POOL: OnceLock<ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(4, 32));
        ThreadPoolBuilder::new()
            .num_threads(threads)
            .stack_size(16 << 20)
            .thread_name(|n| format!("dustpan-{n}"))
            .build()
            .expect("threads")
    })
}
