//! The index reader, on made-up indexes.

use dustpan_core::gitindex::names;
use dustpan_core::memory::index;

const LONG: &str = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\
                    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";

#[test]
fn version_2() {
    let wanted = ["a", "src/lib.rs", "src/main.rs", "target/keep.txt", LONG, "z"];
    let mut sorted = wanted.to_vec();
    sorted.sort_unstable();
    assert_eq!(names(&index(&wanted, 2, &[])).unwrap(), sorted);
}

#[test]
fn damaged() {
    let good = index(&["a", "b/c"], 2, &[]);
    let mut other = good.clone();
    other[0] = b'X';
    let mut version = good.clone();
    version[7] = 9;
    for data in [&b""[..], b"DIRC", &good[..40], &other, &version] {
        assert!(names(data).is_err(), "{data:?}");
    }
}
