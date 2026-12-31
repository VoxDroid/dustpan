//! Deleting for good. Everything here happens in temporary folders.

#[path = "common/temp.rs"]
mod temp;

use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicBool, Ordering};

use dustpan_core::recycle::{Hands, RecycleError};
use dustpan_core::remove::{RemoveError, aside_name, remove};
use dustpan_core::{Disk, RealDisk, System, paths};
use temp::{Temp, exists, junction};

type Hook = Box<dyn Fn(&str) -> io::Result<()> + Sync>;

/// The real hands, with something in the way.
#[derive(Default)]
struct Meddling {
    rename: Option<Hook>,
    after_rename: Option<Hook>,
    everything: Option<Hook>,
    delete: Option<Hook>,
}

impl Hands for Meddling {
    fn elevated(&self) -> bool {
        false
    }
    fn recycle(&self, _: &str, _: &AtomicBool) -> Result<String, RecycleError> {
        unreachable!("nothing here recycles")
    }
    fn exists(&self, path: &str) -> bool {
        System.exists(path)
    }
    fn create_folder(&self, path: &str) -> io::Result<()> {
        System.create_folder(path)
    }
    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        if let Some(hook) = &self.rename {
            hook(from)?;
        }
        System.rename(from, to)?;
        self.after_rename.as_ref().map_or(Ok(()), |hook| hook(to))
    }
    fn remove_empty_folder(&self, path: &str) -> io::Result<()> {
        System.remove_empty_folder(path)
    }
    fn delete(&self, path: &str, folder: bool) -> io::Result<()> {
        if let Some(hook) = &self.delete {
            hook(path)?;
        }
        System.delete(path, folder)
    }
    fn everything(&self, top: &str) -> io::Result<Vec<(String, bool)>> {
        if let Some(hook) = &self.everything {
            hook(top)?;
        }
        System.everything(top)
    }
    fn is_busy(&self, path: &str) -> bool {
        System.is_busy(path)
    }
}

/// `top\goes\sub\file`
fn setup() -> (Temp, String) {
    let top = Temp::new();
    top.write("goes\\sub\\file", b"x");
    let goes = top.path("goes");
    (top, goes)
}

fn gone_with(hands: &dyn Hands, path: &str, cancel: &AtomicBool) -> Result<(), RemoveError> {
    let identity = RealDisk::new().identity(path).unwrap();
    let aside = aside_name(path).unwrap();
    remove(hands, &RealDisk::new(), path, &aside, identity, cancel)
}

fn gone(path: &str) -> Result<(), RemoveError> {
    let mut tries = 0;
    loop {
        match gone_with(&System, path, &AtomicBool::new(false)) {
            // A virus scanner may hold a new file for a moment.
            Err(RemoveError::NotRemoved(why)) if tries < 3 => {
                eprintln!("again: {why}");
                std::thread::sleep(std::time::Duration::from_millis(200));
                tries += 1;
            }
            other => return other,
        }
    }
}

#[test]
fn only_what_was_asked() {
    let (top, goes) = setup();
    top.write("stays\\file", b"x");
    gone(&goes).unwrap();
    assert_eq!(top.names(""), ["stays"]);
}

#[test]
fn one_file() {
    let (top, _) = setup();
    gone(&top.write("goes\\single", b"x")).unwrap();
    assert_eq!(top.names("goes"), ["sub"]);
}

#[test]
fn what_a_junction_points_to_stays() {
    let (top, goes) = setup();
    let kept = top.write("stays\\file", b"x");
    junction(&top.path("stays"), &top.path("goes\\sub\\door"));
    top.folder("nowhere");
    junction(&top.path("nowhere"), &top.path("goes\\broken"));
    std::fs::remove_dir(top.path("nowhere")).unwrap();
    gone(&goes).unwrap();
    assert!(!exists(&goes));
    assert!(exists(&kept));
}

#[test]
fn what_a_symlink_points_to_stays() {
    let (top, goes) = setup();
    let kept = top.write("stays\\file", b"x");
    let made = std::os::windows::fs::symlink_file(&kept, top.path("goes\\link"))
        .and_then(|()| std::os::windows::fs::symlink_dir(top.path("stays"), top.path("goes\\folder")));
    if made.is_err() {
        eprintln!("skipped: symlinks are not allowed here");
        return;
    }
    gone(&goes).unwrap();
    assert!(exists(&kept));
}

