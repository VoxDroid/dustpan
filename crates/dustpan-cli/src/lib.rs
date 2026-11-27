//! The commands. `main` gives them the real computer; the tests a made-up one.

#![deny(unsafe_op_in_unsafe_fn, missing_debug_implementations)]

mod args;

use std::cell::RefCell;
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use args::{Args, HELP, Instead};
use dustpan_core::disk::real_path;
use dustpan_core::examine::now;
use dustpan_core::report::{self, Row, thousands, visible};
use dustpan_core::rules::{Level, Look, by_key};
use dustpan_core::table::{columns, shorten};
use dustpan_core::{
    Answer, Cleaner, Examiner, Find, Guard, Hands, Log, NoPlaces, Places, Progress, RealDisk, advice,
    biggest, measure_until, paths, pick::pick, rules, scan_all, sizes, strerror,
};

const DEFAULT_MIN: u64 = 10 << 20;

/// Everything a command gets from the outside.
pub struct Env<'a> {
    pub places: &'a dyn Fn() -> Result<Places, NoPlaces>,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    /// A line that somebody typed, or None at the end of input.
    pub input: &'a mut dyn FnMut() -> Option<String>,
    /// Somebody sits at a console: needed for cleaning.
    pub console: bool,
    /// Standard error is a console, which gets the progress line.
    pub progress: bool,
    pub hands: &'a dyn Hands,
    pub cancel: &'a AtomicBool,
}

impl std::fmt::Debug for Env<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Env")
            .field("console", &self.console)
            .finish_non_exhaustive()
    }
}

enum End {
    /// One line on standard error, exit 1.
    Exit(String),
    /// Exit 130, with what somebody has to know.
    Stopped(String),
}

/// Shows on a terminal which folder is being read.
struct Line<'a> {
    err: RefCell<&'a mut dyn Write>,
    on: bool,
    last: RefCell<Option<Instant>>,
}

impl Line<'_> {
    fn show(&self, folder: &str) {
        let due = self
            .last
            .borrow()
            .is_none_or(|last| last.elapsed() > Duration::from_millis(200));
        if self.on && !folder.is_empty() && due {
            *self.last.borrow_mut() = Some(Instant::now());
            let mut err = self.err.borrow_mut();
            let _ = write!(err, "\r{:<75}", shorten(&visible(folder), 70));
            let _ = err.flush();
        }
    }

    fn progress(&self, progress: Progress) {
        if let Progress::Counts(counts) = progress {
            self.show(&counts.current);
        }
    }

    fn clear(&self) {
        if self.on {
            let mut err = self.err.borrow_mut();
            let _ = write!(err, "\r{}\r", " ".repeat(76));
            let _ = err.flush();
        }
    }
}

struct Run<'a> {
    places: &'a dyn Fn() -> Result<Places, NoPlaces>,
    out: &'a mut dyn Write,
    line: Line<'a>,
    input: &'a mut dyn FnMut() -> Option<String>,
    console: bool,
    hands: &'a dyn Hands,
    cancel: &'a AtomicBool,
}

macro_rules! say {
    ($run:expr) => {{ let _ = writeln!($run.out); }};
    ($run:expr, $($part:tt)*) => {{ let _ = writeln!($run.out, $($part)*); }};
}

/// Returns the exit code.
pub fn run(words: &[String], env: Env) -> u8 {
    let Env {
        places,
        out,
        err,
        input,
        console,
        progress,
        hands,
        cancel,
    } = env;
    let line = Line {
        err: RefCell::new(err),
        on: progress,
        last: RefCell::new(None),
    };
    let mut run = Run {
        places,
        out,
        line,
        input,
        console,
        hands,
        cancel,
    };
    let args = match args::parse(words) {
        Ok(args) => args,
        Err(Instead::Show(text)) => {
            say!(run, "{text}");
            return 0;
        }
        Err(Instead::Wrong(text)) => {
            let _ = writeln!(run.line.err.borrow_mut(), "{text}");
            return 2;
        }
    };
    let Some(command) = args.command else {
        say!(run, "{HELP}");
        return 0;
    };
    let done = match command {
        "scan" => run.scan(&args),
        "clean" => run.clean(&args),
        "top" => run.top(&args),
        "why" => run.why(&args),
        _ => run.rules(),
    };
    let _ = run.out.flush();
    let (text, code) = match done {
        Ok(code) => return code,
        Err(End::Exit(text)) => (text, 1),
        Err(End::Stopped(message)) => (format!("\nStopped. {message}").trim_end().to_string(), 130),
    };
    let _ = writeln!(run.line.err.borrow_mut(), "{text}");
    code
}

