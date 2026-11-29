//! The command line, on a small computer inside a temporary folder.

#[path = "common/temp.rs"]
mod temp;

use std::io;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use dustpan_cli::{Env, run};
use dustpan_core::recycle::{Hands, NotRecycled, RecycleError};
use dustpan_core::{Places, System};
use temp::{Temp, exists};

/// Deleting is real; recycling is only written down.
#[derive(Default)]
struct Noting {
    gone: Mutex<Vec<String>>,
    refuse: Vec<String>,
    admin: bool,
}

impl Hands for Noting {
    fn elevated(&self) -> bool {
        self.admin
    }
    fn recycle(&self, path: &str, _: &AtomicBool) -> Result<String, RecycleError> {
        if self.refuse.iter().any(|end| path.ends_with(end)) {
            return Err(RecycleError::Not(NotRecycled("in use".into())));
        }
        self.gone.lock().unwrap().push(path.to_string());
        Ok("bin".into())
    }
    fn exists(&self, path: &str) -> bool {
        System.exists(path)
    }
    fn create_folder(&self, path: &str) -> io::Result<()> {
        System.create_folder(path)
    }
    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        System.rename(from, to)
    }
    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        System.remove_empty_folder(path)
    }
    fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
        System.delete(path, folder)
    }
    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        System.everything(top)
    }
    fn is_busy(&self, path: &str) -> bool {
        System.is_busy(path)
    }
}

struct Computer {
    temp: Temp,
    home: String,
    target: String,
    hands: Noting,
    console: bool,
    code: u8,
}

fn computer() -> Computer {
    let temp = Temp::new();
    temp.write("sam\\app\\Cargo.toml", b"x");
    temp.write("sam\\app\\target\\.rustc_info.json", &vec![b'x'; 20_000_000]);
    let home = temp.path("sam");
    let target = format!("{home}\\app\\target");
    Computer {
        temp,
        home,
        target,
        hands: Noting::default(),
        console: true,
        code: 0,
    }
}

impl Computer {
    fn write(&self, name: &str, size: usize) -> String {
        self.temp.write(&format!("sam\\{name}"), &vec![b'x'; size])
    }

    /// Run a command with somebody typing `answers`; returns both outputs together.
    fn typed(&mut self, args: &[&str], answers: &[&str]) -> String {
        let home = self.home.clone();
        let places = move || {
            Ok(Places {
                profile: home.clone(),
                local: format!("{home}\\AppData\\Local"),
                keep: vec![("profile".into(), home.clone())],
                data: vec![format!("{home}\\AppData")],
                ..Places::default()
            })
        };
        let words: Vec<String> = args.iter().map(ToString::to_string).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut answers = answers.iter();
        let mut input = || answers.next().map(ToString::to_string);
        self.code = run(
            &words,
            Env {
                places: &places,
                out: &mut out,
                err: &mut err,
                input: &mut input,
                console: self.console,
                progress: false,
                hands: &self.hands,
                cancel: &AtomicBool::new(false),
            },
        );
        String::from_utf8(out).unwrap() + &String::from_utf8(err).unwrap()
    }

    fn run(&mut self, args: &[&str]) -> String {
        self.typed(args, &[])
    }

    fn gone(&self) -> Vec<String> {
        std::mem::take(&mut *self.hands.gone.lock().unwrap())
    }
}

#[test]
fn scan() {
    let mut c = computer();
    let text = c.run(&["scan"]);
    assert!(text.contains("  app\\target"), "{text}");
    assert!(text.contains("Nothing was changed"));
    assert!(exists(&c.target));
    let home = c.home.clone();
    let text = c.run(&["scan", &home, "--min", "50 MB"]);
    assert!(text.contains("1 smaller (19.1 MB) not shown"), "{text}");
    assert!(c.run(&["scan", "--older", "1d"]).contains("Nothing to clean"));
}

#[test]
fn help_and_rules() {
    let mut c = computer();
    assert!(c.run(&[]).contains("scan"));
    assert!(c.run(&["rules"]).contains("Rust build"));
    assert_eq!(c.run(&["--version"]), "3.0.0\n");
}

#[test]
fn errors_are_one_plain_line() {
    let mut c = computer();
    let path = format!("{}\\nothing", c.home);
    let text = c.run(&["top", &path]);
    assert_eq!((c.code, text.matches('\n').count()), (1, 1), "{text}");
    assert!(text.ends_with(&format!(": {path}\n")), "{text}");
}

#[test]
fn clean_asks_twice() {
    let mut c = computer();
    c.typed(&["clean"], &["1", "recycle 1"]);
    assert_eq!(c.gone(), [c.target.clone()]);
    for answers in [&["1", "yes"][..], &["1", ""], &[""], &["2"], &["1"], &[]] {
        c.typed(&["clean"], answers);
        assert!(c.gone().is_empty(), "{answers:?}");
    }
    assert_eq!(c.code, 130);
    assert!(exists(&c.target));
}

