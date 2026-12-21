//! Examining, scanning, cleaning, reporting: on a made-up disk.

mod common;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::What::{Size, Text};
use common::{DAY, HOME, NOW, Recorder, disk, examiner, places, small};
use dustpan_core::memory::index;
use dustpan_core::recycle::{Hands, RecycleError};
use dustpan_core::rules::{Look, by_key};
use dustpan_core::{
    Answer, Cancelled, Cleaner, Disk, Find, Guard, History, Level, Log, Measure, MemoryDisk, MemoryLog,
    Progress, Stopped, advice, biggest, measure, paths, report, rules, scan, scan_all, scan_homes,
};

const MB: u64 = 1 << 20;

fn rust() -> MemoryDisk {
    disk(&[
        ("D:\\w\\a\\Cargo.toml", Size(1)),
        ("D:\\w\\a\\target\\.rustc_info.json", Size(10)),
        ("D:\\w\\a\\target\\debug\\a.exe", Size(500)),
    ])
}

fn ask(disk: MemoryDisk, path: &str, key: &str) -> Answer {
    examiner(Arc::new(disk)).examine(by_key(key).unwrap(), path)
}

fn found(answer: Answer) -> Find {
    match answer {
        Answer::Find(find) => find,
        Answer::Left(left) => panic!("{}: {}", left.path, left.why),
    }
}

fn why(answer: &Answer) -> &str {
    match answer {
        Answer::Left(left) => &left.why,
        Answer::Find(find) => panic!("{} was found", find.path),
    }
}

const TARGET: &str = "D:\\w\\a\\target";

#[test]
fn found_with_its_evidence() {
    let find = found(ask(rust(), TARGET, "rust-target"));
    assert_eq!(find.measure.size, 510);
    let shown: Vec<_> = find
        .evidence
        .iter()
        .map(|e| (e.text.as_str(), e.file.as_deref()))
        .collect();
    assert_eq!(
        shown,
        [
            ("Cargo.toml next to it", Some("Cargo.toml")),
            (".rustc_info.json in it", Some(".rustc_info.json")),
            ("git has no files of it", None),
            ("no repository inside", None),
            ("no cloud files", None),
        ]
    );
    let json = serde_json::to_string(&Answer::Find(find)).unwrap();
    assert!(
        json.contains("\"kind\":\"find\"") && json.contains("\"changed\""),
        "{json}"
    );
    assert!(!json.contains("identity"), "{json}");
}

#[test]
fn evidence_names_the_file_that_was_there() {
    let disk = small(&[
        "D:\\p\\package.json",
        "D:\\p\\pnpm-lock.yaml",
        "D:\\p\\node_modules\\.modules.yaml",
    ]);
    let find = found(ask(disk, "D:\\p\\node_modules", "node-modules"));
    assert_eq!(find.evidence[1].file.as_deref(), Some("pnpm-lock.yaml"));
}

#[test]
fn reasons_to_leave() {
    let inside = "D:\\w\\a\\target\\";
    let with = |change: &dyn Fn(&MemoryDisk)| {
        let disk = rust();
        change(&disk);
        ask(disk, TARGET, "rust-target")
    };
    assert!(why(&with(&|d| d.file(&format!("{inside}x\\.git\\HEAD"), 1))).contains("git repository"));
    assert!(why(&with(&|d| d.special(&format!("{inside}cloud")))).contains("special"));
    assert!(why(&with(&|d| d.lock(&format!("{inside}debug")))).contains("read"));
    assert!(why(&with(&|d| d.lock(TARGET))).contains("read"));
    assert_eq!(why(&ask(rust(), "D:\\w\\a\\debug", "rust-target")), "gone");
    let disk = rust();
    disk.file("D:\\w\\a\\out\\x", 1);
    assert_eq!(why(&ask(disk, "D:\\w\\a\\out", "rust-target")), "another name");
    let disk = small(&["D:\\w\\a\\Cargo.toml"]);
    disk.link(TARGET);
    assert_eq!(why(&ask(disk, TARGET, "rust-target")), "a link");
    for path in [
        "D:\\w\\.dustpan-keep",
        "D:\\w\\a\\target\\mine\\.dustpan-keep.txt",
    ] {
        assert!(why(&with(&|d| d.file(path, 0))).contains("keep"));
    }
}

#[test]
fn what_git_has() {
    let with = |data: &[u8]| {
        let disk = rust();
        disk.file_with("D:\\w\\.git\\index", data);
        ask(disk, TARGET, "rust-target")
    };
    assert_eq!(why(&with(&index(&["a/target/x"], 2, &[]))), "git has files of it");
    found(with(&index(&["a/src/x"], 2, &[])));
    assert!(why(&with(b"damaged")).contains("cannot tell"));
}

#[test]
fn temp_files() {
    let temp = places().temp();
    let build = || {
        let disk = disk(&[
            (format!("{temp}\\old\\x"), Size(9)),
            (format!("{temp}\\new\\x"), Size(9)),
            (format!("{temp}\\repo\\.git\\HEAD"), Size(1)),
        ]);
        disk.set_age(&format!("{temp}\\new\\x"), 6.0);
        disk
    };
    found(ask(build(), &format!("{temp}\\old"), "old-temp"));
    assert_eq!(
        why(&ask(build(), &format!("{temp}\\new"), "old-temp")),
        "changed 6 days ago"
    );
    assert!(why(&ask(build(), &format!("{temp}\\repo"), "old-temp")).contains("git"));
    assert_eq!(
        why(&ask(build(), &format!("{temp}\\old\\x"), "old-temp")),
        "not where the rule says"
    );
    let elsewhere = small(&["D:\\w\\x\\y"]);
    assert_eq!(
        why(&ask(elsewhere, "D:\\w\\x", "old-temp")),
        "not where the rule says"
    );
}

