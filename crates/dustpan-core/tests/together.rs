//! Many things as one entry in the bin. Everything here is in temporary folders, and
//! another folder there stands in for the Recycle Bin.

#[path = "common/temp.rs"]
mod temp;

use std::io;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use dustpan_core::recycle::{Hands, NotRecycled, RecycleError};
use dustpan_core::rules::by_key;
use dustpan_core::{Disk, Find, Measure, RealDisk, System, Together, paths};
use temp::{Temp, exists};

type Hook = Box<dyn Fn(&str, &str) -> io::Result<()> + Sync>;
type Bin = Box<dyn Fn(&str) -> Result<(), RecycleError> + Sync>;

struct Fake {
    bin: Bin,
    /// Set the flag from this call on (renames, new folders and the bin are counted).
    press: Option<u32>,
    calls: AtomicU32,
    folders: AtomicU32,
    /// The new folder that fails, counted from 1.
    full_at: u32,
    /// Asked before every new name: from, to.
    rename: Option<Hook>,
    cancel: AtomicBool,
}

impl Fake {
    fn new(bin: Bin) -> Fake {
        Fake {
            bin,
            press: None,
            calls: 0.into(),
            folders: 0.into(),
            full_at: 0,
            rename: None,
            cancel: false.into(),
        }
    }

    fn count(&self) {
        let call = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if self.press.is_some_and(|moment| call >= moment) {
            self.cancel.store(true, Ordering::SeqCst);
        }
    }
}

impl Hands for Fake {
    fn elevated(&self) -> bool {
        false
    }
    fn recycle(&self, path: &str, _: &AtomicBool) -> Result<String, RecycleError> {
        self.count();
        (self.bin)(path).map(|()| String::new())
    }
    fn exists(&self, path: &str) -> bool {
        System.exists(path)
    }
    fn create_folder(&self, path: &str) -> io::Result<()> {
        self.count();
        if self.folders.fetch_add(1, Ordering::SeqCst) + 1 == self.full_at {
            return Err(io::Error::other("no space left"));
        }
        System.create_folder(path)
    }
    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.count();
        if let Some(rename) = &self.rename {
            rename(from, to)?;
        }
        System.rename(from, to)
    }
    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        System.remove_empty_folder(path)
    }
    fn delete(&self, _: &str, _: bool) -> io::Result<()> {
        unreachable!("nothing here deletes")
    }
    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        System.everything(top)
    }
    fn is_busy(&self, path: &str) -> bool {
        System.is_busy(path)
    }
}

fn refuse(why: &str) -> Result<(), RecycleError> {
    Err(RecycleError::Not(NotRecycled(why.into())))
}

struct Setup {
    top: Temp,
    bin: Temp,
    finds: Vec<Find>,
}

fn setup() -> Setup {
    let (top, bin) = (Temp::new(), Temp::new());
    let finds = ["a", "b", "c"]
        .map(|name| {
            top.write(&format!("{name}\\file"), name.as_bytes());
            let path = top.path(name);
            let identity = RealDisk::new().identity(&path).unwrap();
            let rule = by_key("old-temp").unwrap();
            Find {
                rule,
                path,
                measure: Measure::default(),
                identity,
                evidence: Vec::new(),
            }
        })
        .to_vec();
    Setup { top, bin, finds }
}

/// Moves what comes into the folder that stands for the bin.
fn into(bin: &Temp) -> impl Fn(&str) -> Result<(), RecycleError> + Sync + 'static {
    let bin = bin.0.clone();
    move |path: &str| {
        let number = std::fs::read_dir(&bin).unwrap().count();
        std::fs::rename(path, format!("{bin}\\{number}")).unwrap();
        Ok(())
    }
}

impl Setup {
    fn go_with(&self, hands: &Fake, again: &dyn Fn(&Find) -> String) -> (Vec<String>, bool) {
        Together::new(&RealDisk::new(), hands, again, &|_| {}, &hands.cancel).clean(&self.finds)
    }

