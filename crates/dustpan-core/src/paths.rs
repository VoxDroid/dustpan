//! Windows paths as text. Nothing in here touches a disk.
//!
//! These follow Python's `ntpath`, which the case files were written against.

/// One spelling for a path: backslashes, none at the end.
pub fn tidy(path: &str) -> String {
    let mut path = path.replace('/', "\\");
    while path.ends_with('\\') && !path.ends_with(":\\") {
        path.pop();
    }
    path
}

/// True when `path` is `folder` itself or somewhere below it.
pub fn within(path: &str, folder: &str) -> bool {
    path == folder || path.starts_with(&format!("{}\\", folder.trim_end_matches('\\')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_as_python_has_them() {
        assert_eq!(tidy("D:/work/b/"), "D:\\work\\b");
        assert!(within("D:\\a\\b", "D:\\a") && within("D:\\a", "D:\\a") && within("D:\\a", "D:\\"));
        assert!(!within("D:\\ab", "D:\\a") && !within("D:\\", "D:\\a"));
    }
}