#[test]
fn a_change_in_the_future_stays() {
    let disk = rust();
    disk.set_age("D:\\w\\a\\target\\debug\\a.exe", 0.0);
    let mut examiner = examiner(Arc::new(disk));
    examiner.now = NOW - DAY;
    let answer = examiner.examine(by_key("rust-target").unwrap(), TARGET);
    assert_eq!(why(&answer), "changed just now");
}

#[test]
fn measuring() {
    let build = || {
        let disk = disk(&[("D:\\a\\1", Size(10)), ("D:\\a\\b\\2", Size(20))]);
        disk.set_age("D:\\a\\b\\2", 3.0);
        disk
    };
    let of =
        |disk: &MemoryDisk, path: &str, newest| measure(disk, &disk.look(path).unwrap().unwrap(), newest);
    let d = build();
    let total = of(&d, "D:\\a", f64::INFINITY);
    assert_eq!((total.size, total.files, total.folders), (30, 2, 1));
    assert_eq!(total.changed, NOW - 3.0 * DAY);
    d.link("D:\\a\\door");
    d.special("D:\\a\\cloud");
    let total = of(&d, "D:\\a", f64::INFINITY);
    assert_eq!((total.size, total.links, total.special), (30, 1, 1));
    d.lock("D:\\a\\b");
    let total = of(&d, "D:\\a", f64::INFINITY);
    assert_eq!((total.size, total.locked), (10, 1));

    let d = small(&["D:\\a\\x\\.git\\HEAD", "D:\\a\\y\\.git"]);
    assert_eq!(of(&d, "D:\\a", f64::INFINITY).repos, 2);
    let d = small(&[
        "D:\\a\\b.git\\HEAD",
        "D:\\a\\b.git\\objects\\x",
        "D:\\a\\b.git\\refs\\y",
    ]);
    d.link("D:\\a\\c\\.git");
    assert_eq!(of(&d, "D:\\a", f64::INFINITY).repos, 2);

    let d = build();
    d.set_age("D:\\a\\1", 1.0);
    assert!(of(&d, "D:\\a", NOW - 7.0 * DAY).changed > NOW - 7.0 * DAY);
    assert_eq!(of(&d, "D:\\a\\b", NOW - 2.0 * DAY).size, 20);
}

#[test]
fn every_rule_can_be_explained() {
    let mut keys: Vec<_> = rules().iter().map(|r| r.key).collect();
    for rule in rules() {
        assert!(rule.source.starts_with("https://"), "{}", rule.key);
        assert!(!rule.needs.is_empty() || rule.home.is_some(), "{}", rule.key);
        assert!(rule.names.iter().all(|n| *n == n.to_lowercase()));
    }
    let text = report::rules(rules()).join("\n");
    assert!(rules().iter().all(|r| text.contains(r.source)));
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), rules().len());
}

#[test]
fn what_the_rules_ask_for() {
    let missing = |key: &str, path: &str, files: &[(&str, &str)]| {
        let disk = MemoryDisk::new(NOW);
        for (path, text) in files {
            disk.file_with(path, text.as_bytes());
        }
        by_key(key).unwrap().missing(&Look::new(&disk, path)).unwrap()
    };
    let tag = "Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by ";
    let cargo = format!("{tag}cargo.");
    let elsewhere = "D:\\a\\build-one";
    let mut files = vec![
        ("D:\\a\\build-one\\CACHEDIR.TAG", cargo.as_str()),
        ("D:\\a\\build-one\\.rustc_info.json", "x"),
        ("D:\\a\\build-one\\x86_64-pc-windows-msvc\\x", "x"),
        ("D:\\a\\build-one\\fast\\.cargo-lock", "x"),
    ];
    assert_eq!(missing("cargo-elsewhere", elsewhere, &files), None);
    files.push(("D:\\a\\build-one\\photos\\x", "x"));
    assert!(missing("cargo-elsewhere", elsewhere, &files).is_some());

    let tools = "D:\\a\\.pytest_cache";
    let real = format!("{tag}pytest.");
    let spaced = format!(" {real}");
    for (text, fine) in [(real.as_str(), true), ("pytest", false), (spaced.as_str(), false)] {
        let files = [("D:\\a\\.pytest_cache\\CACHEDIR.TAG", text)];
        assert_eq!(missing("python-tools", tools, &files).is_none(), fine, "{text}");
    }

    for (name, start, offered) in [
        ("App-Setup-1.2.exe", "MZ..", true),
        ("tool.exe", "MZ..", false),
        ("app-setup.exe", "PK..", false),
        ("app.msi", "MZ......", false),
    ] {
        let path = format!("D:\\a\\{name}");
        assert_eq!(
            missing("old-installer", &path, &[(&path, start)]).is_none(),
            offered,
            "{name}"
        );
    }

    let base = "D:\\r\\registry\\";
    let (index, cache) = (
        format!("{base}index\\x"),
        format!("{base}cache\\index.crates.io-1949cf8c6b5b557f\\a.crate"),
    );
    let mine = format!("{base}cache\\mine\\x");
    let folder = format!("{base}cache");
    assert_eq!(
        missing("cargo-registry-cache", &folder, &[(&index, "x"), (&cache, "x")]),
        None
    );
    assert!(
        missing(
            "cargo-registry-cache",
            &folder,
            &[(&index, "x"), (&cache, "x"), (&mine, "x")]
        )
        .is_some()
    );
}