#[test]
fn clean_needs_a_person_without_admin_rights() {
    let mut c = computer();
    c.console = false;
    assert!(
        c.typed(&["clean"], &["1", "recycle 1"])
            .contains("needs a person")
    );
    c.console = true;
    c.hands.admin = true;
    assert!(c.typed(&["clean"], &["1", "recycle 1"]).contains("administrator"));
    assert!(c.gone().is_empty());
}

#[test]
fn permanent() {
    let mut c = computer();
    c.typed(&["clean", "--permanent"], &["1", "recycle 1"]);
    assert!(exists(&c.target) && c.gone().is_empty());
    let text = c.typed(&["clean", "--permanent"], &["1", "delete 1"]);
    assert!(!exists(&c.target), "{text}");
    assert!(exists(&format!("{}\\app\\Cargo.toml", c.home)));
    assert!(exists(&format!(
        "{}\\AppData\\Local\\dustpan\\history.jsonl",
        c.home
    )));
}

#[test]
fn top() {
    let mut c = computer();
    let home = c.home.clone();
    assert!(c.run(&["top", &home]).contains("app\\"));
}

#[test]
fn caches() {
    let mut c = computer();
    c.write("AppData\\Local\\pip\\Cache\\x", 5000);
    let home = c.home.clone();
    assert!(c.run(&["scan", "--min", "1"]).contains("pip cache purge"));
    assert!(!c.run(&["scan"]).contains("pip cache purge"));
    assert!(!c.run(&["scan", &home, "--min", "1"]).contains("pip cache purge"));
}

#[test]
fn why() {
    let mut c = computer();
    let (home, target) = (c.home.clone(), c.target.clone());
    assert!(c.run(&["why", &target]).contains("may go: Rust build"));
    std::fs::remove_file(format!("{home}\\app\\Cargo.toml")).unwrap();
    assert!(c.run(&["why", &target]).contains("stays: no Cargo.toml"));
    assert!(c.run(&["why", &format!("{home}\\app")]).contains("does not know"));
    assert!(
        c.run(&["why", &format!("{home}\\AppData\\Local\\x")])
            .contains("application data")
    );
    assert!(
        c.run(&["why", &format!("{home}\\AppData\\Local\\uv\\cache")])
            .contains("uv cache clean")
    );
    assert!(
        c.run(&["why", &format!("{home}\\nothing\\here")])
            .contains("There is nothing")
    );
    assert_eq!(c.code, 1);
}

#[test]
fn known_places() {
    let mut c = computer();
    let file = c.write("AppData\\Local\\npm-cache\\_cacache\\content-v2\\x", 30_000_000);
    c.write("AppData\\Local\\npm-cache\\_cacache\\index-v5\\x", 1);
    let home = c.home.clone();
    assert!(c.run(&["scan"]).contains("_cacache"));
    assert!(!c.run(&["scan", &home]).contains("_cacache"));
    assert!(exists(&file));
}

#[test]
fn small_things_are_shown_and_cleaned_together() {
    let mut c = computer();
    let names: Vec<String> = ["a", "b"]
        .map(|p| c.write(&format!("app\\{p}\\__pycache__\\m.cpython-39.pyc"), 6_000_000))
        .to_vec();
    assert!(c.run(&["scan"]).contains("2 in app"));
    c.typed(&["clean"], &["2", "recycle 1"]);
    assert!(c.gone().is_empty());
    c.typed(&["clean"], &["2", "recycle 2"]);
    let mut folders: Vec<String> = names.iter().map(|n| dustpan_core::paths::parent(n)).collect();
    let mut gone = c.gone();
    folders.sort();
    gone.sort();
    assert_eq!(gone, folders);
    assert!(
        c.run(&["scan", "--each", "--min", "0"])
            .contains("a\\__pycache__")
    );
}

#[test]
fn what_stayed_is_named_with_its_reason() {
    let mut c = computer();
    c.write("app\\__pycache__\\m.cpython-39.pyc", 20);
    c.write("app\\b\\__pycache__\\m.cpython-39.pyc", 10);
    c.hands.refuse = vec!["b\\__pycache__".into(), c.target.clone()];
    let text = c.typed(&["clean", "--min", "0"], &["1-2", "recycle 3"]);
    assert!(
        text.contains("left  app\\target\n      app\\target: in use"),
        "{text}"
    );
    assert!(
        text.contains("part  2 in app, 1 of them stayed\n      app\\b\\__pycache__: in use"),
        "{text}"
    );
    assert_eq!(c.code, 1);
}

#[test]
fn folders_that_cannot_be_looked_in() {
    let mut c = computer();
    for (name, why) in [("nothing", "no folder"), ("AppData\\Local", "application data")] {
        let path = format!("{}\\{name}", c.home);
        let text = c.run(&["scan", &path]);
        assert!(text.contains(why) && c.code == 1, "{text}");
    }
}
