//! What Windows turns down. Only temporary folders are touched, and nothing is ever
//! handed to the Recycle Bin that is there to be taken.

#[path = "common/temp.rs"]
mod temp;

use std::io;
use std::sync::atomic::AtomicBool;

use dustpan_core::recycle::{Hands, NotRecycled, RecycleError};
use dustpan_core::{Disk, RealDisk, System};
use temp::{Temp, exists};

#[test]
fn what_is_not_there_does_not_go_to_the_bin() {
    let temp = Temp::new();
    let nothing = temp.path("nothing");
    let answer = System.recycle(&nothing, &AtomicBool::new(false));
    let Err(RecycleError::Not(why)) = answer else {
        panic!("{answer:?}");
    };
    assert!(!why.to_string().is_empty());
    assert_eq!(NotRecycled("in use".into()).to_string(), "in use");
    // Only asks; the answer depends on who runs the tests.
    assert_eq!(System.elevated(), dustpan_core::is_admin());
}

/// A zero would cut a path short and name something else.
#[test]
fn a_path_with_a_zero_in_it_is_never_used() {
    let temp = Temp::new();
    let cut = format!("{}\0tail", temp.path("new"));
    let kind = System.create_folder(&cut).unwrap_err().kind();
    assert_eq!(kind, io::ErrorKind::InvalidInput);
    assert!(!exists(&temp.path("new")));
    assert!(System.remove_empty_folder(&cut).is_err());
    assert!(System.rename(&cut, &temp.path("other")).is_err());
    assert!(System.delete(&cut, false).is_err());
    assert!(!System.exists(&cut));
    assert!(RealDisk::new().look(&cut).is_err());
    assert!(RealDisk::new().read(&cut, 1).is_err());
}

#[test]
fn a_name_that_is_not_text_stops_the_list_of_a_folder() {
    use std::os::windows::ffi::OsStringExt;
    let temp = Temp::new();
    let odd = std::ffi::OsString::from_wide(&[u16::from(b'a'), 0xD800]);
    std::fs::write(std::path::Path::new(&temp.0).join(odd), b"data").unwrap();
    let said = System.everything(&temp.0).unwrap_err().to_string();
    assert_eq!(said, "a name that is not valid text");
}

/// Takes a right away from something of this test, and gives it back.
struct Denied(String);

impl Denied {
    fn new(path: String, right: &str) -> Denied {
        icacls(&path, &["/deny", &format!("*S-1-1-0:({right})")]);
        Denied(path)
    }
}

impl Drop for Denied {
    fn drop(&mut self) {
        icacls(&self.0, &["/remove:d", "*S-1-1-0"]);
    }
}

fn icacls(path: &str, what: &[&str]) {
    let done = std::process::Command::new("icacls")
        .arg(path)
        .args(what)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
}

#[test]
fn what_may_not_be_looked_at_says_so() {
    let temp = Temp::new();
    temp.write("closed\\file", b"x");
    let file = Denied::new(temp.path("closed\\file"), "RA");
    let folder = Denied::new(temp.path("closed"), "RD");
    let looked = RealDisk::new().look(&temp.path("closed\\file"));
    drop(folder);
    drop(file);
    assert_eq!(looked.unwrap_err().raw_os_error(), Some(5));
}