#[test]
fn cmake_does_not_take_your_folders_or_sources() {
    let cache = "A:B=C\r\nCMAKE_HOME_DIRECTORY:INTERNAL=D:/p\r\n";
    let build = || {
        disk(&[
            ("D:\\p\\CMakeLists.txt", Size(1)),
            ("D:\\p\\out\\CMakeFiles\\x", Size(1)),
            ("D:\\p\\out\\sub\\cmake_install.cmake", Size(1)),
            ("D:\\p\\out\\CMakeCache.txt", Text(cache)),
        ])
    };
    let rule = by_key("cmake-build").unwrap();
    let missing = |disk: &MemoryDisk| rule.missing(&Look::new(disk, "D:\\p\\out")).unwrap();
    assert_eq!(missing(&build()), None);
    for extra in [
        "D:\\p\\out\\thesis\\a.docx",
        "D:\\p\\out\\CMakeLists.txt",
        "D:\\p\\out\\sub\\CMakeLists.txt",
    ] {
        let disk = build();
        disk.file(extra, 1);
        assert!(missing(&disk).is_some(), "{extra}");
    }
    let disk = build();
    disk.file("D:\\p\\out\\thesis.docx", 1);
    for name in ["CMakeFiles", "sub", "CMakeCache.txt"] {
        disk.set_born(&format!("D:\\p\\out\\{name}"), 5000.0);
    }
    assert!(missing(&disk).unwrap().contains("before the build"));
    // Sources in a folder that no longer has them.
    let disk = build();
    disk.delete_all("D:\\p\\CMakeLists.txt");
    assert!(missing(&disk).is_some());
}

#[test]
fn the_guard() {
    let guard = Guard::new(places());
    let refused = |paths: &[&str]| {
        for path in paths {
            assert!(guard.refuse(path, None, false).is_some(), "{path}");
        }
    };
    refused(&[
        "target",
        "D:target",
        "\\\\server\\share\\x\\target",
        "\\\\?\\D:\\a\\b",
        "D:/a/b",
        "d:\\a\\b",
        "",
    ]);
    refused(&["C:\\", "D:\\", "D:\\target", "C:\\Users", HOME, "D:\\Pictures"]);
    refused(&[
        "C:\\Windows\\Temp\\x",
        "D:\\$Recycle.Bin\\x\\y",
        "C:\\Users\\kim\\app\\target",
    ]);
    let temp = format!("{HOME}\\AppData\\Local\\Temp");
    let cache = format!("{HOME}\\AppData\\Local\\npm-cache\\_cacache");
    let at = |path: &str, home: &str, each| guard.refuse(path, Some(home), each);
    assert_eq!(at(&format!("{temp}\\x"), &temp, true), None);
    assert!(at(&format!("{temp}\\x\\y"), &temp, true).is_some());
    assert!(at(&temp, &temp, true).is_some());
    assert_eq!(at(&cache, &cache, false), None);
    assert!(at(&format!("{cache}\\tmp"), &cache, false).is_some());
    assert!(at("C:\\Windows\\Temp\\x", "C:\\Windows\\Temp", true).is_some());
}

#[test]
fn links_sticks_and_second_names() {
    let guard = Guard::new(places());
    let disk = small(&["D:\\a\\b\\c", "X:\\a\\b\\c", "C:\\PROGRA~1\\app\\target\\x"]);
    disk.link("D:\\a\\door");
    let linked = |path: &str| guard.linked(&disk, path).unwrap();
    assert_eq!(linked("D:\\a\\b"), None);
    assert_eq!(linked("D:\\a\\door"), Some("a link"));
    assert_eq!(linked("D:\\a\\nothing"), Some("gone"));
    assert_eq!(linked("X:\\a\\b"), Some("not on a built-in drive"));
    assert_eq!(linked("C:\\PROGRA~1\\app\\target"), None);
    disk.alias("C:\\PROGRA~1\\app\\target", "C:\\Program Files\\app\\target");
    assert!(linked("C:\\PROGRA~1\\app\\target").is_some());
    let disk = MemoryDisk::new(NOW);
    disk.link("D:\\door");
    disk.file("D:\\door\\b\\c", 1);
    assert_eq!(
        guard.linked(&disk, "D:\\door\\b").unwrap(),
        Some("reached through a link")
    );
}

fn project(disk: &MemoryDisk, top: &str) {
    disk.file(&format!("{top}\\Cargo.toml"), 1);
    disk.file(&format!("{top}\\target\\.rustc_info.json"), 10);
}

fn paths_of(answers: &[Answer]) -> Vec<&str> {
    answers
        .iter()
        .filter_map(Answer::find)
        .map(|f| f.path.as_str())
        .collect()
}

