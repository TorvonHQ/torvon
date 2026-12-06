//! Deterministic order for a list collected by many threads.

use super::source::SourceFile;

/// Sorts by the bytes of the relative path, so the order is the same on every platform.
pub(crate) fn sort_by_path(files: &mut [SourceFile]) {
    files.sort_by(|a, b| {
        a.path
            .as_bytes()
            .cmp(b.path.as_bytes())
            .then_with(|| a.absolute.cmp(&b.absolute))
    });
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn file(path: &str) -> SourceFile {
        SourceFile {
            path: path.to_string(),
            size: 0,
            absolute: PathBuf::from(path),
        }
    }

    #[test]
    fn order_follows_path_bytes_not_case_or_locale() {
        let mut files = vec![file("b"), file("é"), file("A"), file("a/b"), file("a")];
        sort_by_path(&mut files);
        let paths: Vec<_> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["A", "a", "a/b", "b", "é"]);
    }
}
