//! What is said and written down, and the odd spellings of paths.

#[path = "common/temp.rs"]
mod temp;

use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use dustpan_core::examine::now;
use dustpan_core::rules::{Look, by_key};
use dustpan_core::{
    Answer, Cancelled, Cleaner, Examiner, Guard, History, Log, MemoryDisk, MemoryLog, NoPlaces, Places,
    System, advice, biggest, gitindex, paths, report, strerror,
};
use temp::Temp;

#[test]
fn errors_say_what_windows_says() {
    let denied = io::Error::from_raw_os_error(5);
    let text = strerror(&denied);
    assert!(!text.contains("os error") && !text.ends_with('.'), "{text}");
    assert_eq!(strerror(&io::Error::other("plain")), "plain");
    assert_eq!(gitindex::Error::from(denied).to_string(), text);
    assert_eq!(gitindex::Error::Unreadable("odd".into()).to_string(), "odd");
    assert_eq!(Cancelled.to_string(), "stopped");
    assert_eq!(biggest::TreeError::Cancelled.to_string(), "stopped");
    assert_eq!(
        biggest::TreeError::Io(io::Error::other("plain")).to_string(),
        "plain"
    );
    assert_eq!(
        NoPlaces("home".into()).to_string(),
        "Windows does not say where these are: home"
    );
}

#[test]
fn things_can_be_shown_to_a_programmer() {
    let disk = Arc::new(MemoryDisk::new(now()));
    let examiner = Examiner::new(disk.clone(), Guard::new(Places::default()), 5.0);
    assert!(format!("{examiner:?}").contains("now: 5"));
    let log = MemoryLog::default();
    let cleaner = Cleaner::new(&examiner, &log, &System);
    assert!(format!("{cleaner:?}").starts_with("Cleaner"));
    let real = Cleaner::real(&examiner, &log);
    let none = real.clean(&[], false, &|_| {}, &AtomicBool::new(true));
    assert_eq!(none.unwrap_err().to_string(), "");
    assert!(format!("{:?}", Look::new(&*disk, "D:\\p")).contains("D:\\\\p"));
}

#[test]
fn a_row_of_the_report_as_data() {
    let disk = MemoryDisk::new(now());
    disk.file("D:\\w\\a\\Cargo.toml", 1);
    disk.file("D:\\w\\a\\target\\.rustc_info.json", 10);
    let examiner = Examiner::new(Arc::new(disk), Guard::new(Places::default()), now());
    let answer = examiner.examine(by_key("rust-target").unwrap(), "D:\\w\\a\\target");
    let Answer::Find(find) = answer else {
        panic!("{answer:?}");
    };
    let rows = report::rows(vec![find], false);
    let data = serde_json::to_value(&rows[0]).unwrap();
    assert_eq!(data["size"], 10);
    assert_eq!(data["rule"]["key"], "rust-target");
    assert_eq!(data["finds"].as_array().unwrap().len(), 1);

    let temp = Temp::new();
    let history = Log::new(&temp.0);
    let note = "a\"b\\c\nd\re\tf\u{8}g\u{c}h";
    history.add("recycle", &[&rows[0].finds[0]], note).unwrap();
    let written = std::fs::read_to_string(&history.path).unwrap();
    let line: serde_json::Value = serde_json::from_str(written.trim_end()).unwrap();
    assert_eq!(line["note"], note);
}

#[test]
fn caches_that_are_there_and_that_are_not() {
    let places = Places {
        profile: "D:\\u".into(),
        local: "D:\\u\\l".into(),
        ..Places::default()
    };
    let disk = MemoryDisk::new(now());
    disk.folder("D:\\u\\l\\pip\\Cache");
    disk.file("D:\\u\\l\\go-build", 3);
    disk.link("D:\\u\\go\\pkg\\mod");
    let found = advice::present(&disk, &places).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0.title, "pip");
}

#[test]
fn odd_spellings_of_paths() {
    for (from, to) in [
        ("/a/./b", "\\a\\b"),
        ("c:/a/../b", "C:\\b"),
        ("c:x\\..", "C:"),
        ("..\\a\\..\\..", "..\\.."),
        ("\\..\\a", "\\a"),
        (".", "."),
        ("\\\\server", "\\\\server"),
        ("\\\\server\\share", "\\\\server\\share"),
        ("\\\\server\\share\\x\\..\\y", "\\\\server\\share\\y"),
        ("\\\\?\\UNC\\server\\share\\a\\.", "\\\\?\\UNC\\server\\share\\a"),
    ] {
        assert_eq!(paths::tidy(from), to, "{from}");
    }
    for (folder, name, whole) in [
        ("C:\\a", "\\b", "C:\\b"),
        ("C:\\a", "D:\\b", "D:\\b"),
        ("C:\\a", "d:b", "d:b"),
        ("C:\\a", "c:b", "c:\\a\\b"),
        ("a", "\\b", "\\b"),
        ("C:", "b", "C:b"),
        ("\\\\server\\share", "b", "\\\\server\\share\\b"),
    ] {
        assert_eq!(paths::join(folder, name), whole, "{folder} + {name}");
    }
    assert_eq!(paths::wide("\\\\server\\share"), "\\\\server\\share");
    assert_eq!(paths::narrow(&paths::wide("C:\\a")), "C:\\a");
}

#[test]
fn the_process_can_be_told_about_itself() {
    dustpan_core::show_cloud_files();
    dustpan_core::on_ctrl_c(|| {}).unwrap();
}