#[test]
fn scanning() {
    let disk = MemoryDisk::new(NOW);
    for top in [
        "D:\\w\\b\\c",
        "D:\\w\\a",
        "D:\\x",
        "D:\\w\\a\\target\\package\\a",
        "D:\\w\\node_modules\\x",
    ] {
        project(&disk, top);
    }
    let examiner = examiner(Arc::new(disk));
    let cancel = AtomicBool::new(false);
    let told = std::sync::Mutex::new((Vec::new(), 0));
    let progress = |p: Progress| match p {
        Progress::Found { find } => told.lock().unwrap().0.push(find.path.clone()),
        Progress::Counts(counts) => told.lock().unwrap().1 = counts.folders,
    };
    for _ in 0..20 {
        told.lock().unwrap().0.clear();
        let answers = scan(&examiner, "D:\\w", &progress, &cancel).unwrap();
        assert_eq!(paths_of(&answers), ["D:\\w\\a\\target", "D:\\w\\b\\c\\target"]);
        let mut early = told.lock().unwrap().0.clone();
        early.sort();
        assert_eq!(early, paths_of(&answers));
        assert!(told.lock().unwrap().1 > 0);
    }
    let answers = scan(&examiner, "D:\\w\\a\\target", &|_| {}, &cancel).unwrap();
    assert_eq!(paths_of(&answers), ["D:\\w\\a\\target"]);
    cancel.store(true, Ordering::SeqCst);
    assert_eq!(scan(&examiner, "D:\\w", &|_| {}, &cancel).err(), Some(Cancelled));
    assert_eq!(scan_homes(&examiner, &|_| {}, &cancel).err(), Some(Cancelled));
}

#[test]
fn a_cancel_during_a_scan_gives_no_answer() {
    let disk = MemoryDisk::new(NOW);
    for n in 0..300 {
        project(&disk, &format!("D:\\w\\{n}"));
    }
    let examiner = examiner(Arc::new(disk));
    let cancel = AtomicBool::new(false);
    let progress = |_: Progress| cancel.store(true, Ordering::SeqCst);
    assert_eq!(
        scan(&examiner, "D:\\w", &progress, &cancel).err(),
        Some(Cancelled)
    );
}

#[test]
fn closed_places_and_new_temp_files() {
    let disk = MemoryDisk::new(NOW);
    project(&disk, "C:\\Windows\\a\\b");
    project(&disk, &format!("{HOME}\\.cargo\\a"));
    let temp = places().temp();
    for name in ["old", "new", "inside"] {
        disk.file(&format!("{temp}\\{name}\\x"), 5);
    }
    disk.set_age(&format!("{temp}\\new"), 1.0);
    disk.set_age(&format!("{temp}\\inside\\x"), 1.0);
    let examiner = examiner(Arc::new(disk));
    let cancel = AtomicBool::new(false);
    assert!(paths_of(&scan(&examiner, "C:\\", &|_| {}, &cancel).unwrap()).is_empty());
    let homes = scan_homes(&examiner, &|_| {}, &cancel).unwrap();
    assert_eq!(paths_of(&homes), [format!("{temp}\\old")]);
    let roots = [temp.clone(), temp.clone()];
    let all = scan_all(&examiner, &roots, true, &|_| {}, &cancel).unwrap();
    assert_eq!(paths_of(&all), [format!("{temp}\\old")]);
}

#[test]
fn caches_that_exist() {
    let disk = small(&[format!("{}\\pip\\Cache\\http\\x", places().local)]);
    let titles: Vec<_> = advice::present(&disk, &places())
        .unwrap()
        .iter()
        .map(|(c, _)| c.title)
        .collect();
    assert_eq!(titles, ["pip"]);
}

#[test]
fn the_tree() {
    let disk = disk(&[
        ("D:\\w\\a\\small", Size(10)),
        ("D:\\w\\a\\deep\\down\\one", Size(30 * MB)),
        ("D:\\w\\b\\x", Size(9 * MB)),
        ("D:\\w\\b\\y", Size(8 * MB)),
        ("D:\\w\\b\\closed\\z", Size(9 * MB)),
    ]);
    disk.link("D:\\w\\door");
    disk.lock("D:\\w\\b\\closed");
    let cancel = AtomicBool::new(false);
    let tree = biggest::tree(&disk, "D:\\w", &|_| {}, &cancel).unwrap();
    let top = tree.node(0).unwrap();
    assert_eq!((top.size, top.locked), (47 * MB + 10, 1));
    let lines: Vec<_> = tree
        .lines(0, 8 * MB)
        .into_iter()
        .map(|l| (l.level, l.name, l.size, l.folder))
        .collect();
    let line = |level, name: &str, size, folder| (level, name.to_string(), size, folder);
    assert_eq!(
        lines,
        [
            line(0, "a\\deep\\down\\one", 30 * MB, false),
            line(0, "b", 17 * MB, true),
            line(1, "x", 9 * MB, false),
            line(1, "y", 8 * MB, false),
        ]
    );
    assert_eq!(tree.lines(0, 20 * MB).len(), 1);
    assert!(biggest::tree(&disk, "D:\\w\\b\\closed", &|_| {}, &cancel).is_err());
}

fn a_find(path: &str, size: u64, key: &str, days: f64) -> Find {
    let measure = Measure {
        size,
        changed: NOW - days * DAY,
        ..Measure::default()
    };
    Find {
        rule: by_key(key).unwrap(),
        path: path.into(),
        measure,
        identity: Default::default(),
        evidence: vec![],
    }
}

