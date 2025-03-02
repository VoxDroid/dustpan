//! Cleans what was chosen, after looking at it all over again.

use std::sync::atomic::AtomicBool;

use crate::examine::{Answer, Examiner, Find};
use crate::log::History;
use crate::recycle::{Hands, NotRecycled, RecycleError, System};
use crate::rules::Look;
use crate::strerror;
use crate::watch::Watch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub done: bool,
    pub text: String,
}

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
    /// told in the outcome.
    pub fn clean(&self, finds: &[Find], cancel: &AtomicBool) -> Vec<Outcome> {
        if self.hands.elevated() {
            let text = "run this without administrator rights";
            return finds
                .iter()
                .map(|_| Outcome {
                    done: false,
                    text: text.into(),
                })
                .collect();
        }
        finds.iter().map(|find| self.clean_one(find, cancel)).collect()
    }

    fn clean_one(&self, find: &Find, cancel: &AtomicBool) -> Outcome {
        let now = self.again(find, cancel);
        if !now.is_empty() {
            return Outcome {
                done: false,
                text: now,
            };
        }
        let failed = |why: String| {
            self.note("failed", &[find], &why);
            Outcome {
                done: false,
                text: why,
            }
        };
        if let Err(error) = self.log.add("recycling", &[find], "") {
            return failed(strerror(&error));
        }
        match self.hands.recycle(&find.path, cancel) {
            Ok(_) => {}
            Err(RecycleError::Stopped) => return failed("stopped".into()),
            Err(RecycleError::Not(NotRecycled(why))) => return failed(why),
        }
        self.note("recycled", &[find], "");
        Outcome {
            done: true,
            text: "recycled".into(),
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
