//! Measuring and guarding: on a made-up disk.

mod common;

use common::disk;
use common::What::Size;
use dustpan_core::measure;

#[test]
fn measuring() {
    let build = || disk(&[("D:\\a\\1", Size(10)), ("D:\\a\\b\\2", Size(20))]);
    assert_eq!(measure(&build(), "D:\\a").unwrap(), 30);
}