#[test]
fn reports() {
    let shown = report::rows(
        vec![
            a_find("D:\\w\\a\\target", 2048, "rust-target", 3.0),
            a_find("D:\\w\\b\\venv", 9000, "python-venv", 400.0),
        ],
        false,
    );
    assert_eq!(
        report::table(&shown, NOW, "D:\\w", true),
        [
            "Safe to clean, the tool that made it makes it again:",
            "1  2.0 KB  Rust build   3 days ago  a\\target",
            "",
            "Have a look first, only you know if you need it:",
            "2  8.8 KB  Python venv  1 year ago  b\\venv"
        ]
    );
    assert_eq!(report::total(&shown), "10.8 KB");
    assert_eq!(shown[1].rule().level, Level::Check);

    let finds = vec![
        a_find("D:\\w\\a\\__pycache__", 10, "python-bytecode", 3.0),
        a_find("D:\\w\\b\\c\\__pycache__", 30, "python-bytecode", 3.0),
        a_find("D:\\w\\a\\target", 2048, "rust-target", 3.0),
        a_find("D:\\w\\b\\target", 2048, "rust-target", 3.0),
    ];
    let shown = report::rows(finds.clone(), false);
    assert_eq!(
        shown
            .iter()
            .map(|r| (r.finds.len(), r.size()))
            .collect::<Vec<_>>(),
        [(1, 2048), (1, 2048), (2, 40)]
    );
    assert_eq!(shown[2].where_("D:\\"), "2 in w");
    assert_eq!(shown[2].where_("D:\\w"), "2 places");
    assert_eq!(report::rows(finds, true).len(), 4);

    let temp = places().temp();
    let mut finds: Vec<Find> = (0..5)
        .map(|n| a_find(&format!("{temp}\\{n}"), 10, "old-temp", 3.0))
        .collect();
    finds.push(a_find(&format!("{temp}\\my thesis"), 10 * MB, "old-temp", 3.0));
    let shown = report::rows(finds, false);
    let wheres: Vec<_> = shown.iter().map(|r| r.where_("")).collect();
    assert_eq!(wheres, [format!("{temp}\\my thesis"), format!("5 in {temp}")]);
    let text = report::chosen(&shown.iter().collect::<Vec<_>>(), "").join("\n");
    assert!(
        text.contains(&format!("{temp}\\2")) && text.contains("and 2 more; --each"),
        "{text}"
    );

    assert_eq!(report::short("D:\\w\\a", "D:\\w"), "a");
    assert_eq!(report::short("D:\\work\\a", "D:\\w"), "D:\\work\\a");
    assert_eq!(report::short("D:\\a", "D:\\"), "a");
    assert_eq!(report::visible("a\u{202e}exe.txt\x1b"), "a\\u202eexe.txt\\u001b");
}

#[test]
fn log_lines_come_back() {
    let folder = std::env::temp_dir().join(format!("dustpan-log-{}", std::process::id()));
    let log = Log::new(&paths::join(folder.to_str().unwrap(), "new"));
    log.add("recycled", &[&a_find("D:\\ü\\target", 5, "rust-target", 0.0)], "")
        .unwrap();
    log.add(
        "failed",
        &[&a_find("D:\\b\\\u{1F600}", 5, "rust-target", 0.0)],
        "in use",
    )
    .unwrap();
    let text = std::fs::read_to_string(&log.path).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(text.is_ascii() && text.ends_with("\r\n"), "{text}");
    let lines: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines[0]["how"], "recycled");
    assert_eq!(lines[0]["path"], "D:\\ü\\target");
    assert_eq!(lines[1]["path"], "D:\\b\\\u{1F600}");
    assert_eq!(lines[1]["note"], "in use");
}

fn go() -> AtomicBool {
    AtomicBool::new(false)
}

