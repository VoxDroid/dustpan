//! Recycles many things from one folder as a single entry in the Recycle Bin.
//!
//! The bin takes a good part of a second for every entry, which is too long for
//! thousands of temp files. So they first move into a new folder next to them,
//! and only that folder goes to the bin. When the bin refuses, everything moves
//! back and each half is tried on its own, so that one awkward file does not
//! keep the others.

use std::collections::HashMap;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::disk::Disk;
use crate::examine::Find;
use crate::recycle::{Hands, NotRecycled, RecycleError};
use crate::remove::running;
use crate::{paths, strerror, win};

/// Give up after the bin has said no this often.
const REFUSALS: u32 = 30;
/// So many names are tried for the folder that goes to the bin.
const TRIES: u32 = 1000;
const NO_TURN: &str = "it did not come to its turn";
/// The shell cannot move longer paths.
const LONGEST: usize = 259;

pub struct Together<'a> {
    disk: &'a dyn Disk,
    hands: &'a dyn Hands,
    again: &'a dyn Fn(&Find) -> String,
    progress: &'a dyn Fn(&str),
    cancel: &'a AtomicBool,
    answers: HashMap<String, String>,
    stopped: bool,
    refusals: u32,
}

impl std::fmt::Debug for Together<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Together")
            .field("answers", &self.answers)
            .finish_non_exhaustive()
    }
}

/// Whatever happens: nothing may be left behind in the box.
struct Open<'a> {
    hands: &'a dyn Hands,
    path: String,
    /// The paths of what is in it.
    moved: Vec<String>,
    /// Something is in it that nobody agreed to and that cannot get out again.
    stranger: bool,
}

impl Open<'_> {
    /// Returns what became of each: `why`, or where it is stuck.
    fn put_back(&mut self, why: &str) -> Vec<(String, String)> {
        let mut answers = Vec::new();
        // One by one, so that a panic at one of them leaves the others to `drop`.
        while let Some(path) = self.moved.pop() {
            let inside = paths::join(&self.path, paths::name(&path));
            let answer = match self.hands.rename(&inside, &path) {
                Ok(()) => why.to_string(),
                Err(_) => format!("it was not cleaned, but it is now {inside}"),
            };
            answers.push((path, answer));
        }
        // Refused while something is still in it.
        let _ = self.hands.remove_empty_folder(&self.path);
        self.path.clear();
        answers
    }
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        // Only still there when something panicked on the way.
        while !self.path.is_empty() {
            let before = self.moved.len();
            let end = catch_unwind(AssertUnwindSafe(|| self.put_back("")));
            if end.is_err() && self.moved.len() == before {
                break;
            }
        }
    }
}

impl<'a> Together<'a> {
    /// `again` says why a find must stay after all, or ''.
    pub fn new(
        disk: &'a dyn Disk,
        hands: &'a dyn Hands,
        again: &'a dyn Fn(&Find) -> String,
        progress: &'a dyn Fn(&str),
        cancel: &'a AtomicBool,
    ) -> Self {
        Together {
            disk,
            hands,
            again,
            progress,
            cancel,
            answers: HashMap::new(),
            stopped: false,
            refusals: 0,
        }
    }

    fn held(&self) -> bool {
        self.stopped || self.cancel.load(Ordering::SeqCst)
    }

    /// For each find, why it stayed, or '' when it went; and whether it was stopped.
    /// All finds must be in the same folder.
    pub fn clean(mut self, finds: &[Find]) -> (Vec<String>, bool) {
        let mut why = "stopped before it".to_string();
        if !self.held() {
            let all: Vec<&Find> = finds.iter().collect();
            if let Err(error) = self.part(&all) {
                why = strerror(&error);
            }
        }
        let stopped = self.held();
        let answers = finds
            .iter()
            .map(|f| self.answers.get(&f.path).cloned().unwrap_or_else(|| why.clone()))
            .collect();
        (answers, stopped)
    }

