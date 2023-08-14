//! The real disk, only in temporary folders.

use dustpan_core::{Disk, RealDisk};

#[test]
fn listing_look_and_read() {
    let top = std::env::temp_dir().join(format!("dustpan-test-{}", std::process::id()));
    std::fs::create_dir_all(top.join("sub")).unwrap();
    std::fs::write(top.join("a.txt"), b"abcdef").unwrap();
    std::fs::write(top.join("sub\\b.txt"), b"x").unwrap();
    let a = top.join("a.txt").display().to_string();
    let disk = RealDisk::new();
    let found = disk.list(top.to_str().unwrap()).unwrap();
    let get = |name: &str| found.iter().find(|e| e.name == name).unwrap();
    assert_eq!((get("a.txt").size, get("a.txt").folder), (6, false));
    assert!(get("sub").folder);
    assert!(disk.list(&a).is_err());
    assert!(disk.list(&format!("{a}-not-there")).is_err());
    std::fs::remove_dir_all(&top).unwrap();
}
