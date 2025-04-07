//! Deleting for good. Everything here happens in temporary folders.

#[path = "common/temp.rs"]
mod temp;

use dustpan_core::recycle::Hands;
use dustpan_core::remove::remove;
use dustpan_core::System;
use temp::Temp;

/// `top\goes\sub\file`
fn setup() -> (Temp, String) {
    let top = Temp::new();
    top.write("goes\\sub\\file", b"x");
    let goes = top.path("goes");
    (top, goes)
}

fn gone_with(hands: &dyn Hands, path: &str) -> Result<(), String> {
    remove(hands, path)
}

fn gone(path: &str) -> Result<(), String> {
    let mut tries = 0;
    loop {
        match gone_with(&System, path) {
            // A virus scanner may hold a new file for a moment.
            Err(why) if tries < 3 => {
                eprintln!("again: {why}");
                std::thread::sleep(std::time::Duration::from_millis(200));
                tries += 1;
            }
            other => return other,
        }
    }
}

#[test]
fn only_what_was_asked() {
    let (top, goes) = setup();
    top.write("stays\\file", b"x");
    gone(&goes).unwrap();
    assert_eq!(top.names(""), ["stays"]);
}

#[test]
fn one_file() {
    let (top, _) = setup();
    gone(&top.write("goes\\single", b"x")).unwrap();
    assert_eq!(top.names("goes"), ["sub"]);
}
