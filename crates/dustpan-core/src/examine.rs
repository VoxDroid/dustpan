//! Decide about one path: may it go, and if not, why not.

use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use serde::Serialize;

use crate::disk::{Disk, Identity};
use crate::measure::{KEEP, Measure, watched};
use crate::rules::{Look, Rule};
use crate::watch::Watch;
use crate::{ages, gitindex, guard::Guard, paths, strerror};

/// One thing that speaks for a find, and the file it was seen in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub text: String,
    pub file: Option<String>,
}

/// Something that may go. It serializes, but cannot be read back: what gets cleaned
/// is what was examined here, never what somebody sends in.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Find {
    pub rule: &'static Rule,
    pub path: String,
    pub measure: Measure,
    #[serde(skip)]
    pub identity: Identity,
    pub evidence: Vec<Evidence>,
}

/// Something that looked like it, and the reason it stays.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Left {
    pub rule: &'static Rule,
    pub path: String,
    pub why: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Answer {
    Find(Find),
    Left(Left),
}

impl Answer {
    pub fn path(&self) -> &str {
        match self {
            Answer::Find(find) => &find.path,
            Answer::Left(left) => &left.path,
        }
    }

    pub fn find(&self) -> Option<&Find> {
        match self {
            Answer::Find(find) => Some(find),
            Answer::Left(_) => None,
        }
    }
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

/// The present moment as `Examiner::now` wants it.
pub fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

enum Stays {
    Because(String),
    Broken(io::Error),
    Cancelled,
}

impl From<io::Error> for Stays {
    fn from(error: io::Error) -> Self {
        Stays::Broken(error)
    }
}

fn stays<T>(why: impl Into<String>) -> Result<T, Stays> {
    Err(Stays::Because(why.into()))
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
    pub fn examine(&self, rule: &'static Rule, path: &str) -> Answer {
        let never = AtomicBool::new(false);
        let look = Look::new(&*self.disk, path);
        self.watched(rule, path, &look, &Watch::new(&never))
            .unwrap_or_else(|| left(rule, path, "stopped"))
    }

    /// As `examine`, but None as soon as the flag is set.
    pub fn examine_until(&self, rule: &'static Rule, path: &str, cancel: &AtomicBool) -> Option<Answer> {
        let look = Look::new(&*self.disk, path);
        self.watched(rule, path, &look, &Watch::new(cancel))
    }

    /// None when cancelled.
    pub(crate) fn watched(
        &self,
        rule: &'static Rule,
        path: &str,
        look: &Look,
        watch: &Watch,
    ) -> Option<Answer> {
        match self.judge(rule, path, look, watch) {
            Ok(find) => Some(Answer::Find(find)),
            Err(Stays::Because(why)) => Some(left(rule, path, &why)),
            Err(Stays::Broken(error)) => {
                Some(left(rule, path, &format!("cannot be read: {}", strerror(&error))))
            }
            Err(Stays::Cancelled) => None,
        }
    }

    fn judge(&self, rule: &'static Rule, path: &str, look: &Look, watch: &Watch) -> Result<Find, Stays> {
        let home = rule.home.map(|home| home(&self.guard.places));
        if home.as_deref() == Some("") {
            return stays("not where the rule says");
        }
        if let Some(why) = self.guard.refuse(path, home.as_deref(), rule.each) {
            return stays(why);
        }
        if let Some(why) = self.guard.linked(&*self.disk, path)? {
            return stays(why);
        }
        if !rule.fits(paths::name(path)) {
            return stays("another name");
        }
        let mut evidence = rule.check(look)?.or_else(stays)?;
        let days = rule.days.max(self.days);
        let long = days.saturating_mul(ages::DAY) as f64;
        let newest = if days > 0 { self.now - long } else { f64::INFINITY };
        let Some(top) = self.disk.look(path)? else {
            return stays("gone");
        };
        let total = watched(&*self.disk, &top, newest, watch).ok_or(Stays::Cancelled)?;
        if total.locked > 0 {
            return stays("some of it cannot be read");
        }
        if total.special > 0 {
            return stays("holds cloud or special files");
        }
        if total.repos > 0 {
            return stays("holds a git repository");
        }
        if total.keeps > 0 || self.kept(path)? {
            return stays("a .dustpan-keep file says so");
        }
        let age = self.now - total.changed;
        if total.cut || age < long {
            let when = if age < ages::HOUR as f64 {
                "just now".into()
            } else {
                ages::show(age) + " ago"
            };
            return stays(format!("changed {when}"));
        }
        match gitindex::tracked(&*self.disk, path) {
            Ok(false) => {}
            Ok(true) => return stays("git has files of it"),
            Err(gitindex::Error::Unreadable(why)) => {
                return stays(format!("cannot tell what git has: {why}"));
            }
            Err(gitindex::Error::Io(error)) => return Err(Stays::Broken(error)),
        }
        let mut passed = vec!["git has no files of it", "no repository inside", "no cloud files"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        if days > 0 {
            passed.push(format!("unchanged for {days} days"));
        }
        evidence.extend(passed.into_iter().map(|text| Evidence { text, file: None }));
        let identity = self.disk.identity(path)?;
        if watch.cancelled() {
            return Err(Stays::Cancelled);
        }
        Ok(Find {
            rule,
            path: path.to_string(),
            measure: total,
            identity,
            evidence,
        })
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

fn left(rule: &'static Rule, path: &str, why: &str) -> Answer {
    Answer::Left(Left {
        rule,
        path: path.to_string(),
        why: why.to_string(),
    })
}