    fn go(&self, hands: &Fake) -> Vec<String> {
        self.go_with(hands, &|_| String::new()).0
    }

    fn plain(&self) -> Fake {
        Fake::new(Box::new(into(&self.bin)))
    }

    /// Is everything where it was, with nothing next to it?
    fn whole(&self) -> bool {
        self.top.names("") == ["a", "b", "c"] && ["a", "b", "c"].iter().all(|n| self.top.names(n) == ["file"])
    }
}

#[test]
fn all_go_as_one() {
    let s = setup();
    assert_eq!(s.go(&s.plain()), ["", "", ""]);
    assert_eq!(s.bin.names(""), ["0"]);
    assert_eq!(s.bin.names("0"), ["a", "b", "c"]);
    assert_eq!(s.top.names(""), Vec::<String>::new());
}

#[test]
fn what_is_in_use_stays() {
    use std::os::windows::fs::OpenOptionsExt;
    let s = setup();
    let open = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(s.top.path("b\\file"))
        .unwrap();
    let answers = s.go(&s.plain());
    drop(open);
    assert_eq!(
        answers.iter().map(|a| !a.is_empty()).collect::<Vec<_>>(),
        [false, true, false]
    );
    assert_eq!(s.top.names(""), ["b"]);
}

#[test]
fn a_running_program_does_not_hold_up_the_rest() {
    let s = setup();
    let program = s.top.path("c\\waiting.exe");
    let system = std::env::var("SystemRoot").unwrap();
    std::fs::copy(format!("{system}\\System32\\more.com"), &program).unwrap();
    let mut running = std::process::Command::new(&program)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let answers = s.go(&s.plain());
    drop(running.stdin.take());
    running.wait().unwrap();
    assert_eq!(
        answers.iter().map(|a| !a.is_empty()).collect::<Vec<_>>(),
        [false, false, true]
    );
}

#[test]
fn each_is_looked_at_right_before_it_moves() {
    let s = setup();
    let top = s.top.0.clone();
    let turn = move |find: &Find| {
        let first = ["a", "b", "c"]
            .into_iter()
            .find(|n| exists(&format!("{top}\\{n}")))
            .unwrap();
        if paths::name(&find.path) == first {
            String::new()
        } else {
            "not its turn".into()
        }
    };
    assert_eq!(s.go_with(&s.plain(), &turn).0, ["", "", ""]);
    let s = setup();
    let no = |find: &Find| {
        if find.path.ends_with('b') {
            "no".into()
        } else {
            String::new()
        }
    };
    assert_eq!(s.go_with(&s.plain(), &no).0, ["", "no", ""]);
}

#[test]
fn something_else_in_its_place() {
    let s = setup();
    std::fs::rename(s.top.path("b"), s.bin.path("b")).unwrap();
    s.top.folder("b");
    assert!(s.go(&s.plain())[1].contains("taken its place"));
    assert_eq!(s.top.names(""), ["b"]);
}

#[test]
fn a_stranger_that_cannot_leave_the_box_does_not_go_to_the_bin() {
    let mut setup = setup();
    // Not what was looked at, and the way back is closed.
    setup.finds[1].identity = setup.finds[0].identity;
    let mut fake = setup.plain();
    fake.rename = Some(Box::new(|from, _| {
        let folder = paths::parent(from);
        let number = paths::name(&folder).strip_prefix("dustpan");
        if paths::name(from) == "b" && number.is_some_and(|rest| rest.parse::<u64>().is_ok()) {
            return Err(io::Error::other("no"));
        }
        Ok(())
    }));
    let answers = setup.go(&fake);
    assert_eq!((answers[0].as_str(), answers[2].as_str()), ("", ""));
    let Some((_, now)) = answers[1].split_once("it is now ") else {
        panic!("{answers:?}")
    };
    assert!(exists(&format!("{now}\\file")), "{now}");
    assert_eq!(std::fs::read_dir(&setup.bin.0).unwrap().count(), 1);
    assert!(!exists(&setup.top.path("a")) && !exists(&setup.top.path("c")));
}

