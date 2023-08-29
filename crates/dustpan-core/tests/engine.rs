//! Measuring and guarding: on a made-up disk.

mod common;

use common::disk;
use common::What::Size;
use dustpan_core::{measure, Disk, MemoryDisk};

#[test]
fn measuring() {
    let build = || disk(&[("D:\\a\\1", Size(10)), ("D:\\a\\b\\2", Size(20))]);
    let of = |disk: &MemoryDisk, path: &str| measure(disk, &disk.look(path).unwrap().unwrap()).unwrap();
    let d = build();
    let total = of(&d, "D:\\a");
    assert_eq!((total.size, total.files, total.folders), (30, 2, 1));
}
