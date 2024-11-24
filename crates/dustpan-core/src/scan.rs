//! Walk through folders and collect what the rules recognise.

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rayon::prelude::*;

use crate::disk::{Entry, Link};
use crate::examine::{Answer, Examiner};
use crate::paths;
use crate::rules::{rules, Look, Rule};
use crate::watch::{pool, Cancelled, Progress, Watch};

/// Never looked into: what is in there belongs to whatever made it.
const SEALED: [&str; 2] = [".git", "node_modules"];
const TICK: Duration = Duration::from_millis(100);

/// Where a folder stands in the order of a walk that goes one by one.
type Place = Vec<u32>;

struct Walk<'a> {
    examiner: &'a Examiner,
    watch: &'a Watch<'a>,
    rules: Vec<&'static Rule>,
    out: Mutex<Vec<(Place, Vec<Answer>)>>,
}

fn name_of(path: &str) -> &str {
    path.trim_end_matches('\\').rsplit('\\').next().unwrap_or("")
}

/// Run `work` on our threads while this thread tells how far it is.
fn report<R: Send>(watch: &Watch, progress: &dyn Fn(Progress), work: impl FnOnce() -> R + Send) -> R {
    let (send, receive) = mpsc::channel::<()>();
    let mut result = None;
    pool().in_place_scope(|scope| {
        let result = &mut result;
        scope.spawn(move |_| {
            *result = Some(work());
            drop(send);
        });
        while matches!(receive.recv_timeout(TICK), Err(RecvTimeoutError::Timeout)) {
            progress(Progress::Counts(watch.counts()));
        }
    });
    progress(Progress::Counts(watch.counts()));
    result.expect("the work ran")
}

/// Everything below `root` that a rule applies to, as Finds and Lefts.
pub fn scan(
    examiner: &Examiner,
    root: &str,
    progress: &dyn Fn(Progress),
    cancel: &AtomicBool,
) -> Result<Vec<Answer>, Cancelled> {
    let watch = Watch::new(cancel);
    let walk = Walk {
        examiner,
        watch: &watch,
        rules: rules().iter().filter(|rule| rule.home.is_none()).collect(),
        out: Mutex::default(),
    };
    report(&watch, progress, || {
        rayon::scope(|scope| visit(scope, &walk, root.to_string(), None, Vec::new()));
    });
    if watch.cancelled() {
        return Err(Cancelled);
    }
    let mut out = walk.out.into_inner().unwrap_or_else(PoisonError::into_inner);
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out.into_iter().flat_map(|(_, answers)| answers).collect())
}

fn visit<'s>(
    scope: &rayon::Scope<'s>,
    walk: &'s Walk<'s>,
    path: String,
    beside: Option<Arc<Vec<Entry>>>,
    place: Place,
) {
    let Walk { examiner, watch, .. } = walk;
    if watch.cancelled() || examiner.guard.closed(&path).is_some() {
        return;
    }
    let Ok(inside) = examiner.disk.list(&path) else {
        return;
    };
    let files = inside.iter().filter(|e| !e.folder);
    watch.folder(&path, files.clone().count() as u64, files.map(|e| e.size).sum());
    let look = Look::already(&*examiner.disk, &path, inside, beside);
    let mut answers = Vec::new();
    let mut found = false;
    for &rule in &walk.rules {
        if !rule.fits(name_of(&path)) {
            continue;
        }
        if rule.names.is_empty() && !rule.seen(&look) {
            continue; // a rule for any name is silent until the evidence is there
        }
        let Some(answer) = examiner.watched(rule, &path, &look, watch) else {
            return;
        };
        if let Answer::Find(_) = &answer {
            answers = vec![answer];
            found = true;
            break;
        }
        answers.push(answer);
    }
    if !answers.is_empty() {
        walk.out
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((place.clone(), answers));
    }
    if found {
        return;
    }
    let inside = look.into_inside();
    if SEALED.contains(&name_of(&path).to_lowercase().as_str())
        || inside.iter().any(|e| e.name.to_lowercase() == "pyvenv.cfg")
    {
        return;
    }
    let inside = Arc::new(inside);
    let mut below: Vec<&Entry> = inside
        .iter()
        .filter(|e| e.folder && e.link == Link::Plain)
        .collect();
    below.sort_by_cached_key(|e| e.name.to_lowercase());
    for (n, entry) in below.into_iter().enumerate() {
        let (path, beside) = (entry.path.clone(), inside.clone());
        let mut place = place.clone();
        place.push(n as u32);
        scope.spawn(move |scope| visit(scope, walk, path, Some(beside), place));
    }
}

/// The rules that are about one known place, such as the temp folder.
pub fn scan_homes(
    examiner: &Examiner,
    progress: &dyn Fn(Progress),
    cancel: &AtomicBool,
) -> Result<Vec<Answer>, Cancelled> {
    let watch = Watch::new(cancel);
    let out = report(&watch, progress, || {
        let mut out = Vec::new();
        for rule in rules() {
            let Some(home) = rule
                .home
                .map(|home| home(&examiner.guard.places))
                .filter(|h| !h.is_empty())
            else {
                continue;
            };
            let Ok(Some(there)) = examiner.disk.look(&home) else {
                continue;
            };
            let spots = if rule.each {
                let Ok(mut inside) = examiner.disk.list(&home) else {
                    continue;
                };
                inside.sort_by_cached_key(|e| e.path.to_lowercase());
                inside
            } else {
                vec![there]
            };
            // A temp folder can hold tens of thousands of things, nearly all of them too new.
            let newest = examiner.now - rule.days.max(examiner.days).saturating_mul(crate::ages::DAY) as f64;
            let answers: Vec<Answer> = spots
                .par_iter()
                .filter_map(|entry| {
                    if watch.cancelled()
                        || rule.each
                            && (entry.changed > newest
                                || !rule.seen(&Look::new(&*examiner.disk, &entry.path)))
                    {
                        return None;
                    }
                    watch.folder(&entry.path, 0, 0);
                    let look = Look::new(&*examiner.disk, &entry.path);
                    examiner.watched(rule, &entry.path, &look, &watch)
                })
                .collect();
            out.extend(answers);
        }
        out
    });
    if watch.cancelled() {
        Err(Cancelled)
    } else {
        Ok(out)
    }
}

/// Every root, then the known places when `homes` is set, with each path once.
pub fn scan_all(
    examiner: &Examiner,
    roots: &[String],
    homes: bool,
    progress: &dyn Fn(Progress),
    cancel: &AtomicBool,
) -> Result<Vec<Answer>, Cancelled> {
    let mut out: Vec<Answer> = Vec::new();
    let mut at = std::collections::HashMap::new();
    let mut add = |answers: Vec<Answer>| {
        for answer in answers {
            match at.entry(paths::key(answer.path())) {
                std::collections::hash_map::Entry::Occupied(n) => out[*n.get()] = answer,
                std::collections::hash_map::Entry::Vacant(n) => {
                    n.insert(out.len());
                    out.push(answer);
                }
            }
        }
    };
    for root in roots {
        add(scan(examiner, root, progress, cancel)?);
    }
    if homes {
        add(scan_homes(examiner, progress, cancel)?);
    }
    Ok(out)
}
