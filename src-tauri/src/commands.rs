//! What the window can ask for.

use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use dustpan_core::biggest::{self, NodeView, Tree, TreeError};
use dustpan_core::report::{self, Row};
use dustpan_core::rules::rules;
use dustpan_core::{
    Answer, Cleaner, Examiner, Level, Outcome, Progress, advice, measure, paths, scan as scan_folder,
    scan_homes,
};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, Runtime, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::session::{Pending, Session, token};
use crate::view::{
    Cache, Checked, CleanEvent, Find, Folder, Left, Overview, Part, Piece, Rest, Review, ScanEvent, Vein,
    Walked, Way, pieces,
};

type Answered<T> = Result<T, String>;

/// Things that look like a find and stay are worth a line each, but not hundreds.
const MOST_LEFT: usize = 40;

/// Runs something long away from the threads of the window, one job at a time.
async fn away<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    job: u32,
    work: impl FnOnce(&Session) -> Answered<T> + Send + 'static,
) -> Answered<T> {
    run(app, job, false, work).await
}

async fn run<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    job: u32,
    cleaning: bool,
    work: impl FnOnce(&Session) -> Answered<T> + Send + 'static,
) -> Answered<T> {
    app.state::<Session>().begin(job, cleaning)?;
    tauri::async_runtime::spawn_blocking(move || {
        let session = app.state::<Session>();
        let busy = session.busy();
        let answer = catch_unwind(AssertUnwindSafe(|| work(&session)));
        drop(busy);
        if session.closing() {
            // The window was closed meanwhile, and only waited for this. A bad end is shown.
            if cleaning && (session.trouble.load(Ordering::SeqCst) || !matches!(answer, Ok(Ok(_)))) {
                session.stay();
                let _ = app.emit("closing", false);
            } else {
                app.exit(0);
            }
        }
        answer.unwrap_or_else(|panic| resume_unwind(panic))
    })
    .await
    .map_err(|_| "Something went wrong inside dustpan. Look again before you go on.".to_string())?
}

#[tauri::command]
pub fn overview<R: Runtime>(window: WebviewWindow<R>, session: State<Session>) -> Overview {
    // The page is there now, so the window can be seen.
    let _ = window.show();
    let _ = window.set_focus();
    Overview {
        version: env!("CARGO_PKG_VERSION"),
        demo: session.computer.demo,
        admin: !session.computer.demo && dustpan_core::is_admin(),
        home: session
            .computer
            .places()
            .map(|p| p.profile.clone())
            .unwrap_or_default(),
        drives: session.computer.drives(),
    }
}

#[tauri::command]
pub async fn scan<R: Runtime>(
    app: AppHandle<R>,
    job: u32,
    roots: Vec<String>,
    events: Channel<ScanEvent>,
) -> Answered<()> {
    away(app, job, move |session| {
        look_through(session, roots, &|event| drop(events.send(event)))
    })
    .await
}

pub fn look_through(session: &Session, roots: Vec<String>, tell: &dyn Fn(ScanEvent)) -> Answered<()> {
    let started = Instant::now();
    let examiner = session.computer.examiner()?;
    let home = roots.is_empty();
    let roots = if home {
        vec![session.computer.places()?.profile.clone()]
    } else {
        real_folders(&examiner, roots)?
    };
    let base = if let [only] = roots.as_slice() {
        only.clone()
    } else {
        String::new()
    };
    {
        let mut state = session.state();
        state.rows.clear();
        state.pending = None;
    }

    // Numbers of finds that are only shown while scanning; the list at the end has its own.
    let passing = std::cell::Cell::new(1 << 30);
    // Every walk counts from zero, but people see one scan: (all before this walk, this walk).
    let counted = std::cell::Cell::new(([0; 3], [0; 3]));
    let progress = |progress: Progress| {
        let event = match progress {
            Progress::Counts(c) => {
                let now = [c.folders, c.files, c.bytes];
                let before = counted.get().0;
                counted.set((before, now));
                let [folders, files, bytes] = std::array::from_fn(|i| before[i] + now[i]);
                ScanEvent::Progress {
                    folders,
                    files,
                    bytes,
                    r#where: c.current,
                }
            }
            // Small things that end up in one line would only flicker by.
            Progress::Found { find } if find.rule.together && find.measure.size < 10 << 20 => return,
            Progress::Found { find } => {
                passing.set(passing.get() + 1);
                let row = Row {
                    finds: vec![find.clone()],
                };
                ScanEvent::Find {
                    find: Find::new(passing.get(), &row, &base),
                }
            }
        };
        tell(event);
    };
    let mut answers = Vec::new();
    for root in &roots {
        answers.extend(scan_folder(&examiner, root, &progress, &session.cancel).unwrap_or_default());
        let (before, now) = counted.get();
        counted.set((std::array::from_fn(|i| before[i] + now[i]), [0; 3]));
    }
    if home {
        answers.extend(scan_homes(&examiner, &progress, &session.cancel).unwrap_or_default());
    }
    let caches = if home && !session.stopped() {
        caches(&examiner)
    } else {
        Vec::new()
    };

    let left = left(&answers, &base);
    // Folders that somebody named may lie in each other; what is in both counts once.
    let mut seen = HashSet::new();
    let finds = answers
        .into_iter()
        .filter_map(|a| if let Answer::Find(f) = a { Some(f) } else { None });
    let finds = finds.filter(|find| seen.insert(paths::key(&find.path))).collect();
    let rows = report::rows(finds, false);
    let numbered: HashMap<u32, Row> = (1..).zip(rows).collect();
    let mut finds: Vec<Find> = numbered
        .iter()
        .map(|(&id, row)| Find::new(id, row, &base))
        .collect();
    finds.sort_by_key(|f| f.id);
    {
        let mut state = session.state();
        state.rows = numbered;
        state.base = base;
    }
    let seconds = started.elapsed().as_secs_f64();
    tell(ScanEvent::Done {
        finds,
        left,
        caches,
        seconds,
        stopped: session.stopped(),
    });
    Ok(())
}

