//! Cleans what was chosen, after looking at it all over again.

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::examine::{Answer, Examiner, Find};
use crate::log::History;
use crate::recycle::{Hands, NotRecycled, RecycleError, System};
use crate::remove::{RemoveError, aside_name, remove};
use crate::rules::{Level, Look};
use crate::together::Together;
use crate::watch::Watch;
use crate::{paths, strerror};

/// From here on, things from one folder go to the bin as one.
pub const MANY: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub done: bool,
    pub text: String,
    /// It did not go as it should, and is not where it was either. The text says more.
    pub moved: bool,
}

/// The cancel flag was set while cleaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stopped {
    /// What somebody has to know, such as where something is left; may be empty.
    pub message: String,
    /// What was finished before, in the order of the finds.
    pub outcomes: Vec<Outcome>,
}

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Stopped {}

pub struct Cleaner<'a> {
    examiner: &'a Examiner,
    log: &'a dyn History,
    hands: &'a dyn Hands,
    between: Option<&'a AtomicBool>,
}

impl std::fmt::Debug for Cleaner<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cleaner")
            .field("examiner", self.examiner)
            .finish_non_exhaustive()
    }
}

/// How a stop left one thing: what has to be known, and the outcome when it went after all.
#[derive(Default)]
struct Halt {
    message: String,
    finished: Option<Outcome>,
}

fn went(how: &str) -> Outcome {
    Outcome {
        done: true,
        text: how.into(),
        moved: false,
    }
}

fn stopped(message: impl Into<String>, outcomes: Vec<Outcome>) -> Stopped {
    Stopped {
        message: message.into(),
        outcomes,
    }
}

impl<'a> Cleaner<'a> {
    /// `hands` must belong to the same disk as `examiner`.
    pub fn new(examiner: &'a Examiner, log: &'a dyn History, hands: &'a dyn Hands) -> Self {
        Cleaner {
            examiner,
            log,
            hands,
            between: None,
        }
    }

    /// A second flag that only stops between two things, never in the middle of one.
    #[must_use]
    pub fn stop_between(mut self, flag: &'a AtomicBool) -> Self {
        self.between = Some(flag);
        self
    }

    /// For the real computer.
    pub fn real(examiner: &'a Examiner, log: &'a dyn History) -> Self {
        Self::new(examiner, log, &System)
    }

    /// An outcome for each of the finds of one rule. What goes wrong on the disk is
    /// told in the outcome; only the cancel flag ends it early.
    pub fn clean(
        &self,
        finds: &[Find],
        permanent: bool,
        progress: &dyn Fn(&str),
        cancel: &AtomicBool,
    ) -> Result<Vec<Outcome>, Stopped> {
        if cancel.load(Ordering::SeqCst) {
            return Err(stopped("", Vec::new()));
        }
        if self.hands.elevated() {
            let text = "run this without administrator rights";
            return Ok(finds
                .iter()
                .map(|_| Outcome {
                    done: false,
                    text: text.into(),
                    moved: false,
                })
                .collect());
        }
        let Some(first) = finds.first() else {
            return Ok(Vec::new());
        };
        // Only things of one rule from one folder may go as one.
        let folder = paths::parent(&first.path);
        let together = finds.len() >= MANY
            && finds
                .iter()
                .all(|f| f.rule.each && f.rule.key == first.rule.key && paths::parent(&f.path) == folder);
        if together {
            return self.clean_together(finds, progress, cancel);
        }
        let mut outcomes = Vec::new();
        for find in finds {
            let between = self.between.is_some_and(|flag| flag.load(Ordering::SeqCst));
            if between || cancel.load(Ordering::SeqCst) {
                return Err(stopped("", outcomes));
            }
            progress(&find.path);
            match self.clean_one(find, permanent, cancel) {
                Ok(outcome) => outcomes.push(outcome),
                Err(Halt { message, finished }) => {
                    outcomes.extend(finished);
                    return Err(stopped(message, outcomes));
                }
            }
        }
        Ok(outcomes)
    }