fn full(path: &str) -> String {
    real_path(path)
}

fn is_dir(path: &str) -> bool {
    std::fs::metadata(paths::wide(path)).is_ok_and(|m| m.is_dir())
}

/// (rows to show, all rows, the folder all paths are in)
type Looked = (Vec<Row>, Vec<Row>, String);

impl Run<'_> {
    fn stop_here(&self) -> Result<(), End> {
        if self.cancel.load(Ordering::SeqCst) {
            Err(End::Stopped(String::new()))
        } else {
            Ok(())
        }
    }

    fn examiner(&self, args: &Args) -> Result<Examiner, End> {
        let places = (self.places)().map_err(|e| End::Exit(e.to_string()))?;
        let mut examiner = Examiner::new(Arc::new(RealDisk::new()), Guard::new(places), now());
        examiner.days = args.older;
        Ok(examiner)
    }

    fn look_around(&self, examiner: &Examiner, args: &Args) -> Result<Looked, End> {
        let asked = if args.paths.is_empty() {
            vec![examiner.guard.places.profile.clone()]
        } else {
            args.paths.clone()
        };
        let mut roots = Vec::new();
        for root in asked.iter().map(|p| full(p)) {
            if let Some(why) = examiner.guard.closed(&root) {
                return Err(End::Exit(format!("Not looking in {}: {why}.", visible(&root))));
            }
            if !is_dir(&root) {
                return Err(End::Exit(format!("There is no folder {}.", visible(&root))));
            }
            roots.push(root);
        }
        let found = scan_all(
            examiner,
            &roots,
            args.paths.is_empty(),
            &|p| self.line.progress(p),
            self.cancel,
        );
        self.line.clear();
        let found = found.map_err(|_| End::Stopped(String::new()))?;
        let finds: Vec<Find> = found
            .into_iter()
            .filter_map(|answer| {
                if let Answer::Find(find) = answer {
                    Some(find)
                } else {
                    None
                }
            })
            .collect();
        let rows = report::rows(finds, args.each);
        let least = args.min.unwrap_or(DEFAULT_MIN);
        let big = rows.iter().filter(|row| row.size() >= least).cloned().collect();
        let base = if roots.len() == 1 {
            roots.swap_remove(0)
        } else {
            String::new()
        };
        Ok((big, rows, base))
    }

    /// Print the list and what is not in it.
    fn show(&mut self, examiner: &Examiner, args: &Args, shown: &[Row], everything: &[Row], base: &str) {
        if !base.is_empty() {
            say!(self, "In {}:\n", visible(base));
        }
        let table = report::table(shown, examiner.now, base, true);
        let table = if table.is_empty() {
            "Nothing to clean.".into()
        } else {
            table.join("\n")
        };
        say!(self, "{table}");
        let least = args.min.unwrap_or(DEFAULT_MIN);
        let hidden: Vec<&Row> = everything.iter().filter(|row| row.size() < least).collect();
        if !hidden.is_empty() {
            let (count, total) = (hidden.len(), report::total(hidden));
            say!(self, "\n{count} smaller ({total}) not shown; --min 0 shows them.");
        }
    }

    /// Caches that dustpan leaves to their own tool.
    fn show_caches(&mut self, examiner: &Examiner, least: u64) -> Result<(), End> {
        let mut found = Vec::new();
        let present =
            advice::present(&*examiner.disk, &examiner.guard.places).map_err(|e| End::Exit(strerror(&e)))?;
        for (cache, entry) in present {
            self.line.show(&entry.path);
            let measure = measure_until(&*examiner.disk, &entry, self.cancel)
                .map_err(|_| End::Stopped(String::new()))?;
            found.push((measure.size, cache));
        }
        self.line.clear();
        found.sort_by_key(|(size, _)| std::cmp::Reverse(*size));
        let cells: Vec<[String; 3]> = found
            .into_iter()
            .filter(|(size, _)| *size >= least)
            .map(|(size, cache)| [sizes::show(size), cache.title.into(), cache.command.into()])
            .collect();
        if !cells.is_empty() {
            say!(self, "\nNot cleaned by dustpan, these commands do it:");
            let lines: Vec<String> = columns(&cells, &[0]).iter().map(|l| format!("    {l}")).collect();
            say!(self, "{}", lines.join("\n"));
        }
        Ok(())
    }

    fn scan(&mut self, args: &Args) -> Result<u8, End> {
        let examiner = self.examiner(args)?;
        let (rows, everything, base) = self.look_around(&examiner, args)?;
        self.show(&examiner, args, &rows, &everything, &base);
        if args.paths.is_empty() {
            self.show_caches(&examiner, args.min.unwrap_or(DEFAULT_MIN))?;
        }
        if !rows.is_empty() {
            let total = report::total(&rows);
            say!(
                self,
                "\n{total} in all. Nothing was changed; clean lets you choose from this list."
            );
        }
        Ok(0)
    }

    fn clean(&mut self, args: &Args) -> Result<u8, End> {
        if !self.console {
            return Err(End::Exit(
                "Cleaning needs a person at the keyboard. Use scan to only look.".into(),
            ));
        }
        if self.hands.elevated() {
            let text = "Please run this without administrator rights. Nothing it cleans needs them.";
            return Err(End::Exit(text.into()));
        }
        let examiner = self.examiner(args)?;
        let (rows, everything, base) = self.look_around(&examiner, args)?;
        self.show(&examiner, args, &rows, &everything, &base);
        if rows.is_empty() {
            return Ok(0);
        }
        let chosen = self.choose(&rows, args.permanent, &base)?;
        if chosen.is_empty() {
            say!(self, "Nothing was changed.");
            return Ok(0);
        }
        let log = Log::new(&paths::join(&examiner.guard.places.local, "dustpan"));
        let cleaner = Cleaner::new(&examiner, &log, self.hands);
        let (mut left, mut bin_used) = (0, false);
        for row in chosen {
            let line = &self.line;
            let results = cleaner.clean(&row.finds, args.permanent, &|path| line.show(path), self.cancel);
            line.clear();
            let results = results.map_err(|stopped| End::Stopped(stopped.message))?;
            let failed: Vec<_> = row.finds.iter().zip(&results).filter(|(_, r)| !r.done).collect();
            left += failed.len();
            bin_used |= results.iter().any(|r| r.text == "recycled");
            let word = if failed.is_empty() {
                "done"
            } else if failed.len() < row.finds.len() {
                "part"
            } else {
                "left"
            };
            let stayed = if word == "part" {
                format!(", {} of them stayed", thousands(failed.len()))
            } else {
                String::new()
            };
            say!(self, "{word}  {}{stayed}", row.where_(&base));
            // These must not be missed.
            let (moved, rest): (Vec<_>, Vec<_>) = failed
                .into_iter()
                .partition(|(_, r)| r.text.contains("it is now"));
            for (find, result) in moved.iter().chain(rest.iter().take(5)) {
                say!(
                    self,
                    "      {}: {}",
                    report::short(&find.path, &base),
                    result.text
                );
            }
            if rest.len() > 5 {
                say!(
                    self,
                    "      and {} more, see {}",
                    thousands(rest.len() - 5),
                    visible(&log.path)
                );
            }
        }
        self.stop_here()?;
        if bin_used {
            say!(
                self,
                "\nThe space of recycled things comes back when you empty the Recycle Bin."
            );
        }
        Ok(u8::from(left > 0))
    }

    fn ask(&mut self, question: &str) -> Result<String, End> {
        let _ = write!(self.out, "{question}");
        let _ = self.out.flush();
        let answer = (self.input)();
        self.stop_here()?;
        answer.ok_or_else(|| End::Stopped(String::new()))
    }

    /// Ask which ones, show them again, and ask for the word that means yes.
    fn choose<'r>(&mut self, rows: &'r [Row], permanent: bool, base: &str) -> Result<Vec<&'r Row>, End> {
        let words = self.ask("\nWhich numbers? (like 1 3-5, Enter for none) ")?;
        let numbers =
            pick(&words, rows.len()).map_err(|error| End::Exit(format!("{error}. Nothing was changed.")))?;
        let chosen: Vec<&Row> = numbers.into_iter().map(|n| &rows[n - 1]).collect();
        let (gone, kept): (Vec<&Row>, Vec<&Row>) = chosen
            .iter()
            .partition(|row| permanent && row.rule().level == Level::Safe);
        for (part, text) in [
            (&kept, "This goes to the Recycle Bin:"),
            (&gone, "This is DELETED FOR GOOD:"),
        ] {
            if !part.is_empty() {
                say!(self, "\n{text}");
                say!(self, "{}", report::chosen(part, base).join("\n"));
            }
        }
        if chosen.is_empty() {
            return Ok(chosen);
        }
        let count: usize = chosen.iter().map(|row| row.finds.len()).sum();
        let word = format!("{} {count}", if gone.is_empty() { "recycle" } else { "delete" });
        let total = report::total(chosen.iter().copied());
        let typed = self.ask(&format!(
            "\n{total} in all. Type '{word}', the number of things, to go on: "
        ))?;
        Ok(if typed.trim().to_lowercase() == word {
            chosen
        } else {
            Vec::new()
        })
    }

    fn top(&mut self, args: &Args) -> Result<u8, End> {
        let root = full(args.paths.first().map_or(".", String::as_str));
        let tree = biggest::tree(&RealDisk::new(), &root, &|p| self.line.progress(p), self.cancel);
        let tree = tree.map_err(|error| match error {
            biggest::TreeError::Cancelled => End::Stopped(String::new()),
            biggest::TreeError::Io(error) => End::Exit(format!("{}: {}", strerror(&error), visible(&root))),
        })?;
        self.line.clear();
        let Some(whole) = tree.node(biggest::Tree::ROOT) else {
            return Ok(0);
        };
        let least = args.min.unwrap_or((whole.size / 50).max(1));
        let mut cells = vec![[sizes::show(whole.size), visible(&root)]];
        cells.extend(tree.lines(biggest::Tree::ROOT, least).into_iter().map(|line| {
            let end = if line.folder { "\\" } else { "" };
            let name = "  ".repeat(line.level + 1) + &visible(&line.name) + end;
            [sizes::show(line.size), name]
        }));
        say!(self, "{}", columns(&cells, &[0]).join("\n"));
        say!(self, "\nEverything of at least {}.", sizes::show(least));
        if whole.locked > 0 {
            say!(
                self,
                "{} folders could not be read and are not counted.",
                whole.locked
            );
        }
        Ok(0)
    }

    fn rules(&mut self) -> Result<u8, End> {
        say!(self, "{}", report::rules(rules()).join("\n"));
        Ok(0)
    }

    fn why(&mut self, args: &Args) -> Result<u8, End> {
        let examiner = self.examiner(args)?;
        let path = full(&args.paths[0]);
        let places = &examiner.guard.places;
        let mut fitting: Vec<_> = rules()
            .iter()
            .filter(|rule| {
                let home = rule.home.map(|home| home(places)).filter(|h| !h.is_empty());
                home.is_some_and(|home| {
                    let there = if rule.each {
                        paths::parent(&path)
                    } else {
                        path.clone()
                    };
                    paths::key(&there) == paths::key(&home)
                })
            })
            .collect();
        if fitting.is_empty() {
            if let Some(never) = examiner.guard.closed(&path) {
                say!(self, "It stays: {never}.");
                for cache in advice::CACHES {
                    if paths::within(&path, &cache.path(places)) {
                        say!(self, "{} empties it with: {}", cache.title, cache.command);
                    }
                }
                return Ok(0);
            }
        }
        if !matches!(examiner.disk.look(&path), Ok(Some(_))) {
            return Err(End::Exit(format!("There is nothing at {}.", visible(&path))));
        }
        let look = Look::new(&*examiner.disk, &path);
        for rule in rules() {
            // A rule without a name has an opinion only when its evidence is there.
            let fits = if rule.names.is_empty() {
                is_dir(&path) && rule.seen(&look)
            } else {
                rule.fits(paths::name(&path))
            };
            if rule.home.is_none() && fits {
                fitting.extend(by_key(rule.key));
            }
        }
        let answers: Vec<Answer> = fitting.iter().map(|rule| examiner.examine(rule, &path)).collect();
        if let Some(find) = answers.iter().find_map(Answer::find) {
            let size = sizes::show(find.measure.size);
            say!(
                self,
                "It may go: {}, {size}. To get it back: {}.",
                find.rule.title,
                find.rule.rebuild
            );
            return Ok(0);
        }
        for answer in &answers {
            if let Answer::Left(left) = answer {
                say!(self, "It stays: {} ({}).", left.why, left.rule.title);
            }
        }
        if answers.is_empty() {
            let never = match examiner.guard.refuse(&path, None, false) {
                Some(why) => Some(why),
                None => examiner
                    .guard
                    .linked(&*examiner.disk, &path)
                    .map_err(|e| End::Exit(format!("{}: {}", strerror(&e), visible(&path))))?
                    .map(str::to_string),
            };
            let never = never.unwrap_or_else(|| "dustpan does not know what this is".into());
            say!(self, "It stays: {never}.");
        }
        Ok(0)
    }
}
