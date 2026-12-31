//! What happens when Windows says no half-way: a made-up disk that fails where told to.
//! Nothing here is on a real disk.

mod common;

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::{NOW, examiner, small};
use dustpan_core::recycle::{Hands, NotRecycled, RecycleError};
use dustpan_core::rules::by_key;
use dustpan_core::{
    Answer, Cleaner, Disk, Entry, Examiner, Find, Guard, History, Identity, MemoryDisk, MemoryLog, Places,
    biggest, report, scan_homes,
};

/// What goes wrong at one kind of call.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    Fail,
    /// The thing is not there any more.
    Vanish,
    /// The stop flag is set, and the call goes through.
    Press,
}

struct Faulty {
    disk: MemoryDisk,
    /// The call, the end of the path, and what happens then.
    faults: Mutex<Vec<(&'static str, String, Fault)>>,
    pressed: AtomicBool,
}

impl Faulty {
    fn new(disk: MemoryDisk) -> Arc<Faulty> {
        Arc::new(Faulty {
            disk,
            faults: Mutex::default(),
            pressed: AtomicBool::new(false),
        })
    }

    fn on(&self, call: &'static str, end: &str, fault: Fault) {
        self.faults
            .lock()
            .unwrap()
            .push((call, end.to_lowercase(), fault));
    }

    fn at(&self, call: &str, path: &str) -> Option<Fault> {
        let path = path.to_lowercase();
        let faults = self.faults.lock().unwrap();
        let fault = faults
            .iter()
            .find(|(c, end, _)| *c == call && path.ends_with(end.as_str()))
            .map(|(_, _, fault)| *fault);
        if fault == Some(Fault::Press) {
            self.pressed.store(true, Ordering::SeqCst);
        }
        fault
    }

    fn check(&self, call: &str, path: &str) -> io::Result<()> {
        match self.at(call, path) {
            Some(Fault::Fail) => Err(io::Error::other("the disk says no")),
            Some(Fault::Vanish) => Err(io::ErrorKind::NotFound.into()),
            _ => Ok(()),
        }
    }
}

impl Disk for Faulty {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        self.check("list", folder)?;
        self.disk.list(folder)
    }
    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        if self.at("look", path) == Some(Fault::Vanish) {
            return Ok(None);
        }
        self.check("look", path)?;
        self.disk.look(path)
    }
    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>> {
        self.check("read", path)?;
        self.disk.read(path, limit)
    }
    fn identity(&self, path: &str) -> io::Result<Identity> {
        self.check("identity", path)?;
        self.disk.identity(path)
    }
    fn is_local(&self, path: &str) -> bool {
        self.disk.is_local(path)
    }
    fn real(&self, path: &str) -> io::Result<String> {
        self.disk.real(path)
    }
}

impl Hands for Faulty {
    fn elevated(&self) -> bool {
        false
    }
    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
        match self.at("recycle", path) {
            Some(Fault::Fail) => Err(RecycleError::Not(NotRecycled("the bin says no".into()))),
            Some(Fault::Press) => Err(RecycleError::Stopped),
            _ => self.disk.recycle(path, cancel),
        }
    }
    fn exists(&self, path: &str) -> bool {
        self.disk.exists(path)
    }
    fn create_folder(&self, path: &str) -> io::Result<()> {
        self.check("create", path)?;
        self.disk.create_folder(path)
    }
    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.check("rename", from)?;
        self.disk.rename(from, to)
    }
    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        self.check("remove", path)?;
        self.disk.remove_empty_folder(path)
    }
    fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
        self.check("delete", path)?;
        self.disk.delete(path, folder)
    }
    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        self.check("everything", top)?;
        self.disk.everything(top)
    }
    fn is_busy(&self, _: &str) -> bool {
        false
    }
}

struct FullLog;

impl History for FullLog {
    fn add(&self, _: &str, _: &[&Find], _: &str) -> io::Result<()> {
        Err(io::Error::other("no space for the history"))
    }
}

const TARGET: &str = "D:\\w\\a\\target";

fn rust() -> Arc<Faulty> {
    Faulty::new(small(&[
        "D:\\w\\a\\Cargo.toml",
        "D:\\w\\a\\target\\.rustc_info.json",
        "D:\\w\\a\\target\\debug\\a.exe",
    ]))
}

fn answer(disk: &Arc<Faulty>) -> Answer {
    examiner(disk.clone()).examine(by_key("rust-target").unwrap(), TARGET)
}

