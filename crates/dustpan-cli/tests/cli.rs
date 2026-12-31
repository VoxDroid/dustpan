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
    progress: bool,
    cancelled: bool,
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
        progress: false,
        cancelled: false,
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
                progress: self.progress,
                hands: &self.hands,
                cancel: &AtomicBool::new(self.cancelled),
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

#[test]
fn every_command_has_help() {
    let mut c = computer();
    for command in ["scan", "clean", "top", "rules", "why"] {
        for flag in ["-h", "--help", "--h"] {
            let text = c.run(&[command, flag]);
            assert!(text.starts_with(&format!("usage: dustpan {command}")), "{text}");
            assert_eq!(c.code, 0);
        }
    }
    assert!(c.run(&["--help"]).starts_with("usage: dustpan [-h]"));
}

#[test]
fn wrong_arguments_are_said() {
    let mut c = computer();
    for (args, said) in [
        (&["sweep"][..], "invalid choice: 'sweep'"),
        (&["--"], "unrecognized arguments: --"),
        (&["--what"], "unrecognized arguments: --what"),
        (&["scan", "-x"], "unrecognized arguments: -x"),
        (&["scan", "--permanent"], "unrecognized arguments: --permanent"),
        (&["rules", "more"], "unrecognized arguments: more"),
        (&["scan", "a", "--each", "b"], "unrecognized arguments: b"),
        (&["top", "a", "b"], "unrecognized arguments: b"),
        (&["why"], "arguments are required: path"),
        (
            &["scan", "--each=1"],
            "argument --each: ignored explicit argument '1'",
        ),
        (&["scan", "--help=1"], "argument -h/--help: ignored"),
        (&["scan", "--min"], "argument --min: expected one argument"),
        (
            &["scan", "--min", "--each"],
            "argument --min: expected one argument",
        ),
        (&["scan", "--min=lots"], "argument --min: not a size: 'lots'"),
        (&["scan", "--older", "-1"], "argument --older: not an age: '-1'"),
    ] {
        let text = c.run(args);
        assert!(text.contains(said), "{args:?}: {text}");
        assert_eq!(c.code, 2, "{args:?}");
    }
    // After `--` even what starts like an option is a folder.
    assert!(c.run(&["scan", "--", "--each"]).contains("There is no folder"));
    assert_eq!(c.code, 1);
}

#[test]
fn the_folder_being_read_is_shown() {
    let mut c = computer();
    c.progress = true;
    let text = c.run(&["scan"]);
    assert!(text.contains(&format!("\r{}\r", " ".repeat(76))), "{text}");
    let home = c.home.clone();
    assert!(c.run(&["top", &home]).contains("Everything of at least"));
}

#[test]
fn ctrl_c_stops_a_look() {
    let mut c = computer();
    c.cancelled = true;
    let home = c.home.clone();
    for args in [&["scan"][..], &["top", &home]] {
        let text = c.run(args);
        assert_eq!((c.code, text.trim()), (130, "Stopped."), "{args:?}");
    }
}

#[test]
fn several_folders_and_nothing_to_clean() {
    let mut c = computer();
    let (a, b) = (c.temp.folder("sam\\a"), c.temp.folder("sam\\b"));
    let text = c.run(&["scan", &a, &b]);
    assert!(text.starts_with("Nothing to clean."), "{text}");
    c.typed(&["clean", &a], &["1"]);
    assert_eq!(c.code, 0);
    assert!(c.gone().is_empty());
}

#[test]
fn only_the_first_of_many_failures_are_listed() {
    let mut c = computer();
    for i in 0..8 {
        c.write(&format!("p{i}\\__pycache__\\a.pyc"), 100 + i);
    }
    c.hands.refuse = vec!["__pycache__".into()];
    let text = c.typed(&["clean", "--min", "0"], &["2", "recycle 8"]);
    assert!(text.contains("left  "), "{text}");
    assert!(text.contains("and 3 more, see "), "{text}");
    assert_eq!(c.code, 1);
    c.hands.refuse = vec!["p0\\__pycache__".into()];
    let text = c.typed(&["clean", "--min", "0"], &["2", "recycle 8"]);
    assert!(text.contains(", 1 of them stayed"), "{text}");
}

#[test]
fn why_says_what_holds_a_folder_back() {
    let mut c = computer();
    let unknown = c.temp.folder("sam\\stuff");
    let outside = c.temp.folder("elsewhere\\thing");
    let door = format!("{}\\door", c.home);
    temp::junction(&c.temp.folder("elsewhere\\target"), &door);
    for (path, said) in [
        (c.home.clone(), "It stays:"),
        (unknown, "It stays: dustpan does not know what this is."),
        (outside, "It stays:"),
        (door, "It stays:"),
        (
            format!("{}\\AppData\\Local\\pip\\Cache", c.home),
            "pip empties it with: pip cache purge",
        ),
    ] {
        let text = c.run(&["why", &path]);
        assert!(text.contains(said), "{path}: {text}");
    }
}

#[test]
fn what_the_outside_looks_like() {
    let places = || Ok(Places::default());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut input = || None;
    let env = Env {
        places: &places,
        out: &mut out,
        err: &mut err,
        input: &mut input,
        console: false,
        progress: false,
        hands: &System,
        cancel: &AtomicBool::new(false),
    };
    assert_eq!(format!("{env:?}"), "Env { console: false, .. }");
}

/// The program itself, only with commands that change nothing.
#[test]
fn the_program() {
    let program = |args: &[&std::ffi::OsStr]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_dustpan"))
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap()
    };
    let version = program(&["--version".as_ref()]);
    assert_eq!(String::from_utf8_lossy(&version.stdout), "3.0.0\n");
    assert_eq!(program(&["sweep".as_ref()]).status.code(), Some(2));
    let odd = <std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&[0xD800]);
    let answer = program(&[&odd]);
    assert_eq!(answer.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&answer.stderr).contains("not valid text"));
}

/// Takes the right to list a folder of this test away, and gives it back.
struct Denied(String);

impl Denied {
    fn new(folder: String) -> Denied {
        icacls(&folder, &["/deny", "*S-1-1-0:(RD)"]);
        Denied(folder)
    }
}

impl Drop for Denied {
    fn drop(&mut self) {
        icacls(&self.0, &["/remove:d", "*S-1-1-0"]);
    }
}

fn icacls(folder: &str, what: &[&str]) {
    let done = std::process::Command::new("icacls")
        .arg(folder)
        .args(what)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
}

#[test]
fn top_says_when_folders_could_not_be_read() {
    let mut c = computer();
    c.write("closed\\x", 10);
    let denied = Denied::new(c.temp.path("sam\\closed"));
    let home = c.home.clone();
    let said = c.run(&["top", &home]);
    drop(denied);
    assert!(said.contains("1 folders could not be read"), "{said}");
}