#[test]
fn a_name_that_is_never_free_ends_it() {
    struct Full(Fake);
    impl Hands for Full {
        fn elevated(&self) -> bool {
            false
        }
        fn recycle(&self, _: &str, _: &AtomicBool) -> Result<String, RecycleError> {
            unreachable!("there is no box")
        }
        fn exists(&self, _: &str) -> bool {
            true
        }
        fn create_folder(&self, path: &str) -> io::Result<()> {
            self.0.create_folder(path)
        }
        fn rename(&self, from: &str, to: &str) -> io::Result<()> {
            self.0.rename(from, to)
        }
        fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
            self.0.remove_empty_folder(path)
        }
        fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
            self.0.delete(path, folder)
        }
        fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
            self.0.everything(top)
        }
        fn is_busy(&self, path: &str) -> bool {
            self.0.is_busy(path)
        }
    }
    let setup = setup();
    let hands = Full(setup.plain());
    let (answers, stopped) = Together::new(
        &RealDisk::new(),
        &hands,
        &|_| String::new(),
        &|_| (),
        &AtomicBool::new(false),
    )
    .clean(&setup.finds);
    assert!(
        answers.iter().all(|why| why.contains("no free name")),
        "{answers:?}"
    );
    assert!(!stopped && setup.whole());
}

#[test]
fn everything_goes_back_when_the_bin_says_no() {
    let s = setup();
    assert_eq!(s.go(&Fake::new(Box::new(|_| refuse("too big")))), ["too big"; 3]);
    assert!(s.whole());
}

#[test]
fn one_that_the_bin_refuses_does_not_keep_the_others() {
    let s = setup();
    let bin = into(&s.bin);
    let picky = move |path: &str| {
        if exists(&format!("{path}\\b")) {
            refuse("not b")
        } else {
            bin(path)
        }
    };
    assert_eq!(s.go(&Fake::new(Box::new(picky))), ["", "not b", ""]);
    assert_eq!(s.top.names(""), ["b"]);
}

#[test]
fn paths_that_are_too_long_for_the_bin() {
    let s = setup();
    let long = format!("{}\\{}\\{}", s.top.path("a"), "x".repeat(100), "y".repeat(100));
    std::fs::create_dir_all(paths::wide(&long)).unwrap();
    assert!(s.go(&s.plain())[0].contains("too long"));
    assert_eq!(s.top.names(""), ["a"]);
}

#[test]
fn a_stop_at_any_moment_leaves_everything() {
    for moment in 1..8 {
        let s = setup();
        let mut hands = Fake::new(Box::new(|_| refuse("no")));
        hands.press = Some(moment);
        let (_, stopped) = s.go_with(&hands, &|_| String::new());
        assert!(stopped || hands.calls.load(Ordering::SeqCst) < moment, "{moment}");
        assert!(s.whole(), "{moment}");
    }
}

#[test]
fn a_stop_when_the_bin_has_them_already() {
    let s = setup();
    let bin = into(&s.bin);
    let late = move |path: &str| {
        bin(path)?;
        Err(RecycleError::Stopped)
    };
    let (answers, stopped) = s.go_with(&Fake::new(Box::new(late)), &|_| String::new());
    assert_eq!(answers, ["", "", ""]);
    assert!(stopped);
}

#[test]
fn what_cannot_go_back_is_named() {
    let s = setup();
    let top = s.top.0.clone();
    let no = move |_: &str| {
        let _ = std::fs::create_dir(format!("{top}\\a"));
        refuse("no")
    };
    let answers = s.go(&Fake::new(Box::new(no)));
    let now = answers[0].split("it is now ").nth(1).unwrap();
    assert!(exists(&format!("{now}\\file")));
    assert_eq!(answers[1..], ["no", "no"]);
}

#[test]
fn gone_but_not_in_the_bin_is_not_called_done() {
    let s = setup();
    let lost = |path: &str| {
        std::fs::remove_dir_all(path).unwrap();
        refuse("it is gone")
    };
    assert_eq!(s.go(&Fake::new(Box::new(lost))), ["it is gone"; 3]);
}

