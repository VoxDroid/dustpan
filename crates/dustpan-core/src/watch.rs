//! Cancelling, counting and the threads that do the reading.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use rayon::{ThreadPool, ThreadPoolBuilder};
use serde::Serialize;

use crate::examine::Find;

/// The cancel flag was set; there is no answer, not even a partial one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("stopped")
    }
}

impl std::error::Error for Cancelled {}

/// What has been read so far. A folder that is looked at twice counts twice.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub folders: u64,
    pub files: u64,
    pub bytes: u64,
    /// The folder that is being read.
    pub current: String,
}

/// What a long job tells while it runs. Always called on the thread that started it.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Progress<'a> {
    /// A few times a second.
    Counts(Counts),
    /// Each find, as soon as it is known.
    Found { find: &'a Find },
}

#[derive(Debug)]
pub(crate) struct Watch<'a> {
    cancel: &'a AtomicBool,
    folders: AtomicU64,
    files: AtomicU64,
    bytes: AtomicU64,
    current: Mutex<String>,
}

impl<'a> Watch<'a> {
    pub fn new(cancel: &'a AtomicBool) -> Self {
        Watch {
            cancel,
            folders: 0.into(),
            files: 0.into(),
            bytes: 0.into(),
            current: Mutex::default(),
        }
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    pub fn folder(&self, path: &str, files: u64, bytes: u64) {
        self.folders.fetch_add(1, Ordering::Relaxed);
        self.files.fetch_add(files, Ordering::Relaxed);
        self.bytes.fetch_add(bytes, Ordering::Relaxed);
        // Whoever comes while another writes it just leaves it.
        if let Ok(mut current) = self.current.try_lock() {
            path.clone_into(&mut current);
        }
    }

    pub fn counts(&self) -> Counts {
        Counts {
            folders: self.folders.load(Ordering::Relaxed),
            files: self.files.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            current: self.current.lock().map(|c| c.clone()).unwrap_or_default(),
        }
    }
}

/// Threads of our own, with room on their stacks for work that waits on other work.
pub(crate) fn pool() -> &'static ThreadPool {
    static POOL: LazyLock<ThreadPool> = LazyLock::new(|| {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(4, 32));
        ThreadPoolBuilder::new()
            .num_threads(threads)
            .stack_size(16 << 20)
            .thread_name(|n| format!("dustpan-{n}"))
            .build()
            .expect("threads")
    });
    &POOL
}
