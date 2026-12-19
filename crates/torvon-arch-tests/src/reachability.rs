//! Finds the source files that name a crate they may not name.
//!
//! Pure: it works on file texts, so a test can feed it a file that must be caught. The check is
//! lexical, like the report purity test: it bounds which files of a composing crate may mention
//! the network crate, while the dependency graph bounds which crates may depend on it.

/// The text of one source file, with its path relative to the crate's `src` folder.
#[derive(Debug, Clone)]
pub struct SourceText {
    /// Path relative to `src`, with `/` separators.
    pub path: String,
    /// The file content.
    pub text: String,
}

impl SourceText {
    /// A source file of `path` holding `text`.
    pub fn new(path: &str, text: &str) -> Self {
        Self {
            path: path.to_string(),
            text: text.to_string(),
        }
    }

    fn code(&self) -> impl Iterator<Item = &str> {
        self.text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
    }
}

/// The paths of the files that name `token` in code, except those listed in `allowed`.
///
/// A word in a comment is skipped. The result is sorted.
pub fn files_naming<'a>(files: &'a [SourceText], token: &str, allowed: &[&str]) -> Vec<&'a str> {
    let mut hits: Vec<&str> = files
        .iter()
        .filter(|file| !allowed.contains(&file.path.as_str()))
        .filter(|file| file.code().any(|line| line.contains(token)))
        .map(|file| file.path.as_str())
        .collect();
    hits.sort_unstable();
    hits
}

#[cfg(test)]
mod tests {
    use super::{files_naming, SourceText};

    const ALLOWED: &[&str] = &["commands/scan_endpoint.rs"];

    #[test]
    fn a_file_that_uses_the_crate_is_caught() {
        let files = [SourceText::new(
            "commands/scan_repo.rs",
            "use torvon_net::Probe;",
        )];
        assert_eq!(
            files_naming(&files, "torvon_net", ALLOWED),
            ["commands/scan_repo.rs"]
        );
    }

    #[test]
    fn an_allowed_file_may_use_the_crate() {
        let files = [SourceText::new(
            "commands/scan_endpoint.rs",
            "use torvon_net::Probe;",
        )];
        assert!(files_naming(&files, "torvon_net", ALLOWED).is_empty());
    }

    #[test]
    fn a_word_in_a_comment_is_skipped() {
        let files = [SourceText::new(
            "lib.rs",
            "    // only torvon_net opens sockets\nfn main() {}",
        )];
        assert!(files_naming(&files, "torvon_net", ALLOWED).is_empty());
    }

    #[test]
    fn a_path_in_code_is_caught_whatever_the_form() {
        let files = [
            SourceText::new("a.rs", "fn f() { torvon_net::run(); }"),
            SourceText::new("b.rs", "extern crate torvon_net;"),
        ];
        assert_eq!(
            files_naming(&files, "torvon_net", ALLOWED),
            ["a.rs", "b.rs"]
        );
    }
}