/// The folders somebody asked for, by their real names, or why they cannot be looked in.
fn real_folders(examiner: &Examiner, asked: Vec<String>) -> Answered<Vec<String>> {
    asked
        .into_iter()
        .map(|path| {
            let path = paths::tidy(&examiner.disk.real(&path).unwrap_or(path));
            if let Some(why) = examiner.guard.closed(&path) {
                return Err(format!(
                    "Dustpan does not look in {}: {}.",
                    report::visible(&path),
                    because(why)
                ));
            }
            match examiner.disk.look(&path) {
                Ok(Some(entry)) if entry.folder => Ok(path),
                _ => Err(format!("There is no folder {}.", report::visible(&path))),
            }
        })
        .collect()
}

/// The guard's short reasons as the end of a sentence.
fn because(why: &str) -> String {
    match why {
        "application data" => "programs keep their data there".into(),
        "settings of a program" => "a program keeps its settings there".into(),
        "in a synced folder" => "it is in a synced folder".into(),
        _ => format!("it {why}"),
    }
}

fn caches(examiner: &Examiner) -> Vec<Cache> {
    let present = advice::present(&*examiner.disk, &examiner.guard.places).unwrap_or_default();
    let mut out: Vec<Cache> = present
        .into_iter()
        .map(|(cache, entry)| Cache {
            title: cache.title,
            size: measure(&*examiner.disk, &entry, f64::INFINITY).size,
            path: entry.path,
            command: cache.command,
            source: cache.source,
        })
        .filter(|cache| cache.size > 10 << 20)
        .collect();
    out.sort_by_key(|cache| std::cmp::Reverse(cache.size));
    out
}

/// What looked like a find and stays, the telling ones first.
fn left(answers: &[Answer], base: &str) -> Vec<Left> {
    let found: HashSet<String> = answers
        .iter()
        .filter_map(Answer::find)
        .map(|f| paths::key(&f.path))
        .collect();
    let mut kept: Vec<&dustpan_core::Left> = answers
        .iter()
        .filter_map(|a| {
            if let Answer::Left(left) = a {
                Some(left)
            } else {
                None
            }
        })
        .filter(|left| left.rule.home.is_none() && !found.contains(&paths::key(&left.path)))
        .collect();
    // Several rules can have something to say about one folder. "git has files of it" tells
    // more than "no pom.xml next to it", and otherwise the first rule is the likeliest.
    kept.sort_by_key(|left| left.why.starts_with("no "));
    let mut seen = HashSet::new();
    let mut out: Vec<Left> = kept
        .into_iter()
        .filter(|left| seen.insert(paths::key(&left.path)))
        .map(|left| Left::new(left, base))
        .collect();
    out.truncate(MOST_LEFT);
    out
}

#[tauri::command]
pub async fn review<R: Runtime>(
    app: AppHandle<R>,
    job: u32,
    ids: Vec<u32>,
    permanent: bool,
) -> Answered<Review> {
    away(app, job, move |session| look_again(session, &ids, permanent)).await
}

pub fn look_again(session: &Session, ids: &[u32], permanent: bool) -> Answered<Review> {
    let examiner = session.computer.examiner()?;
    let rows: Vec<(u32, Row)> = {
        let mut state = session.state();
        state.pending = None;
        ids.iter()
            .filter_map(|id| Some((*id, state.rows.get(id)?.clone())))
            .collect()
    };
    let mut items = Vec::new();
    let mut allowed = Vec::new();
    for (id, row) in rows {
        let goes = if permanent && row.rule().level == Level::Safe {
            Way::Delete
        } else {
            Way::Recycle
        };
        let mut why = String::new();
        let mut fine = Vec::new();
        for find in row.finds {
            let now = examiner.examine_until(find.rule, &find.path, &session.cancel);
            match changed(&find, now.ok_or("You stopped the review.")?) {
                None => fine.push(find),
                Some(reason) => why = reason,
            }
        }
        items.push(Checked {
            id,
            why,
            goes,
            count: fine.len(),
            size: fine.iter().map(|find| find.measure.size).sum(),
        });
        if !fine.is_empty() {
            allowed.push((id, fine));
        }
    }
    let token = token();
    session.state().pending = Some(Pending {
        token: token.clone(),
        items: allowed,
        permanent,
    });
    Ok(Review { token, items })
}