    fn part(&mut self, finds: &[&Find]) -> io::Result<()> {
        let Some(first) = finds.first() else { return Ok(()) };
        let [_, _, _, hour, minute, second] = win::local_time();
        let stem = paths::join(
            &paths::parent(&first.path),
            &format!("dustpan{hour:02}{minute:02}{second:02}"),
        );
        let path = (0..TRIES)
            .map(|number| format!("{stem}{number}"))
            .find(|path| !self.hands.exists(path))
            .ok_or_else(|| io::Error::other("there is no free name for a folder next to it"))?;
        self.hands.create_folder(&path)?;
        let mut open = Open {
            hands: self.hands,
            path,
            moved: Vec::new(),
            stranger: false,
        };
        let mut moved: Vec<&Find> = Vec::new();
        let mut refused = String::new();
        let mut waiting: &[&Find] = &[];
        for (at, &find) in finds.iter().enumerate() {
            if self.held() {
                break;
            }
            (self.progress)(&find.path);
            let mut why = (self.again)(find);
            if why.is_empty() {
                why = self.move_in(find, &mut open);
            }
            if why.is_empty() {
                moved.push(find);
            }
            self.answers.insert(find.path.clone(), why);
            if open.stranger {
                waiting = &finds[at + 1..];
                break;
            }
        }
        if !moved.is_empty() && !open.stranger && !self.held() {
            match self.hands.recycle(&open.path, self.cancel) {
                Ok(_) => {}
                Err(RecycleError::Stopped) => self.stopped = true,
                Err(RecycleError::Not(NotRecycled(why))) => refused = why,
            }
        }
        let stranger = open.stranger;
        if self.hands.exists(&open.path) {
            let why = if refused.is_empty() { NO_TURN } else { &refused };
            self.answers.extend(open.put_back(why));
        } else {
            open.moved.clear();
            open.path.clear();
            if !refused.is_empty() {
                self.answers
                    .extend(moved.iter().map(|f| (f.path.clone(), refused.clone())));
                moved.clear();
            }
        }
        if stranger && !self.held() {
            // That box stays where it is. The others get a new one.
            let others: Vec<&Find> = moved
                .into_iter()
                .filter(|f| self.answers.get(&f.path).is_some_and(|why| why == NO_TURN))
                .chain(waiting.iter().copied())
                .collect();
            return self.part(&others);
        }
        if refused.is_empty() || self.held() {
            return Ok(());
        }
        self.refusals += 1;
        let left: Vec<&Find> = moved
            .into_iter()
            .filter(|f| self.answers.get(&f.path) == Some(&refused))
            .collect();
        if left.len() > 1 && self.refusals < REFUSALS {
            let half = left.len() / 2;
            for part in [&left[..half], &left[half..]] {
                if !self.held() {
                    self.part(part)?;
                }
            }
        }
        Ok(())
    }

    /// Put one thing in the box. Returns why it stayed, or ''.
    fn move_in(&self, find: &Find, open: &mut Open) -> String {
        let target = paths::join(&open.path, paths::name(&find.path));
        let moved = (|| -> io::Result<String> {
            let items = self.hands.everything(&find.path)?;
            let longest = items
                .iter()
                .map(|(path, _)| path.chars().count())
                .max()
                .unwrap_or(0);
            if longest + target.chars().count() > LONGEST + find.path.chars().count() {
                return Ok("its paths are too long for the Recycle Bin".into());
            }
            let why = running(self.hands, &items, self.cancel);
            if !why.is_empty() || self.held() {
                return Ok(if why.is_empty() { "stopped".into() } else { why });
            }
            self.hands.rename(&find.path, &target)?;
            Ok(String::new())
        })();
        match moved {
            Err(error) => return format!("in use or not allowed: {}", strerror(&error)),
            Ok(why) if !why.is_empty() => return why,
            Ok(_) => {}
        }
        // From here on it is in the box, and has to get out again if anything is wrong.
        open.moved.push(find.path.clone());
        let stuck = format!("it was not cleaned, but it is now {target}");
        let identity = self.disk.identity(&target);
        if identity.as_ref().is_ok_and(|identity| *identity == find.identity) {
            return String::new();
        }
        open.moved.pop();
        match self.hands.rename(&target, &find.path) {
            Ok(()) if identity.is_ok() => "something else has taken its place".into(),
            Ok(()) => "it cannot be read".into(),
            Err(_) => {
                open.stranger = true;
                stuck
            }
        }
    }
}
