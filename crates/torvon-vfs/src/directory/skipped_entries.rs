//! Which skipped entries are named by path, and the list they are kept in.
//!
//! Counters say how many entries were skipped; this says which. Naming every skipped
//! entry of a hostile tree would cost memory for nothing, so the caller states which
//! entries it wants named: directories (sources may lie below them) and files with one
//! of the given extensions.

use std::sync::{Mutex, PoisonError};

use super::name_pattern::NamePattern;
use super::skip_counters::SkipReason;

/// An entry that was not analyzed, with the one reason. Holds a path and a reason only.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SkippedEntry {
    /// Path relative to the scan root, `/` separated.
    pub path: String,
    /// Why it was skipped.
    pub reason: SkipReason,
}

/// Which skipped entries are named.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkipNaming {
    extensions: Vec<String>,
    directories: bool,
    names: Vec<NamePattern>,
}

impl SkipNaming {
    /// Names nothing: skips are only counted.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Names every skipped directory and every skipped file whose name ends in one of
    /// `extensions` (given without the dot, compared exactly).
    #[must_use]
    pub fn sources(extensions: &[&str]) -> Self {
        Self {
            extensions: extensions.iter().map(ToString::to_string).collect(),
            directories: true,
            ..Self::default()
        }
    }

    /// Also names every skipped file whose name (the last path segment) matches one of
    /// `names`. A later call replaces the list of an earlier one.
    #[must_use]
    pub fn with_names(mut self, names: &[NamePattern]) -> Self {
        self.names = names.to_vec();
        self
    }

    /// True when a skipped entry at `path` is to be named.
    pub(crate) fn names(&self, path: &str, is_dir: bool) -> bool {
        if is_dir {
            return self.directories;
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        self.names.iter().any(|pattern| pattern.matches(name))
            || name.rsplit_once('.').is_some_and(|(_, extension)| {
                self.extensions.iter().any(|wanted| wanted == extension)
            })
    }
}

/// Named skips that many threads can add to at once.
#[derive(Debug, Default)]
pub(crate) struct SharedEntries {
    entries: Mutex<Vec<SkippedEntry>>,
}

impl SharedEntries {
    pub(crate) fn push(&self, path: &str, reason: SkipReason) {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.push(SkippedEntry {
            path: path.to_string(),
            reason,
        });
    }

    /// Every named skip, sorted by path then reason, without repeats.
    pub(crate) fn sorted(&self) -> Vec<SkippedEntry> {
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        entries.sort();
        entries.dedup();
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::{NamePattern, SharedEntries, SkipNaming, SkipReason};

    #[test]
    fn nothing_is_named_by_default() {
        let naming = SkipNaming::none();
        assert!(!naming.names("a/B.java", false));
        assert!(!naming.names("a", true));
    }

    #[test]
    fn sources_name_directories_and_listed_extensions_only() {
        let naming = SkipNaming::sources(&["java", "go"]);
        assert!(naming.names("a/B.java", false));
        assert!(naming.names("main.go", false));
        assert!(naming.names("a/b", true));
        assert!(!naming.names("a/b.txt", false));
        assert!(!naming.names("a/java", false));
        assert!(!naming.names("a/B.JAVA", false));
    }

    #[test]
    fn an_exact_name_and_a_prefix_suffix_pair_name_a_skipped_file() {
        let naming = SkipNaming::none().with_names(&[
            NamePattern::Exact("web.config"),
            NamePattern::Infix {
                prefix: "appsettings.",
                suffix: ".json",
            },
        ]);
        assert!(naming.names("a/web.config", false));
        assert!(naming.names("a/Web.config", false));
        assert!(naming.names("appsettings.Production.json", false));
        assert!(!naming.names("appsettings.json", false));
        assert!(!naming.names("package.json", false));
    }

    #[test]
    fn extensions_still_work_beside_names() {
        let naming = SkipNaming::sources(&["cs"]).with_names(&[NamePattern::Exact("web.config")]);
        assert!(naming.names("a/B.cs", false));
        assert!(naming.names("web.config", false));
    }

    #[test]
    fn the_list_is_sorted_and_has_no_repeats() {
        let shared = SharedEntries::default();
        shared.push("b", SkipReason::TooLarge);
        shared.push("a", SkipReason::Binary);
        shared.push("a", SkipReason::Binary);
        let paths: Vec<_> = shared.sorted().into_iter().map(|e| e.path).collect();
        assert_eq!(paths, ["a", "b"]);
    }
}
