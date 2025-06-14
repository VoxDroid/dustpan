//! This computer's folders, and the real Recycle Bin when DUSTPAN_TEST_RECYCLE is set.

#[path = "common/temp.rs"]
mod temp;

use std::sync::atomic::AtomicBool;

use dustpan_core::recycle::Hands;
use dustpan_core::recycle::{recycle, RecycleError};
use dustpan_core::rules::by_key;
use dustpan_core::{Disk, Find, Guard, Measure, Places, RealDisk, System, Together};
use temp::{exists, junction, Temp};

#[test]
fn this_computer() {
    let here = Places::from_system().unwrap();
    assert!(std::path::Path::new(&here.profile).is_dir());
    assert!(std::path::Path::new(&here.local).is_dir());
    let guard = Guard::new(here.clone());
    let kept = here.keep.iter().map(|(_, path)| path);
    for path in kept.chain(&here.system).chain(&here.data).chain([&here.profile]) {
        // No path in the message: the test output should not name folders of this computer.
        assert!(guard.refuse(path, None, false).is_some());
    }
}

fn real_bin() -> bool {
    let wanted = std::env::var_os("DUSTPAN_TEST_RECYCLE").is_some_and(|v| !v.is_empty());
    if !wanted {
        eprintln!("skipped: DUSTPAN_TEST_RECYCLE is not set");
    }
    wanted
}

/// Delete the note the bin keeps next to an item we have taken out of it again.
fn forget(there: &str) {
    let folder = dustpan_core::paths::parent(there);
    let name = dustpan_core::paths::name(there).replacen("$R", "$I", 1);
    std::fs::remove_file(format!("{folder}\\{name}")).unwrap();
}

#[test]
fn there_and_away_again() {
    if !real_bin() {
        return;
    }
    let top = Temp::new();
    top.folder("dustpan-test\\sub");
    top.write("stays\\file", b"");
    junction(&top.path("stays"), &top.path("dustpan-test\\door"));
    let there = recycle(&top.path("dustpan-test"), &AtomicBool::new(false)).unwrap();
    assert_eq!(top.names(""), ["stays"]);
    assert!(there.to_lowercase().contains("$recycle.bin"));
    assert!(std::path::Path::new(&format!("{there}\\sub")).is_dir());
    // Take only this one thing out of the bin again.
    std::fs::remove_dir(format!("{there}\\door")).unwrap();
    std::fs::remove_dir(format!("{there}\\sub")).unwrap();
    std::fs::remove_dir(&there).unwrap();
    forget(&there);
    assert_eq!(top.names("stays"), ["file"]);
}

#[test]
fn in_use() {
    use std::os::windows::fs::OpenOptionsExt;
    if !real_bin() {
        return;
    }
    let top = Temp::new();
    let file = top.write("dustpan-test\\file", b"");
    let open = std::fs::OpenOptions::new()
        .write(true)
        .share_mode(3)
        .open(file)
        .unwrap();
    let answer = recycle(&top.path("dustpan-test"), &AtomicBool::new(false));
    drop(open);
    assert!(matches!(answer, Err(RecycleError::Not(_))), "{answer:?}");
    assert_eq!(top.names("dustpan-test"), ["file"]);
}

#[test]
fn a_page_and_its_files_are_two_things() {
    if !real_bin() {
        return;
    }
    let top = Temp::new();
    top.write("page_files\\x", b"");
    top.write("page.htm", b"");
    let there = recycle(&top.path("page.htm"), &AtomicBool::new(false)).unwrap();
    assert_eq!(top.names(""), ["page_files"]);
    assert!(exists(&there));
    std::fs::remove_file(&there).unwrap();
    forget(&there);
}

/// The real hands, noting where things went in the bin.
#[derive(Default)]
struct Noting(std::sync::Mutex<Vec<String>>);

impl Hands for Noting {
    fn elevated(&self) -> bool {
        false
    }
    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
        let there = System.recycle(path, cancel)?;
        self.0.lock().unwrap().push(there.clone());
        Ok(there)
    }
    fn exists(&self, path: &str) -> bool {
        System.exists(path)
    }
    fn create_folder(&self, path: &str) -> std::io::Result<()> {
        System.create_folder(path)
    }
    fn rename(&self, from: &str, to: &str) -> std::io::Result<()> {
        System.rename(from, to)
    }
    fn remove_empty_folder(&self, path: &str) -> std::io::Result<()> {
        System.remove_empty_folder(path)
    }
    fn delete(&self, _: &str, _: bool) -> std::io::Result<()> {
        unreachable!("nothing here deletes")
    }
    fn everything(&self, top: &str) -> std::io::Result<Vec<(String, bool)>> {
        System.everything(top)
    }
    fn is_busy(&self, path: &str) -> bool {
        System.is_busy(path)
    }
}

#[test]
fn many_as_one_entry_in_the_real_bin() {
    if !real_bin() {
        return;
    }
    let top = Temp::new();
    let finds: Vec<Find> = (0..12)
        .map(|n| {
            top.write(&format!("dustpan-test{n}\\file"), b"x");
            let path = top.path(&format!("dustpan-test{n}"));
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
        .collect();
    let (hands, cancel) = (Noting::default(), AtomicBool::new(false));
    let (answers, stopped) =
        Together::new(&RealDisk::new(), &hands, &|_| String::new(), &|_| {}, &cancel).clean(&finds);
    assert!(!stopped && answers.iter().all(String::is_empty), "{answers:?}");
    assert_eq!(top.names(""), Vec::<String>::new());
    let went = hands.0.lock().unwrap().clone();
    assert_eq!(went.len(), 1);
    let there = &went[0];
    for n in 0..12 {
        std::fs::remove_file(format!("{there}\\dustpan-test{n}\\file")).unwrap();
        std::fs::remove_dir(format!("{there}\\dustpan-test{n}")).unwrap();
    }
    std::fs::remove_dir(there).unwrap();
    forget(there);
}