fn found(answer: Answer) -> Find {
    match answer {
        Answer::Find(find) => find,
        Answer::Left(left) => panic!("{}: {}", left.path, left.why),
    }
}

fn why(answer: Answer) -> String {
    match answer {
        Answer::Left(left) => left.why,
        Answer::Find(find) => panic!("{} was found", find.path),
    }
}

#[test]
fn what_cannot_be_looked_at_is_left() {
    let disk = rust();
    disk.on("look", "a\\target", Fault::Vanish);
    assert!(!why(answer(&disk)).is_empty());

    let disk = rust();
    disk.on("list", "a\\target\\debug", Fault::Fail);
    assert!(!why(answer(&disk)).is_empty());

    let disk = rust();
    disk.disk.git_index("D:\\w", &["a\\other"]);
    disk.on("read", ".git\\index", Fault::Fail);
    let said = why(answer(&disk));
    assert!(said.contains("the disk says no"), "{said}");
}

#[test]
fn a_rule_without_its_place_finds_nothing() {
    let nowhere = Examiner::new(rust(), Guard::new(Places::default()), NOW);
    let answer = nowhere.examine(by_key("old-temp").unwrap(), TARGET);
    assert_eq!(why(answer), "not where the rule says");
}

#[test]
fn nothing_to_clean_is_not_an_error() {
    let disk = rust();
    let examiner = examiner(disk.clone());
    let log = MemoryLog::default();
    let cleaner = Cleaner::new(&examiner, &log, &*disk);
    let done = cleaner.clean(&[], false, &|_| {}, &AtomicBool::new(false));
    assert!(done.unwrap().is_empty());
}

#[test]
fn a_stop_while_it_is_looked_at_again_leaves_it() {
    let disk = rust();
    let find = found(answer(&disk));
    disk.on("list", "a\\target\\debug", Fault::Press);
    let examiner = examiner(disk.clone());
    let log = MemoryLog::default();
    let cleaner = Cleaner::new(&examiner, &log, &*disk);
    let stopped = cleaner.clean(&[find], false, &|_| {}, &disk.pressed);
    assert!(stopped.unwrap_err().outcomes.is_empty());
    assert!(disk.exists(TARGET));
}

#[test]
fn without_a_history_nothing_goes() {
    for permanent in [false, true] {
        let disk = rust();
        let find = found(answer(&disk));
        let examiner = examiner(disk.clone());
        let cleaner = Cleaner::new(&examiner, &FullLog, &*disk);
        let outcomes = cleaner
            .clean(&[find], permanent, &|_| {}, &AtomicBool::new(false))
            .unwrap();
        assert!(!outcomes[0].done && !outcomes[0].moved, "{}", outcomes[0].text);
        assert!(outcomes[0].text.contains("no space"));
        assert!(disk.exists(TARGET));
    }
}

#[test]
fn what_stayed_and_cannot_be_read_is_not_said_to_have_moved() {
    let disk = rust();
    let find = found(answer(&disk));
    disk.on("recycle", "a\\target", Fault::Fail);
    let examiner = examiner(disk.clone());
    let log = MemoryLog::default();
    let cleaner = Cleaner::new(&examiner, &log, &*disk);
    // It can be looked at once more, but not asked which one it is.
    let outcomes = cleaner
        .clean(
            std::slice::from_ref(&find),
            false,
            &|_| disk.on("identity", "a\\target", Fault::Fail),
            &AtomicBool::new(false),
        )
        .unwrap();
    assert!(!outcomes[0].done);
}

const TEMP: &str = "C:\\Users\\sam\\AppData\\Local\\Temp";

/// Enough old temp files that they go as one.
fn temps() -> (Arc<Faulty>, Vec<Find>) {
    let paths: Vec<String> = (0..12).map(|n| format!("{TEMP}\\old{n:02}")).collect();
    let disk = Faulty::new(small(&paths));
    let examiner = examiner(disk.clone());
    let rule = by_key("old-temp").unwrap();
    let finds = paths
        .iter()
        .map(|path| found(examiner.examine(rule, path)))
        .collect();
    (disk, finds)
}

#[test]
fn things_that_go_as_one_need_the_history_too() {
    let (disk, finds) = temps();
    let examiner = examiner(disk.clone());
    let cleaner = Cleaner::new(&examiner, &FullLog, &*disk);
    let outcomes = cleaner
        .clean(&finds, false, &|_| {}, &AtomicBool::new(false))
        .unwrap();
    assert!(outcomes.iter().all(|o| !o.done && o.text.contains("no space")));
    assert!(finds.iter().all(|f| disk.exists(&f.path)));
}

