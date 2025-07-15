//! The same small folder trees, made at random, shown to the reference implementation
//! and to this one: both must say the same, to the letter.
//!
//! Set DUSTPAN_REFERENCE to the folder that holds the reference package to run it, and
//! DUSTPAN_DIFF_TREES to change how many trees are made.

#[path = "common/temp.rs"]
mod temp;

use std::collections::BTreeMap;
use std::fs::{File, FileTimes, OpenOptions};
use std::io::Write as _;
use std::os::windows::fs::{FileTimesExt, OpenOptionsExt};
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use dustpan_cli::{run, Env};
use dustpan_core::memory::index;
use dustpan_core::{ages, paths, pick::pick, sizes, table::shorten, Places, System};
use temp::{junction, Temp};

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len())]
    }
}

const TAG: &str = "Signature: 8a477f597d28d172789f06886806bc55\n# made by ";

fn project(random: &mut Random) -> Vec<(String, Vec<u8>)> {
    let templates: &[&[(&str, &str)]] = &[
        &[
            ("Cargo.toml", "x"),
            ("target/.rustc_info.json", "{}"),
            ("target/debug/a.exe", "MZ"),
        ],
        &[
            ("package.json", "{}"),
            ("package-lock.json", "{}"),
            ("node_modules/.package-lock.json", "{}"),
            ("node_modules/left/index.js", "x"),
        ],
        &[
            ("package.json", "{}"),
            ("yarn.lock", ""),
            ("node_modules/.yarn-integrity", "x"),
        ],
        &[
            ("resources/app/package.json", "{}"),
            ("resources/app/yarn.lock", ""),
            ("resources/app/node_modules/.modules.yaml", "x"),
        ],
        &[("__pycache__/m.cpython-39.pyc", "xxxx"), ("m.py", "x")],
        &[
            (".pytest_cache/CACHEDIR.TAG", "<tool>"),
            (".pytest_cache/v/ids", "[]"),
        ],
        &[(".ruff_cache/CACHEDIR.TAG", "not a tag"), (".ruff_cache/x", "x")],
        &[
            ("app.csproj", "<p/>"),
            ("obj/project.assets.json", "{}"),
            ("obj/Debug/a.dll", "MZ"),
        ],
        &[("pom.xml", "<p/>"), ("target/maven-status/x", "x")],
        &[
            ("package.json", "{}"),
            (".next/BUILD_ID", "1"),
            (".next/server/a.js", "x"),
        ],
        &[
            ("requirements.txt", "six"),
            (".venv/pyvenv.cfg", "home = x"),
            (".venv/Lib/site-packages/six.py", "x"),
        ],
        &[
            ("pyproject.toml", ""),
            ("env/pyvenv.cfg", ""),
            ("env/Scripts/python.exe", "MZ"),
            ("env/.gitignore", "*"),
        ],
        &[
            ("Assets/a", "x"),
            ("ProjectSettings/b", "x"),
            ("Library/ArtifactDB", "x"),
        ],
        &[("game.uproject", "{}"), ("Intermediate/Build/a.obj", "x")],
        &[
            ("out-1/CACHEDIR.TAG", "<cargo>"),
            ("out-1/.rustc_info.json", "{}"),
            ("out-1/release/.cargo-lock", ""),
        ],
        &[
            ("out-2/CACHEDIR.TAG", "<cargo>"),
            ("out-2/.rustc_info.json", "{}"),
            ("out-2/thumbv7em-none-eabi/x", "x"),
        ],
        &[
            ("CMakeLists.txt", "x"),
            (
                "build/CMakeCache.txt",
                "A=B\nCMAKE_HOME_DIRECTORY:INTERNAL=<home>\n",
            ),
            ("build/CMakeFiles/x", "x"),
            ("build/app.dir/o", "x"),
            ("build/sub/cmake_install.cmake", "x"),
        ],
    ];
    random
        .pick(templates)
        .iter()
        .map(|&(path, data)| {
            let data = match data {
                "<cargo>" => format!("{TAG}cargo"),
                "<tool>" => format!("{TAG}a tool"),
                other => other.to_string(),
            };
            (path.to_string(), data.into_bytes())
        })
        .collect()
}