/// Why a find is no longer what was shown. The cleaner asks the same once more by itself.
fn changed(find: &dustpan_core::Find, now: Answer) -> Option<String> {
    match now {
        Answer::Left(left) => Some(left.why),
        Answer::Find(now) if now.identity != find.identity || now.measure != find.measure => {
            Some("it changed after you saw it".into())
        }
        Answer::Find(_) => None,
    }
}

#[tauri::command]
pub async fn clean<R: Runtime>(
    app: AppHandle<R>,
    job: u32,
    token: String,
    ids: Vec<u32>,
    permanent: bool,
    events: Channel<CleanEvent>,
) -> Answered<()> {
    run(app, job, true, move |session| {
        clean_up(session, &token, &ids, permanent, &|event| {
            drop(events.send(event));
        })
    })
    .await
}

/// Cleans what a review allowed. `ids` and `permanent` are what the page shows: when that is
/// not exactly what was reviewed, somebody would confirm one thing and get another.
pub fn clean_up(
    session: &Session,
    token: &str,
    ids: &[u32],
    permanent: bool,
    tell: &dyn Fn(CleanEvent),
) -> Answered<()> {
    let pending = session.state().pending.take();
    let shown: HashSet<u32> = ids.iter().copied().collect();
    let pending = pending
        .filter(|pending| {
            pending.token == token
                && pending.permanent == permanent
                && pending.items.iter().map(|(id, _)| *id).collect::<HashSet<_>>() == shown
        })
        .ok_or("This needs a new review first. Nothing was changed.")?;
    let examiner = session.computer.examiner()?;
    // A stop is only looked at between two things, so that nothing is left half-way.
    let cleaner = Cleaner::new(&examiner, &*session.computer.history, &*session.computer.hands)
        .stop_between(&session.halt);
    let never = AtomicBool::new(false);
    for (id, finds) in pending.items {
        if session.stopped() {
            break;
        }
        tell(CleanEvent::Working { id });
        let (outcomes, note) = match cleaner.clean(&finds, permanent, &|_| (), &never) {
            Ok(outcomes) => (outcomes, String::new()),
            Err(stopped) => (stopped.outcomes, stopped.message),
        };
        let gone: Vec<bool> = outcomes.iter().map(|o| o.done).collect();
        let moved = outcomes.iter().any(|o| o.moved);
        if moved {
            session.trouble.store(true, Ordering::SeqCst);
        }
        let size = finds
            .iter()
            .zip(&gone)
            .filter(|(_, gone)| **gone)
            .map(|(f, _)| f.measure.size)
            .sum();
        // What is not at its path any more leaves the list, wherever it is.
        let away: Vec<bool> = outcomes.iter().map(|o| o.done || o.moved).collect();
        let left = forget(session, id, &finds, &away);
        tell(CleanEvent::Result {
            id,
            moved,
            done: left.is_none() && gone.iter().all(|gone| *gone),
            text: describe(&outcomes, finds.len(), &note),
            gone: gone.iter().filter(|gone| **gone).count(),
            size,
            left,
        });
    }
    tell(CleanEvent::Done {
        stopped: session.stopped(),
        drives: session.computer.drives(),
    });
    Ok(())
}

/// What to say about one line that was cleaned.
fn describe(outcomes: &[Outcome], wanted: usize, note: &str) -> String {
    if !note.is_empty() {
        return note.to_string();
    }
    let left = wanted - outcomes.iter().filter(|o| o.done).count();
    // Something that is now in another place, or half gone, must not be missed.
    let moved: Vec<&str> = outcomes
        .iter()
        .filter(|o| o.moved)
        .map(|o| o.text.as_str())
        .collect();
    if !moved.is_empty() {
        let mut text = if wanted > 1 {
            format!("{} did not go. ", report::thousands(left))
        } else {
            String::new()
        };
        text += &moved[..moved.len().min(5)].join("; ");
        if moved.len() > 5 {
            let more = report::thousands(moved.len() - 5);
            text += &format!("; and {more} more, which are in dustpan's history");
        }
        return text;
    }
    match outcomes.iter().find(|o| !o.done) {
        Some(outcome) if wanted > 1 => {
            format!(
                "{} stayed, for example because: {}",
                report::thousands(left),
                outcome.text
            )
        }
        Some(outcome) => outcome.text.clone(),
        None if left > 0 => "stopped before it was its turn".into(),
        None => String::new(),
    }
}

