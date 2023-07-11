//! Many small cases from tests/cases: one on each line, `what there is => what must come out`.

use std::path::Path;

use dustpan_core::{ages, sizes};

fn check(name: &str, answer: impl Fn(&str) -> String) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(format!("{name}.txt"));
    for line in std::fs::read_to_string(file).unwrap().lines() {
        let (given, wanted) = line.split_once(" => ").unwrap();
        assert_eq!(answer(given), wanted, "{given:?}");
    }
}

fn refused(answer: Option<impl ToString>) -> String {
    answer.map_or_else(|| "refused".into(), |a| a.to_string())
}

#[test]
fn sizes_cases() {
    check("sizes", |text| match text.strip_prefix("show ") {
        Some(number) => sizes::show(number.parse().unwrap()),
        None => refused(sizes::read(&text[5..])),
    });
}

#[test]
fn ages_cases() {
    check("ages", |text| match text.strip_prefix("show ") {
        Some(number) => ages::show(number.parse().unwrap()),
        None => refused(ages::read(&text[5..])),
    });
}
