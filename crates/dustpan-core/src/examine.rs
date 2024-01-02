//! Decide about one path: may it go, and if not, why not.

use std::io;
use std::sync::Arc;

use crate::disk::Disk;
use crate::measure::{measure, Measure, KEEP};
use crate::rules::rust_build;
use crate::{ages, guard::Guard, paths, strerror};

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
    pub measure: Measure,
    pub evidence: Vec<Evidence>,
}

/// Something that looked like it, and the reason it stays.
#[derive(Debug, Clone)]
pub struct Left {
    pub path: String,
    pub why: String,
}

#[derive(Debug, Clone)]
pub enum Answer {
    Find(Find),
    Left(Left),
}

/// Make a new one for every scan: `now` is the moment ages are counted from.
#[derive(Clone)]
pub struct Examiner {
    pub disk: Arc<dyn Disk>,
    pub guard: Guard,
    /// Seconds since 1970.
    pub now: f64,
    /// Only what is unchanged for this many days.
    pub days: u64,
}

impl std::fmt::Debug for Examiner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Examiner")
            .field("now", &self.now)
            .field("days", &self.days)
            .finish_non_exhaustive()
    }
}

impl Examiner {
    pub fn new(disk: Arc<dyn Disk>, guard: Guard, now: f64) -> Self {
        Examiner {
            disk,
            guard,
            now,
            days: 0,
        }
    }

    /// A Find or a Left. Anything that cannot be read is left.
    pub fn examine(&self, path: &str) -> Answer {
        let why = match self.judge(path) {
            Ok(Ok(find)) => return Answer::Find(find),
            Ok(Err(why)) => why,
            Err(error) => format!("cannot be read: {}", strerror(&error)),
        };
        Answer::Left(Left {
            path: path.to_string(),
            why,
        })
    }

    fn judge(&self, path: &str) -> io::Result<Result<Find, String>> {
        if let Some(why) = self.guard.refuse(path, None, false) {
            return Ok(Err(why));
        }
        if let Some(why) = self.guard.linked(&*self.disk, path)? {
            return Ok(Err(why.into()));
        }
        let mut evidence = match rust_build(&*self.disk, path)? {
            Ok(evidence) => evidence,
            Err(why) => return Ok(Err(why)),
        };
        let days = self.days;
        let long = days.saturating_mul(ages::DAY) as f64;
        let newest = if days > 0 { self.now - long } else { f64::INFINITY };
        let Some(top) = self.disk.look(path)? else {
            return Ok(Err("gone".into()));
        };
        let total = measure(&*self.disk, &top, newest);
        if total.locked > 0 {
            return Ok(Err("some of it cannot be read".into()));
        }
        if total.special > 0 {
            return Ok(Err("holds cloud or special files".into()));
        }
        if total.repos > 0 {
            return Ok(Err("holds a git repository".into()));
        }
        if total.keeps > 0 || self.kept(path)? {
            return Ok(Err("a .dustpan-keep file says so".into()));
        }
        let age = self.now - total.changed;
        if total.cut || days > 0 && age < long {
            let when = if age < ages::HOUR as f64 {
                "just now".into()
            } else {
                ages::show(age) + " ago"
            };
            return Ok(Err(format!("changed {when}")));
        }
        let mut passed = vec!["no repository inside", "no cloud files"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        if days > 0 {
            passed.push(format!("unchanged for {days} days"));
        }
        evidence.extend(passed.into_iter().map(|text| Evidence { text, file: None }));
        Ok(Ok(Find {
            path: path.to_string(),
            measure: total,
            evidence,
        }))
    }

    /// A file called .dustpan-keep protects its folder and all below.
    fn kept(&self, path: &str) -> io::Result<bool> {
        for folder in paths::above(path) {
            for name in KEEP {
                if self.disk.look(&paths::join(&folder, name))?.is_some() {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
