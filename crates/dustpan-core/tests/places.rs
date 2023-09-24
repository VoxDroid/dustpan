//! This computer's folders.

use dustpan_core::Places;

#[test]
fn this_computer() {
    let here = Places::from_system();
    assert!(std::path::Path::new(&here.profile).is_dir());
}