#[test]
fn read_only_files_and_their_other_names() {
    let (top, goes) = setup();
    let kept = top.write("stays\\file", b"x");
    std::fs::hard_link(&kept, top.path("goes\\same")).unwrap();
    let mut mode = std::fs::metadata(&kept).unwrap().permissions();
    mode.set_readonly(true);
    std::fs::set_permissions(&kept, mode.clone()).unwrap();
    gone(&goes).unwrap();
    assert!(!exists(&goes));
    assert!(
        std::fs::metadata(&kept).unwrap().permissions().readonly(),
        "the mark stays on the other name"
    );
    #[allow(clippy::permissions_set_readonly_false)]
    mode.set_readonly(false);
    std::fs::set_permissions(&kept, mode).unwrap();
}

#[test]
fn a_running_program_stays_whole() {
    let (top, goes) = setup();
    let program = top.path("goes\\waiting.exe.old");
    let system = std::env::var("SystemRoot").unwrap();
    std::fs::copy(format!("{system}\\System32\\more.com"), &program).unwrap();
    let mut running = std::process::Command::new(&program)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let answer = gone_with(&System, &goes, &AtomicBool::new(false));
    let inside = top.names("goes");
    drop(running.stdin.take());
    running.wait().unwrap();
    assert!(matches!(answer, Err(RemoveError::NotRemoved(_))), "{answer:?}");
    assert_eq!(inside, ["sub", "waiting.exe.old"]);
    gone(&goes).unwrap();
    assert!(!exists(&goes));
}

#[test]
fn very_deep_folders() {
    let (_top, goes) = setup();
    let mut path = paths::wide(&goes);
    for _ in 0..1200 {
        path.push_str("\\d");
        std::fs::create_dir(&path).unwrap();
    }
    gone(&goes).unwrap();
    assert!(!exists(&goes));
}

#[test]
fn long_paths() {
    let (_top, goes) = setup();
    let deep = format!("{goes}\\{}", ["folder-with-a-long-name"; 14].join("\\"));
    std::fs::create_dir_all(paths::wide(&deep)).unwrap();
    gone(&goes).unwrap();
    assert!(!exists(&goes));
}

#[test]
fn a_folder_name_does_not_make_a_program() {
    let (top, goes) = setup();
    let path = top.write("goes\\shop.com.au\\notes.txt", b"x");
    let mut mode = std::fs::metadata(&path).unwrap().permissions();
    mode.set_readonly(true);
    std::fs::set_permissions(&path, mode).unwrap();
    gone(&goes).unwrap();
    assert!(!exists(&goes));
}

#[test]
fn a_folder_in_use_stays_whole() {
    let (top, goes) = setup();
    // Shared for reading and writing only, as most programs open their files.
    let open = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(top.path("goes\\sub\\file"))
        .unwrap();
    let answer = gone_with(&System, &goes, &AtomicBool::new(false));
    drop(open);
    assert!(
        matches!(&answer, Err(RemoveError::NotRemoved(why)) if why.starts_with("in use")),
        "{answer:?}"
    );
    assert_eq!(
        (top.names(""), top.names("goes")),
        (vec!["goes".to_string()], vec!["sub".to_string()])
    );
}

#[test]
fn something_else_in_its_place() {
    let (top, goes) = setup();
    let before = RealDisk::new().identity(&goes).unwrap();
    std::fs::rename(&goes, top.path("moved")).unwrap();
    let kept = top.write("goes\\new", b"x");
    let aside = aside_name(&goes).unwrap();
    let answer = remove(
        &System,
        &RealDisk::new(),
        &goes,
        &aside,
        before,
        &AtomicBool::new(false),
    );
    assert!(matches!(answer, Err(RemoveError::NotRemoved(_))), "{answer:?}");
    assert!(exists(&kept));
}

#[test]
fn what_is_left_is_said() {
    let (top, goes) = setup();
    let stubborn: Hook = Box::new(|path| {
        if path.ends_with("file") {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            Ok(())
        }
    });
    let hands = Meddling {
        delete: Some(stubborn),
        ..Meddling::default()
    };
    let answer = gone_with(&hands, &goes, &AtomicBool::new(false));
    let left = top.names("");
    let Err(RemoveError::Partly(why)) = answer else {
        panic!("{answer:?}")
    };
    assert!(why.contains(&left[0]), "{why}");
}

/// A hook that presses Ctrl+C.
fn press(flag: &'static AtomicBool, then: io::Result<()>) -> Hook {
    let failing = then.is_err();
    Box::new(move |_| {
        flag.store(true, Ordering::SeqCst);
        if failing {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            Ok(())
        }
    })
}

