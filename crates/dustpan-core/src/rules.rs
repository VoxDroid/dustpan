//! What may be cleaned, and the evidence each kind needs.
//!
//! A name alone is never enough: every rule also asks for evidence in or next to
//! the folder. Each rule names the page or the source it rests on.

use std::cell::OnceCell;
use std::io;
use std::sync::LazyLock;

use serde::{Serialize, Serializer};

use crate::disk::{Disk, Entry, Link};
use crate::examine::Evidence;
use crate::{paths, places::Places};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    /// Made again by the tool that made it.
    Safe,
    /// Probably not needed, but have a look first.
    Check,
}

#[derive(Debug)]
enum Test {
    Beside(&'static [&'static str]),
    Inside(&'static [&'static str]),
    BesideLike(&'static [&'static str]),
    NotPackaged,
    Only(&'static [&'static str]),
    Signed(&'static str),
    BesideFolder(&'static str),
    InsideFolder(&'static [&'static str]),
    Starts(&'static [u8]),
    Named(&'static [&'static str]),
    Installer,
    PlainFile,
    KnownFolders {
        names: &'static [&'static str],
        pattern: Option<fn(&str) -> bool>,
        mark: &'static str,
    },
    KnownFiles(&'static [&'static str]),
    NothingOlder(&'static str),
    CmakeHome,
    Registries,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Need {
    /// What must be there.
    pub text: String,
    /// What to say when it is not.
    pub lacking: String,
    #[serde(skip)]
    test: Test,
}

#[derive(Debug)]
pub struct Rule {
    pub key: &'static str,
    pub title: &'static str,
    /// Folder names it can apply to; empty means any.
    pub names: &'static [&'static str],
    pub needs: Vec<Need>,
    pub rebuild: &'static str,
    pub source: &'static str,
    pub level: Level,
    /// The one folder this rule is about.
    pub home: Option<fn(&Places) -> String>,
    /// Applies to the things directly in `home`, not to `home`.
    pub each: bool,
    /// Untouched for at least this long.
    pub days: u64,
    /// Many small ones, shown as one.
    pub together: bool,
}

impl Serialize for Rule {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut out = serializer.serialize_struct("Rule", 10)?;
        out.serialize_field("key", self.key)?;
        out.serialize_field("title", self.title)?;
        out.serialize_field("names", self.names)?;
        out.serialize_field("needs", &self.needs)?;
        out.serialize_field("rebuild", self.rebuild)?;
        out.serialize_field("source", self.source)?;
        out.serialize_field("level", &self.level)?;
        out.serialize_field("each", &self.each)?;
        out.serialize_field("days", &self.days)?;
        out.serialize_field("together", &self.together)?;
        out.end()
    }
}

impl Rule {
    pub fn fits(&self, name: &str) -> bool {
        self.names.is_empty() || self.names.contains(&name.to_lowercase().as_str())
    }

    /// The evidence, or the reason of the first piece that is not there.
    pub fn check(&self, look: &Look) -> io::Result<Result<Vec<Evidence>, String>> {
        let mut found = Vec::new();
        for need in &self.needs {
            match need.met(look)? {
                Some(evidence) => found.push(evidence),
                None => return Ok(Err(need.lacking.clone())),
            }
        }
        Ok(Ok(found))
    }

    /// The first piece of evidence that is not there.
    pub fn missing(&self, look: &Look) -> io::Result<Option<String>> {
        Ok(self.check(look)?.err())
    }

    /// True when all evidence is there. What cannot be read is no evidence.
    pub fn seen(&self, look: &Look) -> bool {
        matches!(self.check(look), Ok(Ok(_)))
    }
}

/// What there is to see around one path. Reads only what is asked for.
pub struct Look<'a> {
    pub disk: &'a dyn Disk,
    pub path: String,
    inside: OnceCell<Vec<Entry>>,
    beside: OnceCell<std::sync::Arc<Vec<Entry>>>,
}

