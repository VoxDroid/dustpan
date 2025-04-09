//! Many small cases from tests/cases: one on each line, `what there is => what must come out`.
//!
//! In the words of a case, in front of a name can stand: link (a junction), cloud (a
//! cloud file), locked (a folder that cannot be read), git (a file that git has), tag
//! and cargo-tag (a real CACHEDIR.TAG), cmake, cmake-in and cmake-gone (a
//! CMakeCache.txt whose sources are next to its folder, in it, or gone), mz, msi, mdmp
//! and head (how the file starts), and an age such as 7d. A name with a slash at the
//! end is an empty folder.

mod common;

use std::io;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use common::{examiner, places, Recorder, NOW};
use dustpan_core::memory::index;
use dustpan_core::{
    ages, gitindex, paths, pick::pick, scan, scan_homes, sizes, table::shorten, Answer, Cleaner, Disk, Entry,
    Examiner, Find, Guard, Identity, MemoryDisk, MemoryLog,
};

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
fn choices_cases() {
    check("choices", |text| {
        let (words, count) = text.split_once(" of ").unwrap();
        let chosen = pick(words, count.parse().unwrap()).ok();
        refused(chosen.map(|c| c.iter().map(usize::to_string).collect::<Vec<_>>().join(" ")))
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

const TAG: &str = "Signature: 8a477f597d28d172789f06886806bc55\n# made by ";

/// Turns words like `target/a.exe` or `link:door` into a disk.
fn made_up(words: &str, top: &str) -> MemoryDisk {
    let mut files: Vec<(String, Vec<u8>, u64)> = Vec::new();
    let mut tracked: Vec<String> = Vec::new();
    let mut aged: Vec<(String, u32)> = Vec::new();
    let (mut empty, mut links, mut cloud, mut locked) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let put = |files: &mut Vec<(String, Vec<u8>, u64)>, path: String, data: Vec<u8>, size: u64| match files
        .iter_mut()
        .find(|f| f.0 == path)
    {
        Some(file) => (file.1, file.2) = (data, size),
        None => files.push((path, data, size)),
    };
    for word in words.split_whitespace() {
        let mut kinds: Vec<&str> = word.split(':').collect();
        let name = kinds.pop().unwrap();
        let path = format!("{top}\\{}", name.replace('/', "\\"));
        if name.ends_with('/') {
            empty.push(path.trim_end_matches('\\').to_string());
            continue;
        }
        // Five bytes that say nothing, unless a kind says more.
        let (mut data, mut size) = (Vec::new(), 5);
        let mut text = |bytes: Vec<u8>| {
            size = bytes.len() as u64;
            data = bytes;
        };
        for &kind in &kinds {
            match kind {
                "link" => links.push(path.clone()),
                "cloud" => cloud.push(path.clone()),
                "locked" => locked.push(path.clone()),
                "git" => tracked.push(name.to_string()),
                "cmake" | "cmake-in" | "cmake-gone" => {
                    let home = match kind {
                        "cmake" => paths::parent(&paths::parent(&path)),
                        "cmake-in" => paths::parent(&path),
                        _ => format!("{top}\\gone"),
                    };
                    let home = home.replace('\\', "/");
                    text(format!("CMAKE_HOME_DIRECTORY:INTERNAL={home}").into_bytes());
                }
                "mz" => text(b"MZ..".to_vec()),
                "msi" => text(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1".to_vec()),
                "mdmp" => text(b"MDMP".to_vec()),
                "head" => text(b"ref: refs/heads/main".to_vec()),
                "tag" => text(format!("{TAG}a tool").into_bytes()),
                "cargo-tag" => text(format!("{TAG}cargo").into_bytes()),
                age => aged.push((path.clone(), age.trim_end_matches('d').parse().unwrap())),
            }
        }
        if !kinds.iter().any(|k| ["link", "cloud", "locked"].contains(k)) {
            put(&mut files, path, data, size);
        }
    }
    if !tracked.is_empty() {
        let names: Vec<&str> = tracked.iter().map(String::as_str).collect();
        let data = index(&names, 2, &[]);
        let size = data.len() as u64;
        put(&mut files, format!("{top}\\.git\\index"), data, size);
    }
    let disk = MemoryDisk::new(NOW);
    for (path, data, size) in &files {
        if data.is_empty() {
            disk.file(path, *size)
        } else {
            disk.file_with(path, data)
        }
    }
    links.iter().for_each(|p| disk.link(p));
    cloud.iter().for_each(|p| disk.special(p));
    locked.iter().for_each(|p| disk.lock(p));
    empty.iter().for_each(|p| disk.folder(p));
    for (path, days) in aged {
        disk.set_age(&path, f64::from(days));
    }
    disk
}

fn finds(answers: Vec<Answer>) -> Vec<Find> {
    answers
        .into_iter()
        .filter_map(|a| if let Answer::Find(f) = a { Some(f) } else { None })
        .collect()
}

fn scanned(examiner: &Examiner, root: &str) -> Vec<Answer> {
    scan(examiner, root, &|_| {}, &AtomicBool::new(false)).unwrap()
}

fn homes(examiner: &Examiner) -> Vec<Answer> {
    scan_homes(examiner, &|_| {}, &AtomicBool::new(false)).unwrap()
}

fn found(scanner: impl Fn(&Examiner) -> Vec<Answer>, words: &str, top: &str) -> String {
    let answers = scanner(&examiner(Arc::new(made_up(words, top))));
    let mut names: Vec<String> = finds(answers)
        .iter()
        .map(|f| f.path[top.len() + 1..].replace('\\', "/"))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    if names.is_empty() {
        "nothing".into()
    } else {
        names.join(" ")
    }
}

fn projects(name: &str) {
    check(name, |words| found(|e| scanned(e, "D:\\p"), words, "D:\\p"));
}

#[test]
fn rust_cases() {
    projects("rust");
}

#[test]
fn node_cases() {
    projects("node");
}

#[test]
fn python_cases() {
    projects("python");
}

#[test]
fn dotnet_cases() {
    projects("dotnet");
}

#[test]
fn java_cases() {
    projects("java");
}

#[test]
fn games_cases() {
    projects("games");
}

#[test]
fn anyname_cases() {
    projects("anyname");
}

#[test]
fn nested_cases() {
    projects("nested");
}

#[test]
fn others_cases() {
    projects("others");
}

#[test]
fn names_cases() {
    projects("names");
}

#[test]
fn repos_cases() {
    projects("repos");
}

#[test]
fn spots_cases() {
    check("spots", |words| found(homes, words, "C:\\Users\\sam"));
}

#[test]
fn start_cases() {
    check("start", |words| {
        let (start, words) = words.split_once(' ').unwrap();
        let root = format!("D:\\p\\{}", start[1..].replace('/', "\\"));
        found(|e| scanned(e, &root), words, "D:\\p")
    });
}

#[test]
fn home_cases() {
    check("home", |words| {
        found(|e| scanned(e, "C:\\Users\\sam"), words, "C:\\Users\\sam")
    });
}

#[test]
fn older_cases() {
    check("older", |words| {
        let older = |e: &Examiner| {
            let mut e = e.clone();
            e.days = 30;
            scanned(&e, "D:\\p")
        };
        found(older, words, "D:\\p")
    });
}

/// The same folder on both disks, whatever is in it.
struct SameFolder(MemoryDisk);

impl Disk for SameFolder {
    fn list(&self, folder: &str) -> io::Result<Vec<Entry>> {
        self.0.list(folder)
    }
    fn look(&self, path: &str) -> io::Result<Option<Entry>> {
        self.0.look(path)
    }
    fn read(&self, path: &str, limit: usize) -> io::Result<Vec<u8>> {
        self.0.read(path, limit)
    }
    fn identity(&self, path: &str) -> io::Result<Identity> {
        let hash = paths::key(path)
            .bytes()
            .fold(0u128, |h, b| h.wrapping_mul(1099511628211) ^ u128::from(b));
        Ok(Identity(0, hash))
    }
    fn is_local(&self, path: &str) -> bool {
        self.0.is_local(path)
    }
    fn real(&self, path: &str) -> io::Result<String> {
        self.0.real(path)
    }
}

/// Scanned as in the first part, cleaned as in the second.
#[test]
fn again_cases() {
    check("again", |text| {
        let parts: Vec<&str> = text.split(" | ").collect();
        let (log, hands) = (MemoryLog::default(), Recorder::default());
        let mut examiner = examiner(Arc::new(SameFolder(made_up(parts[0], "D:\\p"))));
        let before = finds(scanned(&examiner, "D:\\p"));
        examiner.disk = Arc::new(SameFolder(made_up(parts[1], "D:\\p")));
        Cleaner::new(&examiner, &log, &hands)
            .clean(&before, false, &|_| {}, &AtomicBool::new(false))
            .unwrap();
        let goes = hands.gone() == [("bin", format!("D:\\p\\{}", parts[2]))];
        if goes { "goes" } else { "stays" }.into()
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
    assert_eq!(lines, 3028);
}