const EXTRA: &[&str] = &[
    "notes.txt",
    ".dustpan-keep",
    ".DUSTPAN-KEEP.txt",
    "mine/thesis.docx",
    "CMakeLists.txt",
    "x.pyc",
    "sub/.git/HEAD",
    "bare.git/HEAD",
    "bare.git/objects/a",
    "bare.git/refs/b",
    "ünï/日本.txt",
    "a b/c",
    "Cargo.toml",
    "package.json",
    "setup.py",
    "yarn.lock",
    "pyvenv.cfg",
    ".cargo-lock",
    "debug/y",
    "node_modules/z",
    ".git/config",
    "big.bin",
];

const PLACES: &[&str] = &[
    "w",
    "w/a",
    "w/b/c",
    "code",
    "Documents",
    "Documents/p",
    ".hidden",
    "work/.old",
    "UPPER/Lower",
    "ünï",
    "w/resources/app",
];

const HOMES: &[&[(&str, &str)]] = &[
    &[
        ("AppData/Local/Temp/old/x", "x"),
        ("AppData/Local/Temp/old.tmp", "x"),
    ],
    &[
        ("AppData/Local/Temp/repo/.git/HEAD", "x"),
        ("AppData/Local/Temp/other/a/b", "x"),
    ],
    &[
        ("AppData/Local/CrashDumps/a.exe.1.dmp", "MDMP...."),
        ("AppData/Local/CrashDumps/no.dmp", "text"),
    ],
    &[
        ("Downloads/app-setup.exe", "MZ.."),
        ("Downloads/tool.exe", "MZ.."),
        ("Downloads/x.msi", "MZ.."),
    ],
    &[
        ("AppData/Local/npm-cache/_cacache/content-v2/a", "x"),
        ("AppData/Local/npm-cache/_cacache/index-v5/b", "x"),
    ],
    &[
        (".cargo/registry/index/x", "x"),
        (
            ".cargo/registry/cache/index.crates.io-1949cf8c6b5b557f/a.crate",
            "x",
        ),
    ],
    &[
        (".cargo/registry/index/x", "x"),
        (".cargo/registry/src/mine/a.rs", "x"),
    ],
    &[
        ("AppData/Local/pip/Cache/http/a", "xxxxxxxx"),
        ("AppData/Local/uv/cache/b", "x"),
    ],
];

/// Days; kept clear of the limits of 7, 30 and 90 days.
const AGES: &[u64] = &[0, 2, 10, 45, 120, 400, 800];

fn set_age(path: &str, days: u64) {
    let then = SystemTime::now() - Duration::from_secs(days * 86400 + if days > 0 { 7200 } else { 0 });
    let times = FileTimes::new().set_modified(then).set_created(then);
    // Only the right to write attributes, and folders too.
    let file: std::io::Result<File> = OpenOptions::new()
        .access_mode(0x100)
        .custom_flags(0x0220_0000)
        .open(paths::wide(path));
    file.unwrap().set_times(times).unwrap();
}

/// Everything below a folder, the inside of a folder before the folder. No links.
fn everything(folder: &str, out: &mut Vec<(String, bool)>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{folder}\\{}", entry.file_name().into_string().unwrap());
        let kind = entry.file_type().unwrap();
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            everything(&path, out);
        }
        out.push((path, kind.is_dir()));
    }
}