impl std::fmt::Debug for Look<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Look")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl<'a> Look<'a> {
    pub fn new(disk: &'a dyn Disk, path: &str) -> Self {
        Look {
            disk,
            path: path.to_string(),
            inside: OnceCell::new(),
            beside: OnceCell::new(),
        }
    }

    pub(crate) fn already(
        disk: &'a dyn Disk,
        path: &str,
        inside: Vec<Entry>,
        beside: Option<std::sync::Arc<Vec<Entry>>>,
    ) -> Self {
        let look = Self::new(disk, path);
        let _ = look.inside.set(inside);
        if let Some(beside) = beside {
            let _ = look.beside.set(beside);
        }
        look
    }

    pub fn inside(&self) -> io::Result<&[Entry]> {
        if self.inside.get().is_none() {
            let found = self.disk.list(&self.path)?;
            let _ = self.inside.set(found);
        }
        Ok(self.inside.get().map_or(&[], Vec::as_slice))
    }

    pub fn beside(&self) -> io::Result<&[Entry]> {
        if self.beside.get().is_none() {
            let found = self.disk.list(&paths::parent(&self.path))?;
            let _ = self.beside.set(found.into());
        }
        Ok(self.beside.get().map_or(&[], |v| v.as_slice()))
    }

    pub(crate) fn into_inside(self) -> Vec<Entry> {
        self.inside.into_inner().unwrap_or_default()
    }
}

fn files(entries: &[Entry]) -> impl Iterator<Item = &Entry> + Clone {
    entries.iter().filter(|e| !e.folder && e.link == Link::Plain)
}

fn folders(entries: &[Entry]) -> impl Iterator<Item = &Entry> + Clone {
    entries.iter().filter(|e| e.folder && e.link == Link::Plain)
}

/// The first of the wanted names that is among these, as it is spelled there.
fn named<'e>(among: impl Iterator<Item = &'e Entry> + Clone, wanted: &[&str]) -> Option<&'e Entry> {
    wanted.iter().find_map(|name| {
        let name = name.to_lowercase();
        among.clone().find(|e| e.name.to_lowercase() == name)
    })
}

