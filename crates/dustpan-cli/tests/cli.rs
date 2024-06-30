//! The command line, on a small computer inside a temporary folder.

#[path = "common/temp.rs"]
mod temp;

use dustpan_cli::{run, Env};
use dustpan_core::Places;
use temp::{exists, Temp};

struct Computer {
    _temp: Temp,
    home: String,
    target: String,
    code: u8,
}

fn computer() -> Computer {
    let temp = Temp::new();
    temp.write("sam\\app\\Cargo.toml", b"x");
    temp.write("sam\\app\\target\\.rustc_info.json", &vec![b'x'; 20_000_000]);
    let home = temp.path("sam");
    let target = format!("{home}\\app\\target");
    Computer {
        _temp: temp,
        home,
        target,
        code: 0,
    }
}

impl Computer {
    /// Run a command; returns both outputs together.
    fn run(&mut self, args: &[&str]) -> String {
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
        self.code = run(
            &words,
            Env {
                places: &places,
                out: &mut out,
                err: &mut err,
            },
        );
        String::from_utf8(out).unwrap() + &String::from_utf8(err).unwrap()
    }
}

#[test]
fn scan() {
    let mut c = computer();
    let home = c.home.clone();
    let text = c.run(&["scan", &home]);
    assert!(text.contains("app\\target"), "{text}");
    assert!(exists(&c.target));
}

#[test]
fn help_and_rules() {
    let mut c = computer();
    assert!(c.run(&[]).contains("scan"));
    assert!(c.run(&["rules"]).contains("Rust build"));
}

#[test]
fn why() {
    let mut c = computer();
    let (home, target) = (c.home.clone(), c.target.clone());
    assert!(c.run(&["why", &target]).contains("may go: Rust build"));
    std::fs::remove_file(format!("{home}\\app\\Cargo.toml")).unwrap();
    assert!(c.run(&["why", &target]).contains("stays: no Cargo.toml"));
    assert!(c.run(&["why", &format!("{home}\\app")]).contains("does not know"));
    assert!(c
        .run(&["why", &format!("{home}\\AppData\\Local\\x")])
        .contains("application data"));
    assert!(c
        .run(&["why", &format!("{home}\\nothing\\here")])
        .contains("There is nothing"));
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
