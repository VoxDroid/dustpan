//! The commands. `main` gives them the real computer; the tests a made-up one.

#![deny(unsafe_op_in_unsafe_fn, missing_debug_implementations)]

use std::io::Write;
use std::sync::Arc;

use dustpan_core::disk::real_path;
use dustpan_core::examine::now;
use dustpan_core::report::{self, visible, Row};
use dustpan_core::rules::{by_key, Look};
use dustpan_core::{
    ages, paths, rules, scan_all, sizes, strerror, Answer, Examiner, Find, Guard, NoPlaces, Places, RealDisk,
};

const DEFAULT_MIN: u64 = 10 << 20;

/// Everything a command gets from the outside.
pub struct Env<'a> {
    pub places: &'a dyn Fn() -> Result<Places, NoPlaces>,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
}

impl std::fmt::Debug for Env<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Env").finish_non_exhaustive()
    }
}

struct Run<'a> {
    places: &'a dyn Fn() -> Result<Places, NoPlaces>,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
}

macro_rules! say {
    ($run:expr) => {{ let _ = writeln!($run.out); }};
    ($run:expr, $($part:tt)*) => {{ let _ = writeln!($run.out, $($part)*); }};
}

const HELP: &str = "usage: dustpan command ...

  scan [folder ...]  show what could be cleaned; changes nothing
  rules              list what can be cleaned and the evidence it needs
  why <path>         explain why a folder would or would not be offered

scan also takes:
  --min SIZE         smallest size to show (10 MB)
  --older AGE        only what is unchanged for this long: 30d, 6m, 1y
  --each             do not take small things of one kind together";

/// What was typed: the command, the folders and the options.
#[derive(Default)]
struct Args {
    command: String,
    paths: Vec<String>,
    min: Option<u64>,
    older: u64,
    each: bool,
}

fn read_args(words: &[String]) -> Result<Args, String> {
    let mut words = words.iter();
    let mut args = Args {
        command: words.next().cloned().unwrap_or_default(),
        ..Args::default()
    };
    while let Some(word) = words.next() {
        match word.as_str() {
            "--min" => {
                let size = words.next().and_then(|value| sizes::read(value));
                args.min = Some(size.ok_or("--min needs a size, such as 100MB")?);
            }
            "--older" => {
                let age = words.next().and_then(|value| ages::read(value));
                args.older = age.ok_or("--older needs an age, such as 30d or 1y")?;
            }
            "--each" => args.each = true,
            other if other.starts_with('-') => return Err(format!("There is no option {other}.")),
            other => args.paths.push(other.to_string()),
        }
    }
    Ok(args)
}

/// Returns the exit code.
pub fn run(words: &[String], env: Env) -> u8 {
    let Env { places, out, err } = env;
    let mut run = Run { places, out, err };
    let args = match read_args(words) {
        Ok(args) => args,
        Err(text) => {
            let _ = writeln!(run.err, "{text}");
            return 1;
        }
    };
    let done = match args.command.as_str() {
        "scan" => run.scan(&args),
        "why" if args.paths.len() == 1 => run.why(&args),
        "why" => Err("why needs one path.".to_string()),
        "rules" => run.rules(),
        "" | "-h" | "--help" => {
            say!(run, "{HELP}");
            Ok(0)
        }
        other => Err(format!("There is no command {other}.")),
    };
    let _ = run.out.flush();
    match done {
        Ok(code) => code,
        Err(text) => {
            let _ = writeln!(run.err, "{text}");
            1
        }
    }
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
    fn examiner(&self, args: &Args) -> Result<Examiner, String> {
        let places = (self.places)().map_err(|e| e.to_string())?;
        let mut examiner = Examiner::new(Arc::new(RealDisk::new()), Guard::new(places), now());
        examiner.days = args.older;
        Ok(examiner)
    }

    fn look_around(&self, examiner: &Examiner, args: &Args) -> Result<Looked, String> {
        let asked = if args.paths.is_empty() {
            vec![examiner.guard.places.profile.clone()]
        } else {
            args.paths.clone()
        };
        let mut roots = Vec::new();
        for root in asked.iter().map(|p| full(p)) {
            if let Some(why) = examiner.guard.closed(&root) {
                return Err(format!("Not looking in {}: {why}.", visible(&root)));
            }
            if !is_dir(&root) {
                return Err(format!("There is no folder {}.", visible(&root)));
            }
            roots.push(root);
        }
        let found = scan_all(examiner, &roots, args.paths.is_empty(), &|_| {});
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

    fn scan(&mut self, args: &Args) -> Result<u8, String> {
        let examiner = self.examiner(args)?;
        let (rows, everything, base) = self.look_around(&examiner, args)?;
        self.show(&examiner, args, &rows, &everything, &base);
        if !rows.is_empty() {
            let total = report::total(&rows);
            say!(self, "\n{total} in all. Nothing was changed.");
        }
        Ok(0)
    }

    fn rules(&mut self) -> Result<u8, String> {
        say!(self, "{}", report::rules(rules()).join("\n"));
        Ok(0)
    }

    fn why(&mut self, args: &Args) -> Result<u8, String> {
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
                return Ok(0);
            }
        }
        if !matches!(examiner.disk.look(&path), Ok(Some(_))) {
            return Err(format!("There is nothing at {}.", visible(&path)));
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
                    .map_err(|e| format!("{}: {}", strerror(&e), visible(&path)))?
                    .map(str::to_string),
            };
            let never = never.unwrap_or_else(|| "dustpan does not know what this is".into());
            say!(self, "It stays: {never}.");
        }
        Ok(0)
    }
}