#[test]
fn a_panic_leaves_nothing_behind() {
    let s = setup();
    let hands = s.plain();
    let worse = |path: &str| assert!(!path.ends_with('c'), "broken");
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Together::new(
            &RealDisk::new(),
            &hands,
            &|_| String::new(),
            &worse,
            &hands.cancel,
        )
        .clean(&s.finds)
    }));
    assert!(outcome.is_err());
    assert!(s.whole());
}

#[test]
fn a_full_disk_after_the_first_half() {
    let s = setup();
    let bin = into(&s.bin);
    let picky = move |path: &str| {
        if std::fs::read_dir(path).unwrap().count() > 2 {
            refuse("too many")
        } else {
            bin(path)
        }
    };
    let mut hands = Fake::new(Box::new(picky));
    hands.full_at = 3;
    assert_eq!(s.go(&hands), ["", "too many", "too many"]);
    assert_eq!(s.top.names(""), ["b", "c"]);
}

/// Answers like the real disk, but cannot say which thing is in the box.
struct Blind;

impl Disk for Blind {
    fn list(&self, folder: &str) -> io::Result<Vec<dustpan_core::Entry>> {
        RealDisk::new().list(folder)
    }
    fn look(&self, path: &str) -> io::Result<Option<dustpan_core::Entry>> {
        RealDisk::new().look(path)
    }
    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>> {
        RealDisk::new().read(path, limit)
    }
    fn identity(&self, _: &str) -> io::Result<dustpan_core::Identity> {
        Err(io::Error::other("no"))
    }
    fn is_local(&self, path: &str) -> bool {
        RealDisk::new().is_local(path)
    }
    fn real(&self, path: &str) -> io::Result<String> {
        RealDisk::new().real(path)
    }
}

#[test]
fn what_cannot_be_read_in_the_box_comes_out_again() {
    let s = setup();
    let hands = s.plain();
    let together = Together::new(&Blind, &hands, &|_| String::new(), &|_| {}, &hands.cancel);
    assert!(format!("{together:?}").starts_with("Together"));
    let (answers, _) = together.clean(&s.finds);
    assert_eq!(answers, ["it cannot be read"; 3]);
    assert!(s.whole());
}

#[test]
fn no_room_for_a_second_box_leaves_everything() {
    let s = setup();
    let mut hands = Fake::new(Box::new(|_| refuse("no")));
    hands.full_at = 2;
    assert_eq!(s.go(&hands), ["no"; 3]);
    assert!(s.whole());
}

/// The box cannot be taken away: everything is back anyway, and the panic gets out
/// instead of being tried for ever.
#[test]
fn a_panic_while_the_box_is_emptied_does_not_go_round_for_ever() {
    struct Stuck(Fake);
    impl Hands for Stuck {
        fn elevated(&self) -> bool {
            false
        }
        fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
            self.0.recycle(path, cancel)
        }
        fn exists(&self, path: &str) -> bool {
            self.0.exists(path)
        }
        fn create_folder(&self, path: &str) -> io::Result<()> {
            self.0.create_folder(path)
        }
        fn rename(&self, from: &str, to: &str) -> io::Result<()> {
            self.0.rename(from, to)
        }
        fn remove_empty_folder(&self, _: &str) -> io::Result<()> {
            panic!("the box is stuck")
        }
        fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
            self.0.delete(path, folder)
        }
        fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
            self.0.everything(top)
        }
        fn is_busy(&self, path: &str) -> bool {
            self.0.is_busy(path)
        }
    }
    let s = setup();
    let hands = Stuck(Fake::new(Box::new(|_| refuse("no"))));
    let never = AtomicBool::new(false);
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Together::new(&RealDisk::new(), &hands, &|_| String::new(), &|_| {}, &never).clean(&s.finds)
    }));
    assert!(ended.is_err());
    assert_eq!(s.top.names("a"), ["file"]);
    assert!(exists(&s.top.path("c\\file")));
}