#[test]
fn a_stop_says_what_is_left() {
    static FLAG: AtomicBool = AtomicBool::new(false);
    let (top, goes) = setup();
    let hands = Meddling {
        delete: Some(press(&FLAG, Ok(()))),
        ..Meddling::default()
    };
    let answer = gone_with(&hands, &goes, &FLAG);
    let left = top.names("");
    let Err(RemoveError::Stopped { message, done: false }) = answer else {
        panic!("{answer:?}")
    };
    assert!(message.contains(&left[0]), "{message}");
}

#[test]
fn a_stop_is_not_lost_behind_an_error() {
    static FLAG: AtomicBool = AtomicBool::new(false);
    let (_top, goes) = setup();
    let hands = Meddling {
        rename: Some(press(&FLAG, Err(io::ErrorKind::Other.into()))),
        ..Meddling::default()
    };
    let answer = gone_with(&hands, &goes, &FLAG);
    let Err(RemoveError::Stopped { message, .. }) = answer else {
        panic!("{answer:?}")
    };
    assert!(message.contains("in use"), "{message}");
    assert!(exists(&goes));
}

#[test]
fn a_stop_before_the_first_deletion_changes_nothing() {
    static FLAG: AtomicBool = AtomicBool::new(false);
    let (top, goes) = setup();
    let hands = Meddling {
        after_rename: Some(press(&FLAG, Ok(()))),
        ..Meddling::default()
    };
    // Only the first rename presses; the one that brings the name back finds the flag set.
    let answer = gone_with(&hands, &goes, &FLAG);
    assert!(
        matches!(answer, Err(RemoveError::Stopped { done: false, .. })),
        "{answer:?}"
    );
    assert_eq!(
        (top.names(""), top.names("goes")),
        (vec!["goes".to_string()], vec!["sub".to_string()])
    );
}

#[test]
fn nothing_happens_when_stopped_before() {
    let (top, goes) = setup();
    let answer = gone_with(&System, &goes, &AtomicBool::new(true));
    assert!(
        matches!(answer, Err(RemoveError::Stopped { done: false, .. })),
        "{answer:?}"
    );
    assert_eq!(top.names("goes"), ["sub"]);
}

#[test]
fn a_panic_after_the_new_name_gives_the_old_one_back() {
    let (_top, goes) = setup();
    let hands = Meddling {
        everything: Some(Box::new(|_| panic!("a mistake in dustpan"))),
        ..Meddling::default()
    };
    let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        gone_with(&hands, &goes, &AtomicBool::new(false))
    }));
    assert!(end.is_err());
    assert!(exists(&format!("{goes}\\sub\\file")));
}

/// The first rename works; nothing can take the folder back afterwards.
fn no_way_back(goes: &str) -> Option<Hook> {
    let goes = goes.to_string();
    Some(Box::new(move |from| {
        if from == goes {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(5))
        }
    }))
}

#[test]
fn what_cannot_be_read_goes_back() {
    let (_top, goes) = setup();
    let hands = Meddling {
        everything: Some(Box::new(|_| Err(io::Error::from_raw_os_error(5)))),
        ..Meddling::default()
    };
    let answer = gone_with(&hands, &goes, &AtomicBool::new(false));
    let Err(RemoveError::NotRemoved(why)) = answer else {
        panic!("{answer:?}");
    };
    assert!(why.starts_with("cannot be read: "), "{why}");
    assert!(exists(&format!("{goes}\\sub\\file")));
}

#[test]
fn a_new_name_that_stays_is_said() {
    for stopped in [false, true] {
        let (_top, goes) = setup();
        let cancel: &'static AtomicBool = Box::leak(Box::new(AtomicBool::new(false)));
        let hands = Meddling {
            rename: no_way_back(&goes),
            everything: Some(Box::new(move |_| {
                cancel.store(stopped, Ordering::SeqCst);
                Err(io::Error::from_raw_os_error(5))
            })),
            ..Meddling::default()
        };
        let answer = gone_with(&hands, &goes, cancel).unwrap_err();
        let text = answer.to_string();
        assert!(
            text.starts_with("nothing was deleted, but it is now called "),
            "{text}"
        );
        assert_eq!(
            matches!(answer, RemoveError::Stopped { done: false, .. }),
            stopped
        );
        assert_eq!(matches!(answer, RemoveError::Partly(_)), !stopped);
        assert!(!exists(&goes));
    }
}
