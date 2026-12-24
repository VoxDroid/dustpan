//! What has been found, and what may be cleaned.
//!
//! The window only ever sends numbers and a token back, never a path. What a number
//! means is looked up here, among the things the engine itself has found.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use dustpan_core::biggest::Tree;
use dustpan_core::report::Row;

use crate::computer::Computer;

/// What a review allowed. It is taken out to be used, so it works once.
pub struct Pending {
    pub token: String,
    pub items: Vec<(u32, Vec<dustpan_core::Find>)>,
    pub permanent: bool,
}

#[derive(Default)]
pub struct State {
    pub rows: HashMap<u32, Row>,
    /// The folder that was looked in; places are said from there.
    pub base: String,
    pub pending: Option<Pending>,
    pub tree: Option<Tree>,
}

pub struct Session {
    pub computer: Computer,
    pub cancel: AtomicBool,
    /// Stops a cleaning too, but only between two lines. What is under way is finished.
    pub halt: AtomicBool,
    busy: AtomicBool,
    cleaning: AtomicBool,
    closing: AtomicBool,
    /// A cleaning left something that somebody has to read about.
    pub trouble: AtomicBool,
    state: Mutex<State>,
    /// The page numbers its jobs. A stop can overtake the start of its job, so the
    /// highest number that was stopped is kept as well.
    job: AtomicU32,
    stopped_job: AtomicU32,
}

/// Nothing else can begin until this is dropped.
pub struct Busy<'a>(&'a Session);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.cleaning.store(false, Ordering::SeqCst);
        self.0.busy.store(false, Ordering::SeqCst);
    }
}

impl Session {
    pub fn new(computer: Computer) -> Self {
        Session {
            computer,
            cancel: AtomicBool::new(false),
            halt: AtomicBool::new(false),
            busy: AtomicBool::new(false),
            cleaning: AtomicBool::new(false),
            closing: AtomicBool::new(false),
            trouble: AtomicBool::new(false),
            job: AtomicU32::new(0),
            stopped_job: AtomicU32::new(0),
            state: Mutex::default(),
        }
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a job, unless one is running.
    pub fn begin(&self, job: u32, cleaning: bool) -> Result<(), String> {
        if self.closing() {
            return Err("The window is closing.".into());
        }
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err("Dustpan is still busy with something else.".into());
        }
        self.cancel.store(false, Ordering::SeqCst);
        self.halt.store(false, Ordering::SeqCst);
        self.trouble.store(false, Ordering::SeqCst);
        self.cleaning.store(cleaning, Ordering::SeqCst);
        self.job.store(job, Ordering::SeqCst);
        if self.stopped_job.load(Ordering::SeqCst) >= job {
            self.halt_now();
        }
        Ok(())
    }

    /// Ends the job that was begun, however it ends.
    pub fn busy(&self) -> Busy<'_> {
        Busy(self)
    }

    /// Stops this job, whether it has begun or not, and never a later one.
    pub fn stop(&self, job: u32) {
        self.stopped_job.fetch_max(job, Ordering::SeqCst);
        if self.job.load(Ordering::SeqCst) == job {
            self.halt_now();
        }
    }

    fn halt_now(&self) {
        if self.cleaning.load(Ordering::SeqCst) {
            self.halt.store(true, Ordering::SeqCst);
        } else {
            self.cancel.store(true, Ordering::SeqCst);
        }
    }

    pub fn stopped(&self) -> bool {
        self.cancel.load(Ordering::SeqCst) || self.halt.load(Ordering::SeqCst)
    }

    /// Somebody closes the window. False when it has to stay until the cleaning has
    /// finished what it is at; `closing` then says that it may go.
    pub fn close(&self) -> bool {
        // In this order, so that the end of the cleaning cannot slip in between unseen.
        self.closing.store(true, Ordering::SeqCst);
        if self.cleaning.load(Ordering::SeqCst) {
            self.halt_now();
            return false;
        }
        true
    }

    /// The window stays after all, because there is something to read in it.
    pub fn stay(&self) {
        self.closing.store(false, Ordering::SeqCst);
    }

    pub fn closing(&self) -> bool {
        self.closing.load(Ordering::SeqCst)
    }
}

/// A token nobody can guess: the keys of `RandomState` come from the system.
pub fn token() -> String {
    let part = || RandomState::new().hash_one(std::time::Instant::now());
    format!("{:016x}{:016x}", part(), part())
}
