//! The real disk, only in temporary folders.

#[path = "common/temp.rs"]
mod temp;

use dustpan_core::{measure, Disk, Link, RealDisk};
use temp::{junction, Temp};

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
    let total = measure(&disk, &inside, f64::INFINITY);
    assert_eq!((total.size, total.files, total.links), (7, 1, 1));
}
