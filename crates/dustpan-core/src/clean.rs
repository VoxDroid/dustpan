//! Cleans what was chosen, after looking at it all over again.

use crate::examine::{Answer, Examiner, Find};
use crate::recycle::{Hands, NotRecycled, System};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub done: bool,
    pub text: String,
}

pub struct Cleaner<'a> {
    examiner: &'a Examiner,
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
    pub fn new(examiner: &'a Examiner, hands: &'a dyn Hands) -> Self {
        Cleaner { examiner, hands }
    }

    /// For the real computer.
    pub fn real(examiner: &'a Examiner) -> Self {
        Self::new(examiner, &System)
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
        let failed = |why: String| Outcome {
            done: false,
            text: why,
        };
        if let Err(NotRecycled(why)) = self.hands.recycle(&find.path) {
            return failed(why);
        }
        Outcome {
            done: true,
            text: "recycled".into(),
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