/// `*` and `?` as in `fnmatch`; none of the patterns here has brackets.
fn like(name: &str, pattern: &str) -> bool {
    let (name, pattern): (Vec<char>, Vec<char>) = (name.chars().collect(), pattern.chars().collect());
    let (mut n, mut p, mut back) = (0, 0, None);
    while n < name.len() {
        if p < pattern.len() && pattern[p] == '*' {
            back = Some((p, n));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == '?' || pattern[p] == name[n]) {
            (n, p) = (n + 1, p + 1);
        } else if let Some((star, from)) = back {
            (p, n) = (star + 1, from + 1);
            back = Some((star, from + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

fn like_any(name: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| like(name, &pattern.to_lowercase()))
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `(x86_64|i[56]86|aarch64|armv?\w*|thumb\w*|wasm32|riscv\w*)-[\w-]+`
fn target_triple(name: &str) -> bool {
    let Some((head, tail)) = name.split_once('-') else {
        return false;
    };
    let known = ["x86_64", "i586", "i686", "aarch64", "wasm32"].contains(&head)
        || ["arm", "thumb", "riscv"].iter().any(|p| head.starts_with(p)) && head.chars().all(word);
    known && !tail.is_empty() && tail.chars().all(|c| word(c) || c == '-')
}

/// `.*\.dir`
fn dir_folder(name: &str) -> bool {
    name.ends_with(".dir")
}

/// `[\w.-]+-[0-9a-f]{16}`, like index.crates.io-1949cf8c6b5b557f
fn registry(name: &str) -> bool {
    let bytes = name.as_bytes();
    let Some(cut) = bytes.len().checked_sub(17).filter(|&cut| cut > 0) else {
        return false;
    };
    bytes[cut] == b'-'
        && bytes[cut + 1..]
            .iter()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        && name[..cut].chars().all(|c| word(c) || c == '.' || c == '-')
}

/// The lines of a text, ended by any of the characters Python ends a line with.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| {
        matches!(
            c,
            '\n' | '\r' | '\x0b' | '\x0c' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    })
}

const SIGNATURE: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55";

fn seen(text: &str, file: Option<&Entry>) -> Option<Evidence> {
    Some(Evidence {
        text: text.to_string(),
        file: file.map(|e| e.name.clone()),
    })
}

impl Need {
    fn met(&self, look: &Look) -> io::Result<Option<Evidence>> {
        let text = self.text.as_str();
        let plain = |yes: bool| {
            yes.then(|| Evidence {
                text: text.to_string(),
                file: None,
            })
        };
        Ok(match self.test {
            Test::Beside(names) => named(files(look.beside()?), names).and_then(|e| seen(text, Some(e))),
            Test::Inside(names) => named(files(look.inside()?), names).and_then(|e| seen(text, Some(e))),
            Test::BesideFolder(name) => {
                named(folders(look.beside()?), &[name]).and_then(|e| seen(text, Some(e)))
            }
            Test::InsideFolder(names) => {
                named(folders(look.inside()?), names).and_then(|e| seen(text, Some(e)))
            }
            Test::BesideLike(patterns) => files(look.beside()?)
                .find(|e| like_any(&e.name.to_lowercase(), patterns))
                .and_then(|e| seen(text, Some(e))),
            Test::NotPackaged => plain(!paths::key(&paths::parent(&look.path)).ends_with("\\resources\\app")),
            Test::Only(patterns) => {
                let inside = look.inside()?;
                plain(
                    !inside.is_empty()
                        && inside.iter().all(|e| {
                            !e.folder
                                && e.link == Link::Plain
                                && patterns.iter().any(|p| like(&e.name.to_lowercase(), p))
                        }),
                )
            }
            Test::Signed(by) => match named(files(look.inside()?), &["cachedir.tag"]) {
                None => None,
                Some(tag) => {
                    let data = look.disk.read(&paths::join(&look.path, "CACHEDIR.TAG"), 400)?;
                    let by = by.as_bytes();
                    (data.starts_with(SIGNATURE)
                        && (by.is_empty() || data.windows(by.len()).any(|w| w == by)))
                    .then(|| seen(text, Some(tag)))
                    .flatten()
                }
            },
            Test::Starts(magic) => (look.disk.read(&look.path, magic.len())? == magic).then(|| Evidence {
                text: text.to_string(),
                file: Some(paths::name(&look.path).to_string()),
            }),
            Test::Named(patterns) => {
                let name = paths::name(&look.path).to_lowercase();
                plain(patterns.iter().any(|p| like(&name, p)))
            }
            Test::Installer => {
                let magic: &[u8] = if look.path.to_lowercase().ends_with(".msi") {
                    b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1"
                } else {
                    b"MZ"
                };
                (look.disk.read(&look.path, magic.len())? == magic).then(|| Evidence {
                    text: text.to_string(),
                    file: Some(paths::name(&look.path).to_string()),
                })
            }
            Test::PlainFile => plain(
                look.disk
                    .look(&look.path)?
                    .is_some_and(|e| !e.folder && e.link == Link::Plain),
            ),
            Test::KnownFolders { names, pattern, mark } => plain(known_folders(look, names, pattern, mark)?),
            Test::KnownFiles(patterns) => plain(files(look.inside()?).all(|e| {
                let name = e.name.to_lowercase();
                patterns.iter().chain(&[".dustpan-keep*"]).any(|p| like(&name, p))
            })),
            Test::NothingOlder(name) => {
                let inside = look.inside()?;
                let first = inside
                    .iter()
                    .filter(|e| e.name.to_lowercase() == name)
                    .map(|e| e.born)
                    .reduce(f64::min)
                    .unwrap_or(0.0);
                plain(inside.iter().all(|e| e.born >= first - 60.0))
            }
            Test::CmakeHome => cmake_home(look)?.then(|| Evidence {
                text: text.to_string(),
                file: Some("CMakeCache.txt".into()),
            }),
            Test::Registries => {
                let inside = look.inside()?;
                plain(
                    !inside.is_empty()
                        && inside
                            .iter()
                            .all(|e| e.folder && e.link == Link::Plain && registry(&e.name)),
                )
            }
        })
    }
}

fn known_folders(
    look: &Look,
    names: &[&str],
    pattern: Option<fn(&str) -> bool>,
    mark: &str,
) -> io::Result<bool> {
    for folder in folders(look.inside()?) {
        let name = folder.name.to_lowercase();
        if names.contains(&name.as_str()) || pattern.is_some_and(|fits| fits(&name)) {
            continue;
        }
        if mark.is_empty() {
            return Ok(false);
        }
        let there = look.disk.list(&paths::join(&look.path, &name))?;
        let has = |wanted: &str| files(&there).any(|e| e.name.to_lowercase() == wanted);
        if !has(mark) || has("cmakelists.txt") {
            return Ok(false);
        }
    }
    Ok(true)
}

/// CMakeCache.txt says the sources are in another folder that still exists.
fn cmake_home(look: &Look) -> io::Result<bool> {
    let data = look
        .disk
        .read(&paths::join(&look.path, "CMakeCache.txt"), 1 << 20)?;
    let text = String::from_utf8_lossy(&data);
    let Some(home) = lines(&text).find_map(|line| line.strip_prefix("CMAKE_HOME_DIRECTORY:INTERNAL=")) else {
        return Ok(false);
    };
    let home = paths::tidy(home);
    let found = if paths::lettered(&home) {
        look.disk.look(&paths::join(&home, "CMakeLists.txt"))?
    } else {
        None
    };
    let here_too = files(look.inside()?).any(|e| e.name.to_lowercase() == "cmakelists.txt");
    if found.is_none_or(|found| found.folder) || here_too {
        return Ok(false);
    }
    // The same folder can have two spellings, so ask the disk which folder it is.
    let here = look.disk.identity(&look.path)?;
    for folder in std::iter::once(home.clone()).chain(paths::above(&home)) {
        if look.disk.identity(&folder)? == here {
            return Ok(false);
        }
    }
    Ok(true)
}

fn need(text: impl Into<String>, lacking: &str, test: Test) -> Need {
    let text = text.into();
    let lacking = if lacking.is_empty() {
        format!("no {text}")
    } else {
        lacking.to_string()
    };
    Need { text, lacking, test }
}

fn beside(names: &'static [&'static str]) -> Need {
    need(
        format!("{} next to it", names.join(" or ")),
        "",
        Test::Beside(names),
    )
}

fn inside(names: &'static [&'static str]) -> Need {
    need(format!("{} in it", names.join(" or ")), "", Test::Inside(names))
}

fn beside_like(patterns: &'static [&'static str]) -> Need {
    need(
        format!("{} next to it", patterns.join(" or ")),
        "",
        Test::BesideLike(patterns),
    )
}