/// Takes what is gone out of the list. Returns what is left of the line.
fn forget(session: &Session, id: u32, finds: &[dustpan_core::Find], gone: &[bool]) -> Option<Box<Find>> {
    let gone: HashSet<&str> = finds
        .iter()
        .zip(gone)
        .filter(|(_, gone)| **gone)
        .map(|(f, _)| f.path.as_str())
        .collect();
    let mut state = session.state();
    let row = state.rows.get_mut(&id)?;
    row.finds.retain(|find| !gone.contains(find.path.as_str()));
    if row.finds.is_empty() {
        state.rows.remove(&id);
        return None;
    }
    Some(Box::new(Find::new(id, &state.rows[&id], &state.base)))
}

#[tauri::command]
pub fn stop(session: State<Session>, job: u32) {
    session.stop(job);
}

#[tauri::command]
pub async fn explore<R: Runtime>(
    app: AppHandle<R>,
    job: u32,
    root: String,
    events: Channel<Walked>,
) -> Answered<Folder> {
    away(app, job, move |session| {
        measure_all(session, &root, &|walked| drop(events.send(walked)))
    })
    .await
}

pub fn measure_all(session: &Session, root: &str, tell: &dyn Fn(Walked)) -> Answered<Folder> {
    let root = paths::tidy(root);
    let progress = |progress: Progress| {
        if let Progress::Counts(c) = progress {
            tell(Walked {
                folders: c.folders,
                files: c.files,
                bytes: c.bytes,
                r#where: c.current,
            });
        }
    };
    let tree = biggest::tree(&*session.computer.disk, &root, &progress, &session.cancel).map_err(
        |error| match error {
            TreeError::Cancelled => "You stopped it, so there is nothing to show.".to_string(),
            TreeError::Io(error) => format!(
                "{} cannot be read: {}.",
                report::visible(&root),
                dustpan_core::strerror(&error)
            ),
        },
    )?;
    let mut state = session.state();
    state.tree = Some(tree);
    let tree = state.tree.as_ref().expect("just put there");
    folder_of(tree, Tree::ROOT, &state.rows).ok_or_else(|| "There is nothing to show.".into())
}

#[tauri::command]
pub fn folder(session: State<Session>, path: String) -> Answered<Folder> {
    folder_at(&session, &path)
}

fn folder_at(session: &Session, path: &str) -> Answered<Folder> {
    let state = session.state();
    let tree = state.tree.as_ref().ok_or("Nothing has been measured yet.")?;
    let id = tree
        .find(path)
        .ok_or_else(|| format!("{} was not there.", report::visible(path)))?;
    folder_of(tree, id, &state.rows).ok_or_else(|| "There is nothing to show.".into())
}

fn folder_of(tree: &Tree, id: u32, rows: &HashMap<u32, Row>) -> Option<Folder> {
    let node = tree.node(id)?;
    let path = tree.path(id)?;
    let children = tree.children(id);
    let least = node.size / 400;
    let shown = children
        .iter()
        .filter(|c| c.size >= least && c.size > 0)
        .count()
        .min(120);
    let mut veins = veins(&path, rows);
    // Inside of a find everything is part of it.
    let around = rows
        .values()
        .flat_map(|row| &row.finds)
        .find(|find| paths::within(&path, &find.path));
    let whole = around.map(|find| find.rule.key);
    let parts: Vec<Part> = children[..shown]
        .iter()
        .map(|child| part(child, &path, &mut veins, whole))
        .collect();
    // Small files are not in the tree one by one, only in the size of their folder.
    let size = node.size - parts.iter().map(|p| p.size).sum::<u64>();
    let rest = Rest {
        count: children.len() - shown,
        size,
    };
    Some(Folder {
        path,
        size: node.size,
        parts,
        rest,
        locked: node.locked,
    })
}

fn part(
    child: &NodeView,
    folder: &str,
    veins: &mut HashMap<String, Veins>,
    whole: Option<&'static str>,
) -> Part {
    let path = paths::join(folder, &child.name);
    let found = veins.remove(&paths::key(&path)).unwrap_or_default();
    let sizes = whole.map_or(found.sizes, |rule| HashMap::from([(rule, child.size)]));
    let mut veins: Vec<Vein> = sizes
        .into_iter()
        .map(|(rule, size)| Vein {
            rule,
            size: size.min(child.size),
        })
        .collect();
    veins.sort_by_key(|vein| std::cmp::Reverse(vein.size));
    Part {
        name: report::visible(&child.name),
        path,
        size: child.size,
        folder: child.folder,
        find: found.find,
        veins,
        mostly: child.mostly,
    }
}

#[derive(Default)]
struct Veins {
    find: Option<u32>,
    sizes: HashMap<&'static str, u64>,
}

