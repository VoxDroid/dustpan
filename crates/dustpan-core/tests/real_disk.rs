//! The real disk, only in temporary folders.

#[path = "common/temp.rs"]
mod temp;

use std::sync::atomic::AtomicBool;

use dustpan_core::{Disk, Link, RealDisk, biggest, measure, paths};
use temp::{Temp, junction};

#[test]
fn listing_look_and_read() {
    let top = Temp::new();
    let a = top.write("a.txt", b"abcdef");
    top.write("sub\\b.txt", b"x");
    let disk = RealDisk::new();
    let found = disk.list(&top.0).unwrap();
    let get = |name: &str| found.iter().find(|e| e.name == name).unwrap();
    assert_eq!((get("a.txt").size, get("a.txt").folder), (6, false));
    assert!(get("sub").folder);
    assert_eq!(disk.look(&a).unwrap().as_ref(), Some(get("a.txt")));
    assert_eq!(disk.look(&top.path("no\\such")).unwrap(), None);
    assert_eq!(disk.look(&format!("{a}\\below")).unwrap(), None);
    assert_eq!(disk.look(&top.path("a*")).ok().flatten(), None);
    assert_eq!(disk.read(&a, 3).unwrap(), b"abc");
    assert_eq!(disk.read(&a, 100).unwrap(), b"abcdef");
    assert!(disk.list(&a).is_err());
    assert!(disk.list(&top.path("nothing")).is_err());
    assert!(disk.is_local(&top.0));
}

#[test]
fn a_junction_is_a_link() {
    let top = Temp::new();
    top.write("outside\\big", &[b'x'; 5000]);
    top.write("inside\\small", &[b'x'; 7]);
    junction(&top.path("outside"), &top.path("inside\\door"));
    let disk = RealDisk::new();
    assert_eq!(
        disk.look(&top.path("inside\\door")).unwrap().unwrap().link,
        Link::Link
    );
    let inside = disk.look(&top.path("inside")).unwrap().unwrap();
    for newest in [f64::INFINITY, f64::MAX] {
        let total = measure(&disk, &inside, newest);
        assert_eq!((total.size, total.files, total.links), (7, 1, 1));
    }
}

#[test]
fn long_paths() {
    let top = Temp::new();
    let deep = format!("{}\\{}", top.0, ["folder-with-a-long-name"; 14].join("\\"));
    std::fs::create_dir_all(paths::wide(&deep)).unwrap();
    std::fs::write(paths::wide(&format!("{deep}\\file")), b"abc").unwrap();
    assert!(deep.len() > 300);
    let disk = RealDisk::new();
    assert_eq!(
        disk.list(&deep)
            .unwrap()
            .iter()
            .map(|e| e.size)
            .collect::<Vec<_>>(),
        [3]
    );
    assert_eq!(disk.look(&format!("{deep}\\file")).unwrap().unwrap().size, 3);
    disk.identity(&deep).unwrap();
}

#[test]
fn identity_stays_when_renamed() {
    let top = Temp::new();
    let path = top.write("a", b"x");
    let disk = RealDisk::new();
    let before = disk.identity(&path).unwrap();
    std::fs::rename(&path, format!("{path}2")).unwrap();
    assert_eq!(disk.identity(&format!("{path}2")).unwrap(), before);
    top.write("a", b"x");
    assert_ne!(disk.identity(&path).unwrap(), before);
}

#[test]
fn a_hard_link_is_the_same_file() {
    let top = Temp::new();
    let path = top.write("a", b"x");
    std::fs::hard_link(&path, top.path("b")).unwrap();
    let disk = RealDisk::new();
    assert_eq!(
        disk.identity(&path).unwrap(),
        disk.identity(&top.path("b")).unwrap()
    );
}

#[test]
fn short_names_lead_to_the_long_one() {
    let top = Temp::new();
    let path = top.write("a folder with a long name\\file", b"x");
    let folder = paths::parent(&path);
    let disk = RealDisk::new();
    assert_eq!(disk.real(&path).unwrap().to_lowercase(), path.to_lowercase());
    let asked = std::process::Command::new("cmd")
        .args(["/c", "for", "%I", "in", "(.)", "do", "@echo", "%~sI"])
        .current_dir(&folder)
        .output()
        .unwrap();
    let short = String::from_utf8_lossy(&asked.stdout).trim().to_string();
    if short.to_lowercase() == folder.to_lowercase() || !short.contains('~') {
        eprintln!("skipped: this drive makes no short names");
        return;
    }
    assert_eq!(
        disk.real(&format!("{short}\\file")).unwrap().to_lowercase(),
        path.to_lowercase()
    );
}

#[test]
fn the_tree_of_real_folders() {
    let top = Temp::new();
    top.write("a\\deep\\one", &vec![0; 3 << 20]);
    top.write("b\\x", &vec![0; 1 << 20]);
    top.write("b\\y", &vec![0; 1 << 20]);
    junction(&top.path("a"), &top.path("door"));
    let disk = RealDisk::new();
    let tree = biggest::tree(&disk, &top.0, &|_| {}, &AtomicBool::new(false)).unwrap();
    assert_eq!(tree.node(0).unwrap().size, 5 << 20);
    let deep = tree.find(&top.path("A\\DEEP")).unwrap();
    assert_eq!(tree.path(deep).unwrap(), top.path("a\\deep"));
    assert_eq!(tree.children(deep)[0].name, "one");
    assert_eq!(tree.find(&top.path("door")), None);
}

/// Only that it can be read: nothing about what is there is shown.
#[test]
fn the_top_of_a_drive() {
    let root = std::env::var("SystemDrive").unwrap() + "\\";
    let disk = RealDisk::new();
    assert!(
        disk.look(&root)
            .unwrap()
            .is_some_and(|e| e.folder && e.link == Link::Plain)
    );
    assert!(!disk.list(&root).unwrap().is_empty());
}

#[test]
fn a_name_like_a_pattern_is_not_searched_for() {
    let temp = Temp::new();
    temp.write("a.txt", b"a");
    let asked = RealDisk::default().list(&temp.path("*"));
    assert_eq!(asked.unwrap_err().raw_os_error(), Some(123));
}

/// NTFS takes names that are no text at all. Whatever holds one is left alone.
#[test]
fn a_name_that_is_not_text_is_special() {
    use std::os::windows::ffi::OsStringExt;
    let temp = Temp::new();
    let odd = std::ffi::OsString::from_wide(&[u16::from(b'a'), 0xD800]);
    std::fs::write(std::path::Path::new(&temp.0).join(odd), b"data").unwrap();
    let listed = RealDisk::new().list(&temp.0).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].link, listed[0].size), (Link::Special, 0));
}