fn not_packaged() -> Need {
    need(
        "a project around it",
        "part of an installed program",
        Test::NotPackaged,
    )
}

fn only(patterns: &'static [&'static str]) -> Need {
    let all = patterns.join(" and ");
    need(
        format!("nothing in it but {all}"),
        &format!("something else in it than {all}"),
        Test::Only(patterns),
    )
}

fn signed(by: &'static str) -> Need {
    let from = if by.is_empty() {
        String::new()
    } else {
        format!(" from {by}")
    };
    need(
        format!("a valid CACHEDIR.TAG{from} in it"),
        &format!("no valid CACHEDIR.TAG{from} in it"),
        Test::Signed(by),
    )
}

fn beside_folder(name: &'static str) -> Need {
    let lacking = format!("no folder {name} next to it");
    need(
        format!("a folder {name} next to it"),
        &lacking,
        Test::BesideFolder(name),
    )
}

fn inside_folder(names: &'static [&'static str]) -> Need {
    let names_read = names.join(" or ");
    let lacking = format!("no folder {names_read} in it");
    need(
        format!("a folder {names_read} in it"),
        &lacking,
        Test::InsideFolder(names),
    )
}

fn starts(magic: &'static [u8], what: &str) -> Need {
    need(what, "", Test::Starts(magic))
}

fn called(patterns: &'static [&'static str]) -> Need {
    need(
        format!("a name like {}", patterns.join(" or ")),
        "",
        Test::Named(patterns),
    )
}

fn installer() -> Need {
    need("a real installer", "", Test::Installer)
}

fn plain_file() -> Need {
    need("a plain file", "", Test::PlainFile)
}

fn known(names: &'static [&'static str], pattern: Option<fn(&str) -> bool>, mark: &'static str) -> Need {
    need(
        "only folders that the tool makes",
        "a folder in it that the tool did not make",
        Test::KnownFolders { names, pattern, mark },
    )
}

fn known_files(patterns: &'static [&'static str]) -> Need {
    need(
        "only files that the tool makes",
        "a file in it that the tool did not make",
        Test::KnownFiles(patterns),
    )
}

fn nothing_older(name: &'static str) -> Need {
    need(
        "nothing in it from before the build",
        "something in it from before the build",
        Test::NothingOlder(name),
    )
}