fn how(log: &MemoryLog) -> Vec<String> {
    log.lines()
        .iter()
        .map(|l| {
            l.split("\"how\": \"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .into()
        })
        .collect()
}

#[test]
fn recycles_what_was_found() {
    let examiner = examiner(Arc::new(rust()));
    let (log, hands) = (MemoryLog::default(), Recorder::default());
    let find = found(examiner.examine(by_key("rust-target").unwrap(), TARGET));
    let done = Cleaner::new(&examiner, &log, &hands)
        .clean(&[find], false, &|_| {}, &go())
        .unwrap();
    assert!(done[0].done);
    assert_eq!(hands.gone().len(), 1);
    assert_eq!(how(&log), ["recycling", "recycled"]);
}

#[test]
fn looks_again_first() {
    let find = found(ask(rust(), TARGET, "rust-target"));
    let changes: [&dyn Fn(&MemoryDisk); 5] = [
        &|d| assert!(d.delete_all("D:\\w\\a\\Cargo.toml")),
        &|d| d.file("D:\\w\\a\\target\\new", 1),
        &|d| d.file("D:\\w\\a\\target\\.git\\HEAD", 1),
        &|d| assert!(d.delete_all(TARGET)),
        &|_| {}, // looks the same, is another folder
    ];
    for change in changes {
        let disk = rust();
        change(&disk);
        let examiner = examiner(Arc::new(disk));
        let (log, hands) = (MemoryLog::default(), Recorder::default());
        let done = Cleaner::new(&examiner, &log, &hands)
            .clean(std::slice::from_ref(&find), false, &|_| {}, &go())
            .unwrap();
        assert!(!done[0].done);
        assert!(hands.gone().is_empty() && log.lines().is_empty());
    }
}

struct Full;

impl History for Full {
    fn add(&self, _: &str, _: &[&Find], _: &str) -> io::Result<()> {
        Err(io::Error::other("disk full"))
    }
}

#[test]
fn errors_are_told_and_no_log_means_no_cleaning() {
    let examiner = examiner(Arc::new(rust()));
    let find = found(examiner.examine(by_key("rust-target").unwrap(), TARGET));
    let finds = std::slice::from_ref(&find);
    let log = MemoryLog::default();
    let hands = Recorder {
        refuse: Some("in use".into()),
        ..Recorder::default()
    };
    let done = Cleaner::new(&examiner, &log, &hands)
        .clean(finds, false, &|_| {}, &go())
        .unwrap();
    assert_eq!((done[0].done, done[0].text.as_str()), (false, "in use"));
    let hands = Recorder::default();
    let done = Cleaner::new(&examiner, &Full, &hands)
        .clean(finds, false, &|_| {}, &go())
        .unwrap();
    assert!(!done[0].done && hands.gone().is_empty());
}

#[test]
fn permanent_is_only_for_what_comes_back() {
    let disk = rust();
    disk.file("D:\\w\\a\\setup.py", 1);
    disk.file("D:\\w\\a\\venv\\pyvenv.cfg", 10);
    let examiner = examiner(Arc::new(disk));
    let (log, hands) = (MemoryLog::default(), Recorder::default());
    for (key, name) in [("rust-target", "target"), ("python-venv", "venv")] {
        let find = found(examiner.examine(by_key(key).unwrap(), &format!("D:\\w\\a\\{name}")));
        Cleaner::new(&examiner, &log, &hands)
            .clean(&[find], true, &|_| {}, &go())
            .unwrap();
    }
    let ways: Vec<_> = hands.gone().into_iter().map(|(way, _)| way).collect();
    assert_eq!(ways, ["ever", "bin"]);
}

/// Twelve old folders in the temp folder of a demo disk.
fn many() -> (Arc<MemoryDisk>, dustpan_core::Examiner, Vec<Find>) {
    let disk = MemoryDisk::new(NOW);
    let temp = places().temp();
    for n in 0..12 {
        disk.file(&format!("{temp}\\old{n}\\x"), 5);
    }
    let disk = Arc::new(disk);
    let examiner = examiner(disk.clone());
    let finds = (0..12)
        .map(|n| found(examiner.examine(by_key("old-temp").unwrap(), &format!("{temp}\\old{n}"))))
        .collect();
    (disk, examiner, finds)
}

#[test]
fn many_from_one_folder_go_together() {
    let (disk, examiner, finds) = many();
    let log = MemoryLog::default();
    let done = Cleaner::new(&examiner, &log, &*disk)
        .clean(&finds, true, &|_| {}, &go())
        .unwrap();
    assert!(done.iter().all(|o| o.done && o.text == "recycled"), "{done:?}");
    assert!(disk.list(&places().temp()).unwrap().is_empty());
    assert_eq!(how(&log).len(), 24);
}

#[test]
fn many_are_looked_at_again_too() {
    let (_, examiner, finds) = many();
    let (other, mut examiner) = (many().0, examiner.clone());
    examiner.disk = other.clone(); // looks the same, is not
    let log = MemoryLog::default();
    let done = Cleaner::new(&examiner, &log, &*other)
        .clean(&finds, false, &|_| {}, &go())
        .unwrap();
    assert!(done.iter().all(|o| !o.done), "{done:?}");
    assert_eq!(other.list(&places().temp()).unwrap().len(), 12);
}

/// Presses Ctrl+C while the first line is written.
struct Pressed {
    log: MemoryLog,
    cancel: AtomicBool,
    fails: bool,
}

impl History for Pressed {
    fn add(&self, how: &str, finds: &[&Find], note: &str) -> io::Result<()> {
        self.log.add(how, finds, note)?;
        if how == "recycling" {
            self.cancel.store(true, Ordering::SeqCst);
            if self.fails {
                return Err(io::Error::other("disk full"));
            }
        }
        Ok(())
    }
}

#[test]
fn a_stop_while_the_log_is_written_stops_the_batch() {
    for fails in [false, true] {
        let (disk, examiner, finds) = many();
        let log = Pressed {
            log: MemoryLog::default(),
            cancel: go(),
            fails,
        };
        let answer = Cleaner::new(&examiner, &log, &*disk).clean(&finds, false, &|_| {}, &log.cancel);
        assert!(matches!(answer, Err(Stopped { .. })), "{answer:?}");
        assert!(!how(&log.log).contains(&"recycled".to_string()));
        assert_eq!(disk.list(&places().temp()).unwrap().len(), 12);
    }
}

#[test]
fn a_demo_cleaning_changes_the_demo() {
    let disk = MemoryDisk::new(NOW);
    project(&disk, &format!("{HOME}\\code\\a"));
    project(&disk, &format!("{HOME}\\code\\b"));
    let disk = Arc::new(disk);
    let examiner = examiner(disk.clone());
    let scanned = |root| scan(&examiner, root, &|_| {}, &go()).unwrap();
    let finds: Vec<Find> = scanned(HOME).iter().filter_map(Answer::find).cloned().collect();
    assert_eq!(finds.len(), 2);
    let log = MemoryLog::default();
    let cleaner = Cleaner::new(&examiner, &log, &*disk);
    for (find, permanent) in finds.iter().zip([false, true]) {
        let done = cleaner
            .clean(std::slice::from_ref(find), permanent, &|_| {}, &go())
            .unwrap();
        assert!(done[0].done, "{done:?}");
    }
    assert!(scanned(HOME).is_empty());
    assert_eq!(how(&log), ["recycling", "recycled", "deleting", "deleted"]);
}

/// Presses stop while the thing is already on its way.
struct TooLate {
    disk: Arc<MemoryDisk>,
    cancel: AtomicBool,
    /// Nothing can be deleted for good.
    stuck: bool,
}

impl Hands for TooLate {
    fn elevated(&self) -> bool {
        false
    }
    fn recycle(&self, path: &str, cancel: &AtomicBool) -> Result<String, RecycleError> {
        self.disk.recycle(path, cancel)?;
        self.cancel.store(true, Ordering::SeqCst);
        Err(RecycleError::Stopped)
    }
    fn exists(&self, path: &str) -> bool {
        self.disk.exists(path)
    }
    fn create_folder(&self, path: &str) -> io::Result<()> {
        self.disk.create_folder(path)
    }
    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.disk.rename(from, to)
    }
    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        self.disk.remove_empty_folder(path)
    }
    fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
        if self.stuck {
            // A build makes the folder anew meanwhile.
            project(&self.disk, &format!("{HOME}\\code\\a"));
            return Err(io::Error::other("no"));
        }
        self.disk.delete(path, folder)?;
        if paths::name(path).starts_with(".dustpan-") {
            self.cancel.store(true, Ordering::SeqCst);
        }
        Ok(())
    }
    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        self.disk.everything(top)
    }
    fn is_busy(&self, path: &str) -> bool {
        self.disk.is_busy(path)
    }
}

