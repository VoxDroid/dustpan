//! Windows paths as text. Nothing in here touches a disk.
//!
//! These follow Python's `ntpath`, which the case files were written against.

fn normalize(path: &str) -> String {
    let path = path.replace('/', "\\");
    let (drive, rest) = match path.get(1..2) {
        Some(":") => path.split_at(2),
        _ => ("", path.as_str()),
    };
    let root = if rest.starts_with('\\') { "\\" } else { "" };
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

/// True when `path` is `folder` itself or somewhere below it.
pub fn within(path: &str, folder: &str) -> bool {
    let (path, folder) = (key(path), key(folder));
    path == folder || path.starts_with(&format!("{}\\", folder.trim_end_matches('\\')))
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
    }
}
