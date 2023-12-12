//! Decide about one path: may it go, and if not, why not.

use std::sync::Arc;

use crate::disk::Disk;
use crate::rules::rust_build;
use crate::{guard::Guard, strerror};

/// One thing that speaks for a find, and the file it was seen in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub text: String,
    pub file: Option<String>,
}

/// Something that may go.
#[derive(Debug, Clone)]
pub struct Find {
    pub path: String,
    pub evidence: Vec<Evidence>,
}

#[derive(Clone)]
pub struct Examiner {
    pub disk: Arc<dyn Disk>,
    pub guard: Guard,
}

impl std::fmt::Debug for Examiner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Examiner").finish_non_exhaustive()
    }
}

impl Examiner {
    pub fn new(disk: Arc<dyn Disk>, guard: Guard) -> Self {
        Examiner { disk, guard }
    }

    /// A find, or why the folder stays. What cannot be read stays.
    pub fn examine(&self, path: &str) -> Result<Find, String> {
        if let Some(why) = self.guard.refuse(path, None, false) {
            return Err(why);
        }
        match rust_build(&*self.disk, path) {
            Ok(Ok(evidence)) => Ok(Find {
                path: path.to_string(),
                evidence,
            }),
            Ok(Err(why)) => Err(why),
            Err(error) => Err(format!("cannot be read: {}", strerror(&error))),
        }
    }
}
