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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_as_python_has_them() {
        assert_eq!(tidy("D:/work/b/"), "D:\\work\\b");
    }
}
