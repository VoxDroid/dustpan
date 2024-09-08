//! Windows paths as text. Nothing in here touches a disk.
//!
//! These follow Python's `ntpath`, which the case files were written against.

/// `(drive, root, the rest)`, as `ntpath.splitroot` gives them.
fn split_root(path: &str) -> (&str, &str, &str) {
    let normal = path.replace('/', "\\");
    let at = |end: usize| (&path[..end], &path[end..]);
    if normal.starts_with('\\') {
        if !normal.starts_with("\\\\") {
            return ("", &path[..1], &path[1..]);
        }
        let start = if normal
            .get(..8)
            .is_some_and(|p| p.eq_ignore_ascii_case("\\\\?\\UNC\\"))
        {
            8
        } else {
            2
        };
        let Some(first) = normal[start..].find('\\').map(|i| i + start) else {
            return (path, "", "");
        };
        let Some(second) = normal[first + 1..].find('\\').map(|i| i + first + 1) else {
            return (path, "", "");
        };
        return (&path[..second], &path[second..second + 1], &path[second + 1..]);
    }
    let mut chars = normal.char_indices();
    if let (Some(_), Some((colon, ':'))) = (chars.next(), chars.next()) {
        let (drive, rest) = at(colon + 1);
        return match rest.chars().next() {
            Some('\\' | '/') => (drive, &rest[..1], &rest[1..]),
            _ => (drive, "", rest),
        };
    }
    ("", "", path)
}

fn normalize(path: &str) -> String {
    let path = path.replace('/', "\\");
    let (drive, root, rest) = split_root(&path);
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('\\') {
        match part {
            "" | "." => {}
            ".." => match parts.last() {
                Some(&last) if last != ".." => {
                    parts.pop();
                }
                None if !root.is_empty() => {}
                _ => parts.push(".."),
            },
            _ => parts.push(part),
        }
    }
    if drive.is_empty() && root.is_empty() && parts.is_empty() {
        parts.push(".");
    }
    format!("{drive}{root}{}", parts.join("\\"))
}

/// One spelling for a path: backslashes, no dots, a capital drive letter.
pub fn tidy(path: &str) -> String {
    let path = normalize(path);
    let mut chars = path.chars();
    match (chars.next(), chars.next()) {
        (Some(first), Some(':')) => first.to_uppercase().chain(path.chars().skip(1)).collect(),
        _ => path,
    }
}

/// What two spellings of the same path have in common.
pub fn key(path: &str) -> String {
    tidy(path).to_lowercase()
}

pub fn join(folder: &str, name: &str) -> String {
    let (mut drive, mut root, rest) = split_root(folder);
    let mut rest = rest.to_string();
    let (to_drive, to_root, to_rest) = split_root(name);
    let other = !to_drive.is_empty() && to_drive != drive;
    if !to_root.is_empty() {
        if !to_drive.is_empty() || drive.is_empty() {
            drive = to_drive;
        }
        root = to_root;
        rest = to_rest.to_string();
    } else if other && to_drive.to_lowercase() != drive.to_lowercase() {
        drive = to_drive;
        root = to_root;
        rest = to_rest.to_string();
    } else {
        if other {
            drive = to_drive;
        }
        if !rest.is_empty() && !rest.ends_with(['\\', '/']) {
            rest.push('\\');
        }
        rest.push_str(to_rest);
    }
    let needs_root =
        !rest.is_empty() && root.is_empty() && !drive.is_empty() && !drive.ends_with([':', '\\', '/']);
    format!("{drive}{}{rest}", if needs_root { "\\" } else { root })
}

/// `(everything before the last name, the last name)`.
fn split(path: &str) -> (String, &str) {
    let (drive, root, rest) = split_root(path);
    let cut = rest.rfind(['\\', '/']).map_or(0, |i| i + 1);
    let (head, tail) = rest.split_at(cut);
    (
        format!("{drive}{root}{}", head.trim_end_matches(['\\', '/'])),
        tail,
    )
}

pub fn name(path: &str) -> &str {
    split(path).1
}

pub fn parent(path: &str) -> String {
    split(path).0
}

/// True when `path` is `folder` itself or somewhere below it.
pub fn within(path: &str, folder: &str) -> bool {
    let (path, folder) = (key(path), key(folder));
    path == folder || path.starts_with(&format!("{}\\", folder.trim_end_matches('\\')))
}