#[test]
fn what_cannot_go_back_after_a_stop_is_told() {
    let (disk, finds) = temps();
    disk.on("recycle", "", Fault::Press);
    // The way out of the box is closed.
    for n in 0..12 {
        disk.on("rename", &format!("0\\old{n:02}"), Fault::Fail);
    }
    let examiner = examiner(disk.clone());
    let log = MemoryLog::default();
    let cleaner = Cleaner::new(&examiner, &log, &*disk);
    let stopped = cleaner
        .clean(&finds, false, &|_| {}, &AtomicBool::new(false))
        .unwrap_err();
    assert!(
        stopped.message.starts_with("12 things could not go back: "),
        "{}",
        stopped.message
    );
    assert!(stopped.outcomes.iter().all(|o| o.moved && !o.done));
}

#[test]
fn a_folder_that_cannot_be_listed_is_passed_over_by_the_search_of_homes() {
    let (disk, _) = temps();
    disk.on("list", "Local\\Temp", Fault::Fail);
    let never = AtomicBool::new(false);
    let answers = scan_homes(&examiner(disk.clone()), &|_| {}, &never).unwrap();
    assert!(answers.iter().all(|a| !matches!(a, Answer::Find(_))));
}

#[test]
fn a_stop_while_measuring_folders_ends_it() {
    let disk = rust();
    disk.on("list", "w\\a", Fault::Press);
    let tree = biggest::tree(&*disk, "D:\\w", &|_| {}, &disk.pressed);
    assert!(matches!(tree, Err(biggest::TreeError::Cancelled)));
}

#[test]
fn what_is_asked_of_a_folder_that_is_not_there_is_empty() {
    let disk = Faulty::new(small(&["D:\\t\\deep\\er\\big", "D:\\t\\deep\\small"]));
    let never = AtomicBool::new(false);
    let tree = biggest::tree(&*disk, "D:\\t", &|_| {}, &never).unwrap();
    assert!(tree.lines(u32::MAX, 1).is_empty());
    assert!(!tree.lines(biggest::Tree::ROOT, 1).is_empty());
}

#[test]
fn a_table_without_numbers() {
    let find = found(answer(&rust()));
    let rows = report::rows(vec![find], false);
    let table = report::table(&rows, NOW, "D:\\w", false);
    assert!(table.iter().any(|line| line.contains("a")));
}

/// The made-up disk has to refuse what a real one refuses, or tests on it prove nothing.
#[test]
fn the_made_up_disk_refuses_what_a_real_one_would() {
    use io::ErrorKind::{AlreadyExists, DirectoryNotEmpty, NotFound};
    let disk = small(&["D:\\m\\folder\\file", "D:\\m\\other"]);
    let go = AtomicBool::new(false);
    let stop = AtomicBool::new(true);
    assert!(matches!(
        disk.recycle("D:\\m\\other", &stop),
        Err(RecycleError::Stopped)
    ));
    assert!(matches!(
        disk.recycle("D:\\m\\none", &go),
        Err(RecycleError::Not(_))
    ));
    let kind = |result: io::Result<()>| result.unwrap_err().kind();
    assert_eq!(kind(disk.create_folder("D:\\m\\folder")), AlreadyExists);
    assert_eq!(kind(disk.rename("D:\\m\\none", "D:\\m\\new")), NotFound);
    assert_eq!(kind(disk.rename("D:\\m\\other", "D:\\m\\folder")), AlreadyExists);
    assert_eq!(kind(disk.rename("D:\\m\\other", "D:\\no\\new")), AlreadyExists);
    assert_eq!(kind(disk.remove_empty_folder("D:\\m\\folder")), DirectoryNotEmpty);
    assert_eq!(kind(disk.remove_empty_folder("D:\\m\\none")), NotFound);
    assert_eq!(kind(disk.delete("D:\\m\\none", false)), NotFound);
    assert!(disk.everything("D:\\m\\none").is_err());
    assert!(disk.list("D:\\m\\none").is_err());
    assert!(disk.read("D:\\m\\none", 1).is_err());
    assert!(disk.identity("D:\\m\\none").is_err());
    assert!(disk.look("D:\\m\\none").unwrap().is_none());
    assert!(disk.exists("D:\\m\\other"));
}
