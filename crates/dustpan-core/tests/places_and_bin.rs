//! This computer's folders, and the real Recycle Bin when DUSTPAN_TEST_RECYCLE is set.

#[path = "common/temp.rs"]
mod temp;

use std::sync::atomic::AtomicBool;

use dustpan_core::recycle::{recycle, RecycleError};
use dustpan_core::{Guard, Places};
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
