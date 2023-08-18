//! The real disk, only in temporary folders.

#[path = "common/temp.rs"]
mod temp;

use dustpan_core::{Disk, RealDisk};
use temp::Temp;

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
    assert!(disk.list(&a).is_err());
    assert!(disk.list(&top.path("nothing")).is_err());
}