/// For everything directly in a folder: how much of it can go, by rule.
fn veins(folder: &str, rows: &HashMap<u32, Row>) -> HashMap<String, Veins> {
    let mut out: HashMap<String, Veins> = HashMap::new();
    for (&id, row) in rows {
        for find in &row.finds {
            if !paths::within(&find.path, folder) {
                continue;
            }
            let mut child = find.path.clone();
            while paths::key(&paths::parent(&child)) != paths::key(folder) {
                let up = paths::parent(&child);
                if up == child {
                    break;
                }
                child = up;
            }
            let here = out.entry(paths::key(&child)).or_default();
            *here.sizes.entry(find.rule.key).or_default() += find.measure.size;
            if paths::key(&child) == paths::key(&find.path) && row.finds.len() == 1 {
                here.find = Some(id);
            }
        }
    }
    out
}

/// Everything that one line of the list stands for.
#[tauri::command]
pub fn names(session: State<Session>, id: u32) -> Answered<Vec<Piece>> {
    names_of(&session, id)
}

fn names_of(session: &Session, id: u32) -> Answered<Vec<Piece>> {
    let state = session.state();
    let row = state.rows.get(&id).ok_or("It is not in the list any more.")?;
    Ok(pieces(row, &state.base, usize::MAX))
}

#[tauri::command]
pub fn reveal(session: State<Session>, id: u32) -> Answered<()> {
    let path = path_to_show(&session, id)?;
    dustpan_core::show_in_explorer(&path).map_err(|error| dustpan_core::strerror(&error))
}

/// The folder of a line, when there is an Explorer that could show it.
fn path_to_show(session: &Session, id: u32) -> Answered<String> {
    let path = session.state().rows.get(&id).map(|row| row.finds[0].path.clone());
    let path = path.ok_or("It is not in the list any more.")?;
    if session.computer.demo {
        return Err("This computer is made up, so Explorer cannot show it.".into());
    }
    Ok(path)
}

#[tauri::command]
pub fn open_bin(session: State<Session>) -> Answered<()> {
    if session.computer.demo {
        return Err("This computer is made up, and so is its Recycle Bin.".into());
    }
    dustpan_core::open_recycle_bin().map_err(|error| dustpan_core::strerror(&error))
}