fn cmake() -> Need {
    need(
        "a CMakeCache.txt whose sources are elsewhere",
        "",
        Test::CmakeHome,
    )
}

fn registries() -> Need {
    need(
        "nothing in it but folders of registries",
        "something else in it than folders of registries",
        Test::Registries,
    )
}

fn rule(
    key: &'static str,
    title: &'static str,
    names: &'static [&'static str],
    needs: Vec<Need>,
    rebuild: &'static str,
    source: &'static str,
) -> Rule {
    Rule {
        key,
        title,
        names,
        needs,
        rebuild,
        source,
        level: Level::Safe,
        home: None,
        each: false,
        days: 0,
        together: false,
    }
}

const NPM_LOCK: &str = "https://docs.npmjs.com/cli/v11/configuring-npm/package-lock-json";
const CARGO_CLEAN: &str = "https://doc.rust-lang.org/cargo/commands/cargo-clean.html";
const CARGO_HOME: &str = "https://doc.rust-lang.org/cargo/guide/cargo-home.html";

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    vec![
        rule(
            "rust-target",
            "Rust build",
            &["target"],
            vec![beside(&["Cargo.toml"]), inside(&[".rustc_info.json"])],
            "cargo build",
            CARGO_CLEAN,
        ),
        rule(
            "node-modules",
            "npm packages",
            &["node_modules"],
            vec![
                beside(&["package.json"]),
                beside(&[
                    "package-lock.json",
                    "npm-shrinkwrap.json",
                    "yarn.lock",
                    "pnpm-lock.yaml",
                ]),
                inside(&[".package-lock.json", ".yarn-integrity", ".modules.yaml"]),
                not_packaged(),
            ],
            "npm ci, yarn install --frozen-lockfile or pnpm install",
            NPM_LOCK,
        ),
        Rule {
            together: true,
            ..rule(
                "python-bytecode",
                "Python bytecode",
                &["__pycache__"],
                vec![only(&["*.pyc"])],
                "Python writes it again by itself",
                "https://docs.python.org/3/tutorial/modules.html",
            )
        },
        Rule {
            together: true,
            ..rule(
                "python-tools",
                "Python tool cache",
                &[".pytest_cache", ".mypy_cache", ".ruff_cache", ".tox"],
                vec![signed("")],
                "the next run makes it again, slower once",
                "https://docs.pytest.org/en/stable/how-to/cache.html",
            )
        },
        rule(
            "dotnet-obj",
            ".NET obj",
            &["obj"],
            vec![
                beside_like(&["*.csproj", "*.fsproj", "*.vbproj"]),
                inside(&["project.assets.json"]),
            ],
            "dotnet build",
            "https://learn.microsoft.com/en-us/nuget/consume-packages/package-restore",
        ),
        rule(
            "maven-target",
            "Maven build",
            &["target"],
            vec![
                beside(&["pom.xml"]),
                inside_folder(&["maven-status", "maven-archiver"]),
            ],
            "mvn package",
            "https://maven.apache.org/plugins/maven-clean-plugin/",
        ),
        rule(
            "next-build",
            "Next.js build",
            &[".next"],
            vec![
                beside(&["package.json"]),
                inside(&["build-manifest.json", "BUILD_ID"]),
            ],
            "next build",
            "https://nextjs.org/docs/app/api-reference/config/next-config-js/distDir",
        ),
        Rule {
            level: Level::Check,
            ..rule(
                "python-venv",
                "Python venv",
                &[".venv", "venv", "env"],
                vec![
                    inside(&["pyvenv.cfg"]),
                    beside(&["requirements.txt", "pyproject.toml", "setup.py", "Pipfile"]),
                    known(
                        &["lib", "lib64", "scripts", "include", "share", "etc", "bin"],
                        None,
                        "",
                    ),
                    known_files(&[
                        "pyvenv.cfg",
                        ".gitignore",
                        "cachedir.tag",
                        ".lock",
                        "pip-selfcheck.json",
                    ]),
                ],
                "python -m venv, then install the requirements",
                "https://docs.python.org/3/library/venv.html",
            )
        },
        Rule {
            level: Level::Check,
            ..rule(
                "unity-library",
                "Unity Library",
                &["library"],
                vec![
                    beside_folder("Assets"),
                    beside_folder("ProjectSettings"),
                    inside(&["ArtifactDB"]),
                ],
                "open the project in Unity; importing everything again can take hours",
                "https://docs.unity.com/en-us/engine/6000.0/manual/get-started/project-configuration/default-directories",
            )
        },
        Rule {
            level: Level::Check,
            ..rule(
                "unreal-intermediate",
                "Unreal Intermediate",
                &["intermediate"],
                vec![beside_like(&["*.uproject"])],
                "open or build the project",
                "https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-directory-structure",
            )
        },
        Rule {
            level: Level::Check,
            ..rule(
                "cargo-elsewhere",
                "Rust build",
                &[],
                vec![
                    inside(&[".rustc_info.json"]),
                    signed("cargo"),
                    known(
                        &["debug", "release", "doc", "tmp", "package"],
                        Some(target_triple),
                        ".cargo-lock",
                    ),
                    known_files(&[
                        ".rustc_info.json",
                        "cachedir.tag",
                        ".cargo-lock",
                        ".future-incompat-report.json",
                    ]),
                ],
                "cargo build",
                CARGO_CLEAN,
            )
        },
        Rule {
            level: Level::Check,
            ..rule(
                "cmake-build",
                "CMake build",
                &[],
                vec![
                    inside(&["CMakeCache.txt"]),
                    inside_folder(&["CMakeFiles"]),
                    cmake(),
                    known(
                        &[
                            "cmakefiles",
                            "_deps",
                            "testing",
                            "debug",
                            "release",
                            "relwithdebinfo",
                            "minsizerel",
                            "x64",
                            "win32",
                            ".cmake",
                        ],
                        Some(dir_folder),
                        "cmake_install.cmake",
                    ),
                    nothing_older("cmakefiles"),
                ],
                "cmake -S <sources> -B <this folder>",
                "https://cmake.org/cmake/help/latest/manual/cmake.1.html",
            )
        },
        Rule {
            level: Level::Check,
            home: Some(Places::temp),
            each: true,
            days: 7,
            together: true,
            ..rule(
                "old-temp",
                "temp files",
                &[],
                vec![],
                "from the Recycle Bin, should a program still want it",
                "https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cleanmgr",
            )
        },
        Rule {
            level: Level::Check,
            home: Some(|places| paths::join(&places.local, "CrashDumps")),
            each: true,
            days: 7,
            together: true,
            ..rule(
                "crash-dumps",
                "crash dump",
                &[],
                vec![
                    called(&["*.dmp"]),
                    plain_file(),
                    starts(b"MDMP", "a real minidump"),
                ],
                "from the Recycle Bin; it only helps to find out why something crashed",
                "https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps",
            )
        },
        Rule {
            level: Level::Check,
            home: Some(|places| places.downloads.clone()),
            each: true,
            days: 90,
            ..rule(
                "old-installer",
                "old installer",
                &[],
                vec![
                    called(&["*.msi", "*setup*.exe", "*installer*.exe"]),
                    plain_file(),
                    installer(),
                ],
                "download it again",
                "https://learn.microsoft.com/en-us/windows/win32/msi/windows-installer-portal",
            )
        },
        Rule {
            home: Some(|places| paths::join(&paths::join(&places.local, "npm-cache"), "_cacache")),
            ..rule(
                "npm-cache",
                "npm cache",
                &[],
                vec![inside_folder(&["content-v2"]), inside_folder(&["index-v5"])],
                "npm downloads what it needs",
                "https://docs.npmjs.com/cli/v11/commands/npm-cache",
            )
        },
        Rule {
            home: Some(|places| paths::join(&places.profile, ".cargo\\registry\\cache")),
            ..rule(
                "cargo-registry-cache",
                "crate downloads",
                &[],
                vec![beside_folder("index"), registries()],
                "cargo downloads what it needs",
                CARGO_HOME,
            )
        },
        Rule {
            home: Some(|places| paths::join(&places.profile, ".cargo\\registry\\src")),
            ..rule(
                "cargo-registry-src",
                "unpacked crates",
                &[],
                vec![beside_folder("index"), registries()],
                "cargo unpacks what it needs",
                CARGO_HOME,
            )
        },
    ]
});

/// Every rule there is, in the order they are asked.
pub fn rules() -> &'static [Rule] {
    &RULES
}

pub fn by_key(key: &str) -> Option<&'static Rule> {
    rules().iter().find(|rule| rule.key == key)
}
