//! This computer's folders.

use dustpan_core::{Guard, Places};

#[test]
fn this_computer() {
    let here = Places::from_system().unwrap();
    assert!(std::path::Path::new(&here.profile).is_dir());
    assert!(std::path::Path::new(&here.local).is_dir());
    let guard = Guard::new(here.clone());
    let kept = here.keep.iter().map(|(_, path)| path);
    for path in kept.chain(&here.system).chain(&here.data).chain([&here.profile]) {
        // No path in the message: the test output should not name folders of this computer.
        assert!(guard.refuse(path, None, false).is_some());
    }
}