/// Opens a page that a rule or a cache names, and no other.
#[tauri::command]
pub fn open_source<R: Runtime>(app: AppHandle<R>, url: String) -> Answered<()> {
    let known = rules()
        .iter()
        .map(|r| r.source)
        .chain(advice::CACHES.iter().map(|c| c.source))
        .any(|s| s == url);
    if !known {
        return Err("This is not a page that dustpan knows.".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn choose_folder<R: Runtime>(
    app: AppHandle<R>,
    session: State<'_, Session>,
) -> Answered<Option<String>> {
    if session.computer.demo {
        return Ok(session
            .computer
            .places()
            .ok()
            .map(|p| paths::join(&p.profile, "code")));
    }
    let (send, receive) = std::sync::mpsc::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = send.send(folder);
    });
    let chosen = tauri::async_runtime::spawn_blocking(move || receive.recv().ok().flatten()).await;
    Ok(chosen.ok().flatten().map(|folder| folder.to_string()))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::computer::Computer;

    fn scanned() -> (Session, Vec<Find>, Vec<Left>) {
        let session = Session::new(Computer::made_up(false));
        let (finds, left) = scan_again(&session);
        (session, finds, left)
    }

    fn scan_again(session: &Session) -> (Vec<Find>, Vec<Left>) {
        let end = RefCell::new(None);
        look_through(session, Vec::new(), &|event| {
            if let ScanEvent::Done { finds, left, .. } = event {
                *end.borrow_mut() = Some((finds, left));
            }
        })
        .unwrap();
        end.into_inner().expect("a scan always ends with a list")
    }

    fn id(finds: &[Find], name: &str, rule: &str) -> u32 {
        finds
            .iter()
            .find(|f| f.name == name && f.rule == rule)
            .unwrap_or_else(|| panic!("no {name}"))
            .id
    }

    type Results = Vec<(u32, bool, usize, String)>;

    /// Cleans the way the page does when it shows the reviewed list.
    fn clean_all(session: &Session, token: &str) -> Answered<Results> {
        let (ids, permanent) = session.state().pending.as_ref().map_or((Vec::new(), false), |p| {
            (p.items.iter().map(|(id, _)| *id).collect(), p.permanent)
        });
        clean_these(session, token, &ids, permanent)
    }

    fn clean_these(session: &Session, token: &str, ids: &[u32], permanent: bool) -> Answered<Results> {
        let out = RefCell::new(Vec::new());
        clean_up(session, token, ids, permanent, &|event| {
            if let CleanEvent::Result {
                id, done, text, gone, ..
            } = event
            {
                out.borrow_mut().push((id, done, gone, text));
            }
        })?;
        Ok(out.into_inner())
    }

    #[test]
    fn the_made_up_computer_shows_every_kind_of_answer() {
        let (_, finds, left) = scanned();
        let kettle = finds.iter().find(|f| f.name == "kettle").unwrap();
        assert_eq!(
            (kettle.rule, kettle.place.as_str()),
            ("rust-target", "code\\kettle\\target")
        );
        assert!(
            kettle
                .evidence
                .iter()
                .any(|e| e.file.as_deref() == Some("Cargo.toml"))
        );
        let temp = finds.iter().find(|f| f.parts == 1204).unwrap();
        assert_eq!(
            (temp.name.as_str(), temp.biggest.len()),
            ("1,204 small things", 3)
        );
        let why = |name: &str| left.iter().find(|l| l.name == name).unwrap().why.clone();
        assert!(why("museum-kiosk").contains("git"));
        assert!(why("old-ledger").contains("keep"));
        assert!(why("Pictures").contains("Cargo.toml"));
        assert!(
            !finds
                .iter()
                .any(|f| f.path.contains("OneDrive") || f.path.contains("old-ledger"))
        );
    }

    #[test]
    fn the_counters_only_go_up() {
        let session = Session::new(Computer::made_up(false));
        let seen = RefCell::new(vec![0]);
        look_through(&session, Vec::new(), &|event| {
            if let ScanEvent::Progress { files, .. } = event {
                seen.borrow_mut().push(files);
            }
        })
        .unwrap();
        assert!(seen.borrow().is_sorted() && seen.borrow().last() > Some(&1000));
    }

    #[test]
    fn nothing_is_cleaned_without_a_review() {
        let (session, finds, _) = scanned();
        assert!(clean_all(&session, "").is_err());
        assert!(clean_all(&session, "a guess").is_err());
        assert_eq!(scan_again(&session).0.len(), finds.len());
    }

    #[test]
    fn a_review_is_good_for_one_cleaning_of_what_it_allowed() {
        let (session, finds, _) = scanned();
        let kettle = id(&finds, "kettle", "rust-target");
        let review = look_again(&session, &[kettle, 999_999], false).unwrap();
        assert_eq!(
            review.items.len(),
            1,
            "a number that nobody was shown means nothing"
        );
        assert_eq!(
            clean_all(&session, &review.token).unwrap(),
            [(kettle, true, 1, String::new())]
        );
        assert!(
            clean_all(&session, &review.token).is_err(),
            "the token works once"
        );
        let (now, _) = scan_again(&session);
        assert!(!now.iter().any(|f| f.name == "kettle"));
        assert_eq!(now.len(), finds.len() - 1);
    }

    #[test]
    fn a_new_scan_or_review_makes_the_old_review_worthless() {
        let (session, finds, _) = scanned();
        let kettle = [id(&finds, "kettle", "rust-target")];
        let first = look_again(&session, &kettle, false).unwrap();
        let second = look_again(&session, &kettle, false).unwrap();
        assert_ne!(first.token, second.token);
        assert!(clean_all(&session, &first.token).is_err());
        let third = look_again(&session, &kettle, false).unwrap();
        scan_again(&session);
        assert!(clean_all(&session, &third.token).is_err());
    }

    #[test]
    fn only_safe_things_are_ever_deleted_for_good() {
        let (session, finds, _) = scanned();
        let ids = [
            id(&finds, "kettle", "rust-target"),
            id(&finds, "plotter", "python-venv"),
        ];
        let review = look_again(&session, &ids, true).unwrap();
        assert_eq!(
            review.items.iter().map(|i| i.goes).collect::<Vec<_>>(),
            [Way::Delete, Way::Recycle]
        );
    }

    #[test]
    fn many_small_things_go_as_one() {
        let (session, finds, _) = scanned();
        let temp = finds.iter().find(|f| f.parts == 1204).unwrap().id;
        let review = look_again(&session, &[temp], false).unwrap();
        assert_eq!(
            clean_all(&session, &review.token).unwrap(),
            [(temp, true, 1204, String::new())]
        );
    }

    #[test]
    fn one_job_at_a_time() {
        let session = Session::new(Computer::made_up(false));
        session.begin(1, false).unwrap();
        let busy = session.busy();
        assert!(session.begin(1, false).is_err());
        drop(busy);
        session.begin(1, false).unwrap();
    }

    #[test]
    fn only_what_the_page_shows_is_cleaned() {
        let (session, finds, _) = scanned();
        let kettle = id(&finds, "kettle", "rust-target");
        let tidepool = id(&finds, "tidepool", "rust-target");
        let review = || look_again(&session, &[kettle, tidepool], true).unwrap().token;
        // One was let go of, one is new, or the way was changed after the review.
        assert!(clean_these(&session, &review(), &[tidepool], true).is_err());
        let more = [kettle, tidepool, id(&finds, "lantern", "rust-target")];
        assert!(clean_these(&session, &review(), &more, true).is_err());
        assert!(clean_these(&session, &review(), &[kettle, tidepool], false).is_err());
        assert_eq!(scan_again(&session).0.len(), finds.len());
    }

    #[test]
    fn a_line_says_how_much_of_it_goes() {
        let (session, finds, _) = scanned();
        let temp = finds.iter().find(|f| f.parts == 1204).unwrap().id;
        // Two of them are not what they were any more.
        let mut size = 0;
        for find in &mut session.state().rows.get_mut(&temp).unwrap().finds[..2] {
            size += find.measure.size;
            find.measure.files += 1;
        }
        let review = look_again(&session, &[temp], false).unwrap();
        let item = &review.items[0];
        assert_eq!(
            (item.count, item.why.as_str()),
            (1202, "it changed after you saw it")
        );
        let whole = finds.iter().find(|f| f.id == temp).unwrap().size;
        assert_eq!(item.size, whole - size);
        let end = RefCell::new(None);
        clean_up(&session, &review.token, &[temp], false, &|event| {
            if let CleanEvent::Result { done, gone, left, .. } = event {
                *end.borrow_mut() = Some((done, gone, left.unwrap().parts));
            }
        })
        .unwrap();
        assert_eq!(end.into_inner(), Some((false, 1202, 2)));
    }

    #[test]
    fn a_stop_before_the_job_runs_still_counts() {
        let (session, finds, _) = scanned();
        let ids = [id(&finds, "kettle", "rust-target")];
        let review = look_again(&session, &ids, false).unwrap();
        session.begin(1, true).unwrap();
        session.stop(1);
        assert_eq!(clean_all(&session, &review.token).unwrap(), []);
        drop(session.busy());
        session.begin(2, false).unwrap();
        assert_eq!(scan_again(&session).0.len(), finds.len());
        session.stop(2);
        assert!(
            look_again(&session, &ids, false).is_err(),
            "a review can be stopped"
        );
        assert!(session.state().pending.is_none());
    }

    #[test]
    fn a_stop_finds_its_job_in_any_order() {
        let session = Session::new(Computer::made_up(false));
        session.stop(5);
        session.begin(5, false).unwrap();
        assert!(session.stopped(), "it was stopped before it began");
        drop(session.busy());
        session.begin(6, false).unwrap();
        assert!(!session.stopped());
        session.stop(5);
        assert!(!session.stopped(), "a late stop is not for the next job");
        session.stop(6);
        assert!(session.stopped());
    }

    #[test]
    fn a_stop_lets_the_one_that_is_going_go() {
        let (session, finds, _) = scanned();
        let ids = [
            id(&finds, "kettle", "rust-target"),
            id(&finds, "tidepool", "rust-target"),
        ];
        let review = look_again(&session, &ids, true).unwrap();
        session.begin(1, true).unwrap();
        let out = RefCell::new(Vec::new());
        clean_up(&session, &review.token, &ids, true, &|event| match event {
            CleanEvent::Working { .. } => {}
            CleanEvent::Result { id, done, .. } => {
                out.borrow_mut().push((id, done));
                session.stop(1);
            }
            CleanEvent::Done { stopped, .. } => assert!(stopped),
        })
        .unwrap();
        assert_eq!(out.into_inner(), [(ids[0], true)]);
    }

    #[test]
    fn a_stop_between_the_things_of_one_line() {
        let (session, finds, _) = scanned();
        let bytecode = finds.iter().find(|f| f.rule == "python-bytecode").unwrap();
        assert!(bytecode.parts > 1);
        let review = look_again(&session, &[bytecode.id], true).unwrap();
        session.begin(1, true).unwrap();
        let end = RefCell::new(None);
        clean_up(
            &session,
            &review.token,
            &[bytecode.id],
            true,
            &|event| match event {
                CleanEvent::Working { .. } => session.stop(1),
                CleanEvent::Result { gone, text, .. } => *end.borrow_mut() = Some((gone, text)),
                CleanEvent::Done { .. } => {}
            },
        )
        .unwrap();
        assert_eq!(
            end.into_inner(),
            Some((0, "stopped before it was its turn".into()))
        );
    }

    #[test]
    fn the_window_waits_for_a_cleaning_but_for_nothing_else() {
        let session = Session::new(Computer::made_up(false));
        session.begin(1, false).unwrap();
        assert!(session.close());
        drop(session.busy());
        assert!(session.begin(1, true).is_err(), "it is on its way out");
        session.stay();
        session.begin(1, true).unwrap();
        assert!(!session.close() && session.stopped());
        drop(session.busy());
        assert!(session.closing() && session.close());
    }

    #[test]
    fn where_something_is_left_is_said_first() {
        let outcome = |text: &str| Outcome {
            done: false,
            text: text.into(),
            moved: text.contains("what is left"),
        };
        let all = [
            outcome("in use"),
            outcome("3 items could not be deleted, what is left is in D:\\x"),
        ];
        assert!(describe(&all, 2, "").contains("what is left"));
        assert_eq!(describe(&all[..1], 1, ""), "in use");
    }

    #[test]
    fn closed_and_missing_folders_are_refused_with_a_reason() {
        let session = Session::new(Computer::made_up(false));
        let ask = |path: &str| look_through(&session, vec![path.into()], &|_| ()).unwrap_err();
        assert_eq!(
            ask("C:\\Windows"),
            "Dustpan does not look in C:\\Windows: it belongs to Windows or to installed programs."
        );
        assert!(ask("C:\\Users\\sam\\AppData").ends_with("programs keep their data there."));
        assert!(ask("C:\\Users\\sam\\nothing").contains("no folder"));
    }

    #[test]
    fn the_drive_adds_up_and_shows_what_can_go() {
        let (session, _, _) = scanned();
        let root = measure_all(&session, "C:\\", &|_| ()).unwrap();
        assert_eq!(
            root.parts.iter().map(|p| p.size).sum::<u64>() + root.rest.size,
            root.size
        );
        let state = session.state();
        let tree = state.tree.as_ref().unwrap();
        let at = |path: &str| folder_of(tree, tree.find(path).unwrap(), &state.rows).unwrap();
        let sam = at("C:\\Users\\sam");
        let code = sam.parts.iter().find(|p| p.name == "code").unwrap();
        assert_eq!(code.veins[0].rule, "rust-target");
        assert!(code.veins.iter().map(|v| v.size).sum::<u64>() <= code.size);
        assert_eq!(
            sam.parts.iter().find(|p| p.name == "Videos").unwrap().mostly,
            Some(biggest::Sort::Video)
        );
        let kettle = at("C:\\Users\\sam\\code\\kettle");
        assert!(
            kettle
                .parts
                .iter()
                .find(|p| p.name == "target")
                .unwrap()
                .find
                .is_some()
        );
        let inside = at("C:\\Users\\sam\\code\\kettle\\target");
        assert!(
            inside
                .parts
                .iter()
                .all(|p| p.veins.len() == 1 && p.veins[0].size == p.size)
        );
    }

    #[test]
    fn a_line_and_a_folder_can_be_asked_about() {
        let (session, finds, _) = scanned();
        let many = finds.iter().find(|f| f.parts == 1204).unwrap();
        assert_eq!(names_of(&session, many.id).unwrap().len(), 1204);
        let gone = "It is not in the list any more.";
        assert_eq!(names_of(&session, 9999).err().unwrap(), gone);
        assert_eq!(path_to_show(&session, 9999).unwrap_err(), gone);
        assert!(path_to_show(&session, many.id).unwrap_err().contains("made up"));

        let none = folder_at(&session, "C:\\").err().unwrap();
        assert_eq!(none, "Nothing has been measured yet.");
        let whole = measure_all(&session, "C:\\", &|_| {}).unwrap();
        assert!(folder_at(&session, "C:\\").unwrap().size == whole.size);
        let lost = folder_at(&session, "C:\\nowhere").err().unwrap();
        assert_eq!(lost, "C:\\nowhere was not there.");
    }

    #[test]
    fn a_drive_that_cannot_be_measured_says_why() {
        let session = Session::new(Computer::made_up(false));
        let why = measure_all(&session, "C:\\nowhere", &|_| {}).err().unwrap();
        assert!(why.starts_with("C:\\nowhere cannot be read: "), "{why}");
        session.cancel.store(true, Ordering::SeqCst);
        let why = measure_all(&session, "C:\\", &|_| {}).err().unwrap();
        assert_eq!(why, "You stopped it, so there is nothing to show.");
    }

    #[test]
    fn a_reason_ends_the_sentence() {
        for (why, sentence) in [
            ("application data", "programs keep their data there"),
            ("settings of a program", "a program keeps its settings there"),
            ("in a synced folder", "it is in a synced folder"),
            ("holds keys", "it holds keys"),
        ] {
            assert_eq!(because(why), sentence);
        }
    }

    #[test]
    fn what_stayed_is_told_in_one_line() {
        let one = |done, text: &str, moved| Outcome {
            done,
            text: text.into(),
            moved,
        };
        assert_eq!(describe(&[], 3, "a note"), "a note");
        assert_eq!(describe(&[one(true, "", false)], 1, ""), "");
        assert_eq!(
            describe(&[one(true, "", false)], 2, ""),
            "stopped before it was its turn"
        );
        assert_eq!(describe(&[one(false, "in use", false)], 1, ""), "in use");
        assert_eq!(
            describe(&[one(false, "in use", false), one(true, "", false)], 2, ""),
            "1 stayed, for example because: in use"
        );
        assert_eq!(describe(&[one(false, "over there", true)], 1, ""), "over there");
        let moved: Vec<Outcome> = (0..7).map(|i| one(false, &format!("m{i}"), true)).collect();
        assert_eq!(
            describe(&moved, 7, ""),
            "7 did not go. m0; m1; m2; m3; m4; and 2 more, which are in dustpan's history"
        );
    }
}