#[test]
fn what_went_before_the_stop_counts_as_gone() {
    for permanent in [false, true] {
        let disk = MemoryDisk::new(NOW);
        project(&disk, &format!("{HOME}\\code\\a"));
        project(&disk, &format!("{HOME}\\code\\b"));
        let disk = Arc::new(disk);
        let examiner = examiner(disk.clone());
        let finds: Vec<Find> = scan(&examiner, HOME, &|_| {}, &go())
            .unwrap()
            .iter()
            .filter_map(Answer::find)
            .cloned()
            .collect();
        let hands = TooLate {
            disk: disk.clone(),
            cancel: go(),
            stuck: false,
        };
        let log = MemoryLog::default();
        let answer = Cleaner::new(&examiner, &log, &hands).clean(&finds, permanent, &|_| {}, &hands.cancel);
        let Err(Stopped { outcomes, .. }) = answer else {
            panic!("{answer:?}")
        };
        assert_eq!(outcomes.iter().map(|o| o.done).collect::<Vec<_>>(), [true]);
        assert!(!disk.exists(&finds[0].path) && disk.exists(&finds[1].path));
    }
}

#[test]
fn what_is_not_in_its_place_any_more_is_not_called_stayed() {
    let disk = MemoryDisk::new(NOW);
    project(&disk, &format!("{HOME}\\code\\a"));
    let disk = Arc::new(disk);
    let examiner = examiner(disk.clone());
    let answers = scan(&examiner, HOME, &|_| {}, &go()).unwrap();
    let find = answers.iter().find_map(Answer::find).unwrap();
    let hands = TooLate {
        disk,
        cancel: go(),
        stuck: true,
    };
    let log = MemoryLog::default();
    let mut changed = find.clone();
    changed.measure.files += 1;
    let clean = |find: &Find| {
        Cleaner::new(&examiner, &log, &hands)
            .clean(std::slice::from_ref(find), true, &|_| {}, &hands.cancel)
            .unwrap()
            .remove(0)
    };
    assert!(!clean(&changed).moved, "it was not touched");
    let half = clean(find);
    assert!(
        !half.done && half.moved && half.text.contains("what is left is in"),
        "{half:?}"
    );
}

#[test]
fn the_history_knows_the_other_name_before_it_is_given() {
    let disk = MemoryDisk::new(NOW);
    project(&disk, &format!("{HOME}\\code\\a"));
    let disk = Arc::new(disk);
    let examiner = examiner(disk.clone());
    let answers = scan(&examiner, HOME, &|_| {}, &go()).unwrap();
    let find = answers.iter().find_map(Answer::find).unwrap();
    let log = MemoryLog::default();
    let cleaner = Cleaner::new(&examiner, &log, &*disk);
    cleaner
        .clean(std::slice::from_ref(find), true, &|_| {}, &go())
        .unwrap();
    assert!(log.lines()[0].contains("by way of") && log.lines()[0].contains(".dustpan-"));
}

struct Admin;