    fn clean_together(
        &self,
        finds: &[Find],
        progress: &dyn Fn(&str),
        cancel: &AtomicBool,
    ) -> Result<Vec<Outcome>, Stopped> {
        // Things that go together can all go back, so here both flags may stop at any time.
        let cancel = self.between.unwrap_or(cancel);
        // What was turned down without being touched.
        let untouched = RefCell::new(HashSet::new());
        let again = |find: &Find| {
            let why = self.again(find, cancel);
            if why.is_empty() {
                untouched.borrow_mut().remove(&find.path);
            } else {
                untouched.borrow_mut().insert(find.path.clone());
            }
            why
        };
        let all: Vec<&Find> = finds.iter().collect();
        let note = "together, by way of a folder called dustpan and a number";
        let (answers, stop) = match self.log.add("recycling", &all, note) {
            Err(error) => (
                finds.iter().map(|_| strerror(&error)).collect(),
                cancel.load(Ordering::SeqCst),
            ),
            Ok(()) => {
                let together = Together::new(&*self.examiner.disk, self.hands, &again, progress, cancel);
                together.clean(finds)
            }
        };
        let done: Vec<&Find> = finds
            .iter()
            .zip(&answers)
            .filter(|(_, why)| why.is_empty())
            .map(|(f, _)| f)
            .collect();
        self.note("recycled", &done, "");
        for (find, why) in finds.iter().zip(&answers) {
            if !why.is_empty() {
                self.note("stayed", &[find], why);
            }
        }
        let outcomes: Vec<Outcome> = answers
            .iter()
            .zip(finds)
            .map(|(why, find)| {
                if why.is_empty() {
                    went("recycled")
                } else {
                    self.stayed(find, why.clone(), !untouched.borrow().contains(&find.path))
                }
            })
            .collect();
        if stop {
            let stuck: Vec<&String> = answers.iter().filter(|why| why.contains("it is now")).collect();
            let message = stuck.first().map_or_else(String::new, |first| {
                format!("{} things could not go back: {first}", stuck.len())
            });
            return Err(stopped(message, outcomes));
        }
        Ok(outcomes)
    }

    fn clean_one(&self, find: &Find, permanent: bool, cancel: &AtomicBool) -> Result<Outcome, Halt> {
        let now = self.again(find, cancel);
        if cancel.load(Ordering::SeqCst) {
            return Err(Halt::default());
        }
        if !now.is_empty() {
            return Ok(self.stayed(find, now, false));
        }
        // What is not made again by itself only ever goes to the bin.
        let permanent = permanent && find.rule.level == Level::Safe;
        let (doing, done) = if permanent {
            ("deleting", "deleted")
        } else {
            ("recycling", "recycled")
        };
        let failed = |why: String| {
            self.note("failed", &[find], &why);
            Ok(self.stayed(find, why, true))
        };
        let aside = match aside_name(&find.path) {
            Ok(aside) => aside,
            Err(error) => return failed(strerror(&error)),
        };
        let note = if permanent {
            format!("by way of {aside}")
        } else {
            String::new()
        };
        if let Err(error) = self.log.add(doing, &[find], &note) {
            return failed(strerror(&error));
        }
        if permanent {
            match remove(
                self.hands,
                &*self.examiner.disk,
                &find.path,
                &aside,
                find.identity,
                cancel,
            ) {
                Ok(()) => {}
                Err(RemoveError::Stopped {
                    message,
                    done: finished,
                }) => {
                    self.note(if finished { done } else { "stopped" }, &[find], &message);
                    let finished = finished.then(|| went(done));
                    return Err(Halt { message, finished });
                }
                Err(RemoveError::NotRemoved(why) | RemoveError::Partly(why)) => return failed(why),
            }
        } else {
            match self.hands.recycle(&find.path, cancel) {
                Ok(_) => {}
                Err(RecycleError::Stopped) => {
                    let gone = !self.there(find);
                    self.note(if gone { done } else { "stopped" }, &[find], "");
                    return Err(Halt {
                        message: String::new(),
                        finished: gone.then(|| went(done)),
                    });
                }
                Err(RecycleError::Not(NotRecycled(why))) => return failed(why),
            }
        }
        self.note(done, &[find], "");
        Ok(went(done))
    }

    /// False only when the disk says that nothing is there.
    fn there(&self, find: &Find) -> bool {
        !matches!(self.examiner.disk.look(&find.path), Ok(None))
    }

    /// It did not go. The disk has the last word on whether it is still in its place; once
    /// it was `touched`, something else may be there by now.
    fn stayed(&self, find: &Find, text: String, touched: bool) -> Outcome {
        let same = match self.examiner.disk.identity(&find.path) {
            Ok(identity) => !touched || identity == find.identity,
            Err(_) => self.there(find),
        };
        Outcome {
            done: false,
            text,
            moved: !same,
        }
    }

    /// Log something that already happened; a full disk must not hide it.
    fn note(&self, how: &str, finds: &[&Find], note: &str) {
        if !finds.is_empty() {
            let _ = self.log.add(how, finds, note);
        }
    }

    /// The reason this find is no longer what was shown, or ''.
    fn again(&self, find: &Find, cancel: &AtomicBool) -> String {
        let watch = Watch::new(cancel);
        let look = Look::new(&*self.examiner.disk, &find.path);
        match self.examiner.watched(find.rule, &find.path, &look, &watch) {
            None => "stopped".into(),
            Some(Answer::Left(left)) => left.why,
            Some(Answer::Find(now)) => {
                if now.identity != find.identity || now.measure != find.measure {
                    "it changed after you saw it".into()
                } else {
                    String::new()
                }
            }
        }
    }
}
