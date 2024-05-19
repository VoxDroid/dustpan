//! The index reader, on made-up indexes and against git itself.

#[path = "common/temp.rs"]
mod temp;

use dustpan_core::gitindex::{names, tracked, Error};
use dustpan_core::memory::index;
use dustpan_core::{MemoryDisk, RealDisk};
use temp::Temp;

const LONG: &str = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\
                    xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";

#[test]
fn versions_2_3_and_4() {
    let wanted = ["a", "src/lib.rs", "src/main.rs", "target/keep.txt", LONG, "z"];
    let mut sorted = wanted.to_vec();
    sorted.sort_unstable();
    for version in 2..=4 {
        assert_eq!(
            names(&index(&wanted, version, &[]), 20).unwrap(),
            sorted,
            "{version}"
        );
    }
}

#[test]
fn damaged() {
    let good = index(&["a", "b/c"], 2, &[]);
    let mut other = good.clone();
    other[0] = b'X';
    let mut version = good.clone();
    version[7] = 9;
    for data in [
        &b""[..],
        b"DIRC",
        &good[..good.len() - 3],
        &good[..40],
        &other,
        &version,
    ] {
        assert!(names(data, 20).is_err(), "{data:?}");
    }
    // Every cut and every changed byte is an answer or a refusal, never a crash.
    for version in [2, 4] {
        let good = index(&["a", "b/c"], version, b"TREE\0\0\0\x02xx");
        for at in 0..good.len() {
            let _ = names(&good[..at], 20);
            for value in [0, 1, 0x7f, 0x80, 0xff] {
                let mut data = good.clone();
                data[at] = value;
                let _ = names(&data, 20);
                let _ = names(&data, 32);
            }
        }
    }
}

#[test]
fn extensions() {
    assert_eq!(names(&index(&["a"], 2, b"TREE\0\0\0\x02xx"), 20).unwrap(), ["a"]);
    assert_eq!(names(&index(&["a"], 2, b"sdir\0\0\0\x00"), 20).unwrap(), ["a"]);
    assert!(names(&index(&["a"], 2, b"link\0\0\0\x02xx"), 20).is_err());
}

fn repo(tracked: &[&str]) -> MemoryDisk {
    let disk = MemoryDisk::new(0.0);
    disk.git_index("D:\\r", tracked);
    disk.file("D:\\r\\bin\\x", 1);
    disk.file("D:\\r\\binary\\x", 1);
    disk
}

#[test]
fn what_is_tracked() {
    let disk = repo(&["Bin/x", "readme"]);
    assert!(tracked(&disk, "D:\\r\\bin").unwrap());
    assert!(!tracked(&disk, "D:\\r\\binary").unwrap());
    assert!(!tracked(&disk, "D:\\elsewhere\\bin").unwrap());
}

#[test]
fn the_outer_repository_counts_too() {
    let disk = repo(&["bin/sub/x"]);
    disk.git_index("D:\\r\\bin", &["other"]);
    assert!(tracked(&disk, "D:\\r\\bin\\sub").unwrap());
}

#[test]
fn worktree() {
    let disk = MemoryDisk::new(0.0);
    disk.file_with("D:\\w\\.git", b"gitdir: D:/r/.git/worktrees/w\n");
    disk.file_with("D:\\r\\.git\\worktrees\\w\\index", &index(&["out/x"], 2, &[]));
    assert!(tracked(&disk, "D:\\w\\out").unwrap());
}

#[test]
fn a_missing_index() {
    let fresh = |commit: bool| {
        let disk = MemoryDisk::new(0.0);
        disk.file_with("D:\\r\\.git\\HEAD", b"ref: refs/heads/main\n");
        disk.file("D:\\r\\bin\\x", 1);
        if commit {
            disk.file("D:\\r\\.git\\objects\\ab\\cdef", 8);
        }
        disk
    };
    let gone = MemoryDisk::new(0.0);
    gone.file_with("D:\\r\\.git", b"gitdir: D:/gone\n");
    gone.file("D:\\r\\bin\\x", 1);
    for lost in [fresh(true), fresh(false), gone] {
        assert!(matches!(tracked(&lost, "D:\\r\\bin"), Err(Error::Unreadable(_))));
    }
    // A repository that never had a commit has two empty folders.
    let new = fresh(false);
    new.folder("D:\\r\\.git\\objects\\info");
    new.folder("D:\\r\\.git\\objects\\pack");
    assert!(!tracked(&new, "D:\\r\\bin").unwrap());
}

#[test]
fn a_sparse_folder_counts_as_tracked() {
    assert!(tracked(&repo(&["lib/"]), "D:\\r\\lib\\target").unwrap());
}

#[test]
fn against_git_itself() {
    let git = |folder: &str, args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-C", folder, "-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .expect("git is needed for this test");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    for (version, form) in [
        ("2", "sha1"),
        ("3", "sha1"),
        ("4", "sha1"),
        ("2", "sha256"),
        ("4", "sha256"),
    ] {
        let top = Temp::new();
        git(&top.0, &["init", "-q", &format!("--object-format={form}")]);
        let disk = RealDisk::new();
        assert!(!tracked(&disk, &top.path("src")).unwrap());
        for name in ["src\\a.txt", "src\\b.txt", "out\\kept\\c.txt", "loose\\d.txt"] {
            top.write(name, b"");
        }
        git(&top.0, &["add", "src", "out"]);
        git(&top.0, &["update-index", "--index-version", version]);
        let answers = ["src", "out", "out\\kept", "loose"].map(|n| tracked(&disk, &top.path(n)).unwrap());
        assert_eq!(answers, [true, true, true, false], "{version} {form}");
    }
}
