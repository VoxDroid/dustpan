//! Recycles many things from one folder as a single entry in the Recycle Bin.
//!
//! The bin takes a good part of a second for every entry, which is too long for
//! thousands of temp files. So they first move into a new folder next to them,
//! and only that folder goes to the bin. When anything goes wrong, everything
//! moves back.

use std::sync::atomic::AtomicBool;

use crate::examine::Find;
use crate::recycle::{Hands, NotRecycled, RecycleError};
use crate::{paths, strerror};

pub struct Together<'a> {
    hands: &'a dyn Hands,
    again: &'a dyn Fn(&Find) -> String,
    cancel: &'a AtomicBool,
}

impl std::fmt::Debug for Together<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Together").finish_non_exhaustive()
    }
}

impl<'a> Together<'a> {
    /// `again` says why a find must stay after all, or ''.
    pub fn new(hands: &'a dyn Hands, again: &'a dyn Fn(&Find) -> String, cancel: &'a AtomicBool) -> Self {
        Together { hands, again, cancel }
    }

    /// For each find, why it stayed, or '' when it went.
    /// All finds must be in the same folder. They go together or not at all.
    pub fn clean(self, finds: &[Find]) -> Vec<String> {
        let mut answers: Vec<String> = finds.iter().map(|find| (self.again)(find)).collect();
        let ready: Vec<usize> = (0..finds.len()).filter(|&i| answers[i].is_empty()).collect();
        let all: Vec<&Find> = ready.iter().map(|&i| &finds[i]).collect();
        if let Err(why) = self.all_of(&all) {
            for i in ready {
                answers[i] = why.clone();
            }
        }
        answers
    }

    fn all_of(&self, finds: &[&Find]) -> Result<(), String> {
        let Some(first) = finds.first() else { return Ok(()) };
        let path = paths::join(&paths::parent(&first.path), "dustpan-temp");
        self.hands
            .create_folder(&path)
            .map_err(|error| format!("no folder could be made for it: {}", strerror(&error)))?;
        let mut moved = Vec::new();
        let mut why = String::new();
        for find in finds {
            let inside = paths::join(&path, paths::name(&find.path));
            if let Err(error) = self.hands.rename(&find.path, &inside) {
                why = format!("in use or not allowed: {}", strerror(&error));
                break;
            }
            moved.push((inside, &find.path));
        }
        if why.is_empty() {
            match self.hands.recycle(&path, self.cancel) {
                Ok(_) => return Ok(()),
                Err(RecycleError::Stopped) => why = "it did not come to its turn".into(),
                Err(RecycleError::Not(NotRecycled(refused))) => why = refused,
            }
        }
        for (inside, from) in moved {
            let _ = self.hands.rename(&inside, from);
        }
        // Refused while something is still in it.
        let _ = self.hands.remove_empty_folder(&path);
        Err(why)
    }
}