impl Hands for Admin {
    fn elevated(&self) -> bool {
        true
    }
    fn recycle(&self, _: &str, _: &AtomicBool) -> Result<String, RecycleError> {
        unreachable!()
    }
    fn exists(&self, _: &str) -> bool {
        unreachable!()
    }
    fn create_folder(&self, _: &str) -> io::Result<()> {
        unreachable!()
    }
    fn rename(&self, _: &str, _: &str) -> io::Result<()> {
        unreachable!()
    }
    fn remove_empty_folder(&self, _: &str) -> io::Result<()> {
        unreachable!()
    }
    fn delete(&self, _: &str, _: bool) -> io::Result<()> {
        unreachable!()
    }
    fn everything(&self, _: &str) -> io::Result<Vec<(String, bool)>> {
        unreachable!()
    }
    fn is_busy(&self, _: &str) -> bool {
        unreachable!()
    }
}

#[test]
fn nothing_is_cleaned_with_administrator_rights() {
    let examiner = examiner(Arc::new(rust()));
    let find = found(examiner.examine(by_key("rust-target").unwrap(), TARGET));
    let log = MemoryLog::default();
    let done = Cleaner::new(&examiner, &log, &Admin)
        .clean(&[find], false, &|_| {}, &go())
        .unwrap();
    assert!(!done[0].done && log.lines().is_empty());
}

#[test]
fn a_demo_disk_with_shown_sizes_and_old_folders() {
    let disk = MemoryDisk::new(NOW);
    disk.file_sized("D:\\w\\a\\target\\.rustc_info.json", 5 * MB, b"{}");
    disk.file("D:\\w\\a\\Cargo.toml", 1);
    disk.link("D:\\w\\door");
    disk.set_age("D:\\w\\a", 2.5);
    disk.set_folder_age(3000.0);
    disk.folder("D:\\later");
    let entry = |path: &str| disk.look(path).unwrap().unwrap();
    assert_eq!(entry("D:\\w\\a\\target\\.rustc_info.json").size, 5 * MB);
    assert_eq!(
        disk.read("D:\\w\\a\\target\\.rustc_info.json", 100).unwrap(),
        b"{}"
    );
    for folder in ["D:\\", "D:\\w", "D:\\w\\a\\target", "D:\\later"] {
        assert_eq!(entry(folder).changed, NOW - 3000.0 * DAY, "{folder}");
    }
    assert_eq!(entry("D:\\w\\a").changed, NOW - 2.5 * DAY);
    assert_eq!(entry("D:\\w\\door").changed, NOW - 100.0 * DAY);
    assert_eq!(entry("D:\\w\\a\\Cargo.toml").changed, NOW - 100.0 * DAY);
}

#[test]
fn a_missing_folder_reads_well() {
    let disk = small(&["D:\\p\\Library\\ArtifactDB"]);
    assert_eq!(
        why(&ask(disk, "D:\\p\\Library", "unity-library")),
        "no folder Assets next to it"
    );
    let disk = small(&["D:\\b\\CMakeCache.txt"]);
    let missing = by_key("cmake-build")
        .unwrap()
        .missing(&Look::new(&disk, "D:\\b"))
        .unwrap();
    assert_eq!(missing.as_deref(), Some("no folder CMakeFiles in it"));
    assert!(!report::rules(rules()).join("\n").contains("beside"));
}

#[test]
fn what_most_of_a_folder_is() {
    use dustpan_core::biggest::Sort;
    let disk = disk(&[
        ("D:\\m\\films\\a.MKV", Size(7 * MB)),
        ("D:\\m\\films\\notes.txt", Size(3 * MB)),
        ("D:\\m\\code\\a\\x.rs", Size(400)),
        ("D:\\m\\code\\b\\y.ts", Size(300)),
        ("D:\\m\\code\\z.bin", Size(100)),
        ("D:\\m\\even\\a.zip", Size(600)),
        ("D:\\m\\even\\b.iso", Size(400)),
        ("D:\\m\\none\\README", Size(10)),
        ("D:\\m\\none\\x.averylongending", Size(10)),
    ]);
    disk.folder("D:\\m\\empty");
    let tree = biggest::tree(&disk, "D:\\m", &|_| {}, &go()).unwrap();
    let mostly = |path: &str| tree.node(tree.find(path).unwrap()).unwrap().mostly;
    assert_eq!(mostly("D:\\m\\films"), Some(Sort::Video));
    assert_eq!(mostly("D:\\m\\films\\a.mkv"), Some(Sort::Video));
    assert_eq!(mostly("D:\\m\\films\\notes.txt"), Some(Sort::Documents));
    // Only small files, summed up through two folders.
    assert_eq!(mostly("D:\\m\\code"), Some(Sort::Code));
    // 60 % is not more than 60 %.
    assert_eq!(mostly("D:\\m\\even"), None);
    assert_eq!(mostly("D:\\m\\none"), None);
    assert_eq!(mostly("D:\\m\\empty"), None);
    // The films are nearly all of it.
    assert_eq!(mostly("D:\\m"), Some(Sort::Video));
    let json = serde_json::to_string(&tree.node(0).unwrap()).unwrap();
    assert!(json.contains("\"mostly\":\"video\""), "{json}");
}

/// An app hands these from thread to thread.
#[test]
fn everything_an_app_keeps_can_cross_threads() {
    fn crosses<T: Send + Sync>() {}
    crosses::<dustpan_core::Examiner>();
    crosses::<Answer>();
    crosses::<report::Row>();
    crosses::<biggest::Tree>();
    crosses::<MemoryDisk>();
    crosses::<MemoryLog>();
    crosses::<Log>();
}
