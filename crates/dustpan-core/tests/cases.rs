//! Many small cases from tests/cases: one on each line, `what there is => what must come out`.

use std::path::Path;

use dustpan_core::sizes;

fn check(name: &str, answer: impl Fn(&str) -> String) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(format!("{name}.txt"));
    for line in std::fs::read_to_string(file).unwrap().lines() {
        let (given, wanted) = line.split_once(" => ").unwrap();
        assert_eq!(answer(given), wanted, "{given:?}");
    }
}

#[test]
fn sizes_cases() {
    check("sizes", |text| sizes::show(text[5..].parse().unwrap()));
}
