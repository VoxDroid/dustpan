//! Cleans what was chosen, after looking at it all over again.

use crate::examine::{Answer, Examiner, Find};
use crate::log::History;
use crate::recycle::{Hands, NotRecycled, System};
use crate::strerror;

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
    pub fn clean(&self, finds: &[Find]) -> Vec<Outcome> {
        finds.iter().map(|find| self.clean_one(find)).collect()
    }

    fn clean_one(&self, find: &Find) -> Outcome {
        let now = self.again(find);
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
        if let Err(NotRecycled(why)) = self.hands.recycle(&find.path) {
            return failed(why);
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
    fn again(&self, find: &Find) -> String {
        match self.examiner.examine(find.rule, &find.path) {
            Answer::Left(left) => left.why,
            Answer::Find(now) => {
                if now.identity != find.identity || now.measure != find.measure {
                    "it changed after you saw it".into()
                } else {
                    String::new()
                }
            }
        }
    }
}