/// Make one home folder and return the paths worth asking `why` about.
fn make(temp: &Temp, number: usize, random: &mut Random) -> (String, Vec<String>) {
    let home = temp.folder(&format!("t{number}\\sam"));
    let mut wanted: Vec<(String, Vec<u8>)> = Vec::new();
    let mut asked = Vec::new();
    let mut tracked_by = Vec::new();
    for _ in 0..1 + random.below(4) {
        let place = *random.pick(PLACES);
        let mut these = project(random);
        if random.chance(25) {
            these.remove(random.below(these.len()));
        }
        if random.chance(45) && !these.is_empty() {
            for _ in 0..1 + random.below(2) {
                let beside = random.pick(&these).0.clone();
                let folder = beside
                    .rsplit_once('/')
                    .map_or_else(String::new, |(f, _)| format!("{f}/"));
                these.push((format!("{folder}{}", random.pick(EXTRA)), b"x".to_vec()));
            }
        }
        for (path, _) in &these {
            let parts: Vec<&str> = path.split('/').collect();
            for end in 1..parts.len() {
                asked.push(format!("{place}/{}", parts[..end].join("/")));
            }
        }
        if random.chance(20) && !these.is_empty() {
            tracked_by.push((place, random.pick(&these).0.clone()));
        }
        wanted.extend(these.into_iter().map(|(p, c)| (format!("{place}/{p}"), c)));
    }
    for _ in 0..random.below(4) {
        let these = random.pick(HOMES);
        wanted.extend(these.iter().map(|(p, c)| (p.to_string(), c.as_bytes().to_vec())));
    }
    for (path, mut data) in wanted {
        let full = format!("{home}\\{}", path.replace('/', "\\"));
        if data.windows(6).any(|w| w == b"<home>") {
            let source = match random.below(4) {
                0 => paths::parent(&paths::parent(&full)),
                1 => paths::parent(&full),
                2 => format!("{home}\\gone"),
                _ => home.clone(),
            };
            data = String::from_utf8(data)
                .unwrap()
                .replace("<home>", &source.replace('\\', "/"))
                .into_bytes();
        }
        if path.ends_with("big.bin") {
            data = vec![0; 11 << 20];
        }
        // A file and a folder of one name cannot both be; the first one stays.
        if std::fs::create_dir_all(paths::parent(&full)).is_ok() && !std::path::Path::new(&full).exists() {
            std::fs::write(&full, data).unwrap();
        }
    }
    for (place, file) in tracked_by {
        let top = place.split('/').next().unwrap();
        let name = format!("{place}/{file}");
        let name = name.strip_prefix(&format!("{top}/")).unwrap();
        let mut data = index(&[name, "readme"], 2 + random.below(3) as u32, &[]);
        if random.chance(10) {
            data.truncate(data.len() - 3);
        }
        let dot = format!("{home}\\{top}\\.git");
        if std::fs::create_dir_all(&dot).is_ok() {
            let at = if random.chance(90) { "index" } else { "HEAD" };
            std::fs::write(format!("{dot}\\{at}"), data).unwrap();
        }
    }
    let mut all = Vec::new();
    everything(&home, &mut all);
    let folders: Vec<&String> = all.iter().filter(|(_, folder)| *folder).map(|(p, _)| p).collect();
    if random.chance(10) && !folders.is_empty() {
        let target = (*random.pick(&folders)).clone();
        let door = format!("{}\\door", random.pick(&folders));
        if !std::path::Path::new(&door).exists() {
            junction(&target, &door);
        }
    }
    // Ages go on last, the inside first: writing a file changes its folder.
    let usual = *random.pick(AGES);
    let mut all = Vec::new();
    everything(&home, &mut all);
    for (path, _) in &all {
        set_age(
            path,
            if random.chance(12) {
                *random.pick(AGES)
            } else {
                usual
            },
        );
    }
    set_age(&home, usual);
    (home, asked)
}