/// The folders over a path, nearest first, ending at the drive.
pub fn above(path: &str) -> impl Iterator<Item = String> {
    let mut path = tidy(path);
    std::iter::from_fn(move || {
        let up = parent(&path);
        if up == path {
            return None;
        }
        path = up;
        Some(path.clone())
    })
}

/// True for full paths on a drive letter, not for shares or devices.
pub fn lettered(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && &bytes[1..3] == b":\\"
}

fn after_drive(path: &str) -> &str {
    path.char_indices().nth(3).map_or("", |(at, _)| &path[at..])
}

/// How many names follow the drive letter.
pub fn depth(path: &str) -> usize {
    after_drive(&tidy(path))
        .split('\\')
        .filter(|part| !part.is_empty())
        .count()
}

/// True when Windows could read a name in this path as something else.
pub fn odd(path: &str) -> bool {
    after_drive(path).split('\\').any(|part| {
        part != part.trim_end_matches(['.', ' '])
            || part.chars().any(|c| "<>:\"|?*".contains(c) || c < ' ')
            || device(part)
    })
}

/// `con`, `nul`, `com1` and the like, with or without an ending.
fn device(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or("").to_ascii_lowercase();
    let mut chars = stem.chars();
    let (head, rest) = (
        chars.by_ref().take(3).collect::<String>(),
        chars.collect::<Vec<_>>(),
    );
    match head.as_str() {
        "con" | "prn" | "aux" | "nul" => rest.is_empty(),
        "com" | "lpt" => rest.len() == 1 && rest[0].is_numeric(),
        _ => false,
    }
}

/// The spelling that also works past 260 characters.
pub fn wide(path: &str) -> String {
    if lettered(path) {
        format!("\\\\?\\{path}")
    } else {
        path.to_string()
    }
}

/// The spelling people know.
pub fn narrow(path: &str) -> &str {
    path.strip_prefix("\\\\?\\").unwrap_or(path)
}

/// The deepest folder all paths share, as `ntpath.commonpath` gives it.
/// The paths must be on the same drive.
pub(crate) fn common(paths: &[String]) -> String {
    let split = |path: &str| -> Vec<String> {
        split_root(path)
            .2
            .split('\\')
            .filter(|c| !c.is_empty() && *c != ".")
            .map(str::to_string)
            .collect()
    };
    let Some(first) = paths.first() else {
        return String::new();
    };
    let lower: Vec<Vec<String>> = paths.iter().map(|p| split(&p.to_lowercase())).collect();
    let (low, high) = (lower.iter().min(), lower.iter().max());
    let shared = match (low, high) {
        (Some(low), Some(high)) => low.iter().zip(high).take_while(|(a, b)| a == b).count(),
        _ => 0,
    };
    let (drive, root, _) = split_root(first);
    let mut parts = split(first);
    parts.truncate(shared);
    format!("{drive}{root}{}", parts.join("\\"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_as_python_has_them() {
        assert_eq!(tidy("d:/work/./a/../b/"), "D:\\work\\b");
        assert_eq!(key("D:\\Work"), key("d:/work"));
        assert!(within("D:\\a\\b", "d:\\A") && within("D:\\a", "D:\\a") && within("D:\\a", "D:\\"));
        assert!(!within("D:\\ab", "D:\\a") && !within("D:\\", "D:\\a"));
        assert_eq!(
            above("D:\\a\\b\\c").collect::<Vec<_>>(),
            ["D:\\a\\b", "D:\\a", "D:\\"]
        );
        assert!(lettered("C:\\x"));
        for path in ["C:x", "\\\\server\\share\\x", "\\\\?\\C:\\x", "x", "", "1:\\x"] {
            assert!(!lettered(path), "{path}");
        }
        assert_eq!([depth("C:\\"), depth("C:\\a"), depth("C:\\a\\b")], [0, 1, 2]);
        assert_eq!(wide("C:\\a"), "\\\\?\\C:\\a");
        assert_eq!(narrow(&wide("C:\\a")), "C:\\a");
        for path in [
            "C:\\a.\\b",
            "C:\\a \\b",
            "C:\\a\\b:c",
            "C:\\nul\\b",
            "C:\\a\\com1.txt",
            "C:\\a\tb",
        ] {
            assert!(odd(path), "{path}");
        }
        assert!(!odd("C:\\a.b\\.cache\\common"));
    }
}
