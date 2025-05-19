//! Cleans what was chosen, after looking at it all over again.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::examine::{Answer, Examiner, Find};
use crate::log::History;
use crate::recycle::{Hands, NotRecycled, RecycleError, System};
use crate::remove::{remove, RemoveError};
use crate::rules::{Level, Look};
use crate::strerror;
use crate::watch::Watch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub done: bool,
    pub text: String,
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
}

impl std::fmt::Debug for Cleaner<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cleaner")
            .field("examiner", self.examiner)
            .finish_non_exhaustive()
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
        Cleaner { examiner, log, hands }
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
                })
                .collect());
        }
        let mut outcomes = Vec::new();
        for find in finds {
            if cancel.load(Ordering::SeqCst) {
                return Err(stopped("", outcomes));
            }
            progress(&find.path);
            match self.clean_one(find, permanent, cancel) {
                Ok(outcome) => outcomes.push(outcome),
                Err(message) => return Err(stopped(message, outcomes)),
            }
        }
        Ok(outcomes)
    }

    /// An error is the message of a stop.
    fn clean_one(&self, find: &Find, permanent: bool, cancel: &AtomicBool) -> Result<Outcome, String> {
        let now = self.again(find, cancel);
        if cancel.load(Ordering::SeqCst) {
            return Err(String::new());
        }
        if !now.is_empty() {
            return Ok(Outcome {
                done: false,
                text: now,
            });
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
            Ok(Outcome {
                done: false,
                text: why,
            })
        };
        if let Err(error) = self.log.add(doing, &[find], "") {
            return failed(strerror(&error));
        }
        if permanent {
            match remove(
                self.hands,
                &*self.examiner.disk,
                &find.path,
                find.identity,
                cancel,
            ) {
                Ok(()) => {}
                Err(RemoveError::Stopped {
                    message,
                    done: finished,
                }) => {
                    self.note(if finished { done } else { "stopped" }, &[find], &message);
                    return Err(message);
                }
                Err(RemoveError::NotRemoved(why) | RemoveError::Partly(why)) => return failed(why),
            }
        } else {
            match self.hands.recycle(&find.path, cancel) {
                Ok(_) => {}
                Err(RecycleError::Stopped) => {
                    let gone = matches!(self.examiner.disk.look(&find.path), Ok(None));
                    self.note(if gone { done } else { "stopped" }, &[find], "");
                    return Err(String::new());
                }
                Err(RecycleError::Not(NotRecycled(why))) => return failed(why),
            }
        }
        self.note(done, &[find], "");
        Ok(Outcome {
            done: true,
            text: done.into(),
        })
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