fn ours(home: &str, words: &[String]) -> (u8, String) {
    let found = Places {
        profile: home.to_string(),
        local: format!("{home}\\AppData\\Local"),
        keep: vec![
            ("profile".into(), home.into()),
            ("documents".into(), format!("{home}\\Documents")),
        ],
        data: vec![format!("{home}\\AppData")],
        downloads: format!("{home}\\Downloads"),
        ..Places::default()
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(
        words,
        Env {
            places: &|| Ok(found.clone()),
            out: &mut out,
            err: &mut err,
            input: &mut || None,
            console: false,
            progress: false,
            hands: &System,
            cancel: &AtomicBool::new(false),
        },
    );
    (
        code,
        String::from_utf8(out).unwrap() + &String::from_utf8(err).unwrap(),
    )
}

fn our_text(value: &str) -> Vec<String> {
    let flag = |b: bool| if b { "True" } else { "False" }.to_string();
    let number = |n: Option<u64>| n.map_or_else(|| "refused".into(), |n| n.to_string());
    let chosen = pick(value, 9).map_or_else(
        |_| "refused".into(),
        |v| v.iter().map(usize::to_string).collect::<Vec<_>>().join(" "),
    );
    vec![
        paths::tidy(value),
        flag(paths::odd(value)),
        paths::depth(value).to_string(),
        flag(paths::lettered(value)),
        paths::parent(value),
        paths::name(value).to_string(),
        paths::join("C:\\a\\b", value),
        paths::key(value),
        flag(paths::within(value, "D:\\a")),
        number(sizes::read(value)),
        number(ages::read(value)),
        chosen,
        shorten(value, 8),
    ]
}

fn strange_text(random: &mut Random) -> String {
    let pieces = [
        "C:", "d:", "D:\\", "\\", "\\\\", "/", ".", "..", "a", "B", " ", "  ", "con", "nul", "com1", "lpt",
        ":", "*", "?", "server", "UNC", "1", "2", "12", "-", ",", "k", "kb", "M", "w", "y", "d", "ä", "ß",
        "Σ", "İ", "\t", "0",
    ];
    (0..random.below(9)).map(|_| *random.pick(&pieces)).collect()
}

#[test]
fn says_what_the_reference_says() {
    let Some(reference) = std::env::var_os("DUSTPAN_REFERENCE") else {
        eprintln!("skipped: DUSTPAN_REFERENCE is not set");
        return;
    };
    let trees: usize = std::env::var("DUSTPAN_DIFF_TREES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(400);
    let temp = Temp::new();
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let words = |list: &[&str]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
    let mut commands: Vec<(String, Vec<String>)> = Vec::new();
    for number in 0..trees {
        let (home, asked) = make(&temp, number, &mut random);
        commands.push((home.clone(), words(&["scan", "--min", "0", "--each"])));
        commands.push((home.clone(), words(&["scan", "--min", "0"])));
        commands.push((
            home.clone(),
            words(&["scan", &home, "--min", "0", "--older", "30d"]),
        ));
        for _ in 0..6 {
            if !asked.is_empty() {
                let path = format!("{home}\\{}", random.pick(&asked).replace('/', "\\"));
                commands.push((home.clone(), words(&["why", &path])));
            }
        }
        for name in [
            "AppData\\Local\\Temp\\old",
            "AppData\\Local\\Temp\\repo",
            "Downloads\\app-setup.exe",
            "w",
        ] {
            if random.chance(30) {
                commands.push((home.clone(), words(&["why", &format!("{home}\\{name}")])));
            }
        }
    }
    let texts: Vec<String> = (0..20_000).map(|_| strange_text(&mut random)).collect();

    let job = serde_json::json!({ "commands": commands, "texts": texts }).to_string();
    let driver = concat!(env!("CARGO_MANIFEST_DIR"), "\\tests\\driver.py");
    let mut python = Command::new("python")
        .args(["-B", "-X", "utf8", driver])
        .arg(reference)
        .env("COLUMNS", "80")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python is needed for this test");
    let mut input = python.stdin.take().unwrap();
    let writer = std::thread::spawn(move || input.write_all(job.as_bytes()).unwrap());
    let out = python.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(out.status.success(), "the reference failed");
    let theirs: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();

    let mut wrong = Vec::new();
    let (mut may_go, mut stays, mut listed) = (0, 0, 0);
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for (i, (home, command)) in commands.iter().enumerate() {
        let (code, text) = ours(home, command);
        let their_code = theirs["commands"][i][0].as_u64().unwrap();
        let their_text = theirs["commands"][i][1].as_str().unwrap();
        may_go += usize::from(text.starts_with("It may go"));
        stays += usize::from(text.starts_with("It stays"));
        listed += usize::from(command[0] == "scan" && text.contains(" in all. "));
        for why in text.lines().filter_map(|line| line.strip_prefix("It stays: ")) {
            let why = why.rsplit_once(" (").map_or(why, |(why, _)| why);
            *reasons.entry(why.trim_end_matches('.').to_string()).or_default() += 1;
        }
        if u64::from(code) != their_code || text != their_text {
            let shown = |t: &str| t.replace(&temp.0, "<temp>");
            wrong.push(format!(
                "{}\n--- reference ({their_code})\n{}--- this ({code})\n{}",
                shown(&command.join(" ")),
                shown(their_text),
                shown(&text)
            ));
        }
    }
    for (i, value) in texts.iter().enumerate() {
        let mine = our_text(value);
        let their: Vec<String> = serde_json::from_value(theirs["texts"][i].clone()).unwrap();
        if mine != their {
            wrong.push(format!("{value:?}\n  reference {their:?}\n  this      {mine:?}"));
        }
    }
    println!(
        "{trees} trees, {} commands ({listed} scans with finds, {may_go} may go, {stays} stay), {} texts",
        commands.len(),
        texts.len()
    );
    println!("reasons seen: {reasons:#?}");
    let count = wrong.len();
    wrong.truncate(8);
    assert!(
        wrong.is_empty(),
        "{count} differ, the first:\n{}",
        wrong.join("\n")
    );
}
