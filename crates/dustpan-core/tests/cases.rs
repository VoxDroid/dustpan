//! Many small cases from tests/cases: one on each line, `what there is => what must come out`.
//!
//! In the words of a case, in front of a name can stand: link (a junction), cloud (a
//! cloud file), locked (a folder that cannot be read), git (a file that git has), tag
//! and cargo-tag (a real CACHEDIR.TAG), cmake, cmake-in and cmake-gone (a
//! CMakeCache.txt whose sources are next to its folder, in it, or gone), mz, msi, mdmp
//! and head (how the file starts), and an age such as 7d. A name with a slash at the
//! end is an empty folder.

mod common;

use std::path::Path;

use common::{places, NOW};
use dustpan_core::memory::index;
use dustpan_core::{ages, gitindex, paths, sizes, table::shorten, Guard, MemoryDisk};

/// Returns how many cases there were.
fn check(name: &str, answer: impl Fn(&str) -> String) -> usize {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(format!("{name}.txt"));
    let text = std::fs::read_to_string(file).unwrap();
    let mut wrong = Vec::new();
    let mut count = 0;
    for (number, line) in text.lines().enumerate() {
        let (given, wanted) = line
            .split_once(" => ")
            .unwrap_or_else(|| panic!("{name}.txt:{}", number + 1));
        let got = answer(given);
        if got != wanted {
            wrong.push(format!(
                "{name}.txt:{}: {given:?} gave {got:?}, not {wanted:?}",
                number + 1
            ));
        }
        count += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} of {count} differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    count
}

fn refused(answer: Option<impl ToString>) -> String {
    answer.map_or_else(|| "refused".into(), |a| a.to_string())
}

fn yes(value: bool) -> String {
    if value { "yes" } else { "no" }.into()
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

#[test]
fn paths_cases() {
    check("paths", |text| {
        let (word, rest) = text.split_once(' ').unwrap();
        match word {
            "within" => {
                let (path, folder) = rest.split_once(" | ").unwrap();
                yes(paths::within(path, folder))
            }
            "shorten" => {
                let (width, path) = rest.split_once(' ').unwrap();
                shorten(path, width.parse().unwrap())
            }
            "tidy" => paths::tidy(rest),
            _ => if paths::odd(rest) { "odd" } else { "fine" }.into(),
        }
    });
}

#[test]
fn guard_cases() {
    let guard = Guard::new(places());
    check("guard", |path| {
        if guard.refuse(path, None, false).is_some() {
            "stays"
        } else {
            "goes"
        }
        .into()
    });
}

#[test]
fn git_cases() {
    check("git", |text| {
        let (names, path) = text[3..].split_once(" ? ").unwrap();
        let names: Vec<&str> = names.split(", ").collect();
        let version = text[1..2].parse().unwrap();
        let disk = MemoryDisk::new(NOW);
        disk.file_with("D:\\r\\.git\\index", &index(&names, version, &[]));
        yes(gitindex::tracked(&disk, &format!("D:\\r\\{}", path.replace('/', "\\"))).unwrap())
    });
}

#[test]
fn every_case_is_run() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");
    let lines: usize = std::fs::read_dir(folder)
        .unwrap()
        .map(|f| {
            std::fs::read_to_string(f.unwrap().path())
                .unwrap()
                .lines()
                .count()
        })
        .sum();
    assert_eq!(lines, 696);
}
