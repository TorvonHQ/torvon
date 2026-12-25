//! What a scan says about itself: the files it read and the files it could not finish.

use super::contract_error::ContractError;
use super::string_enum::string_enum;

/// Most incomplete entries a document names; a count of the rest is kept separately.
pub const MAX_INCOMPLETE_ENTRIES: usize = 1000;

/// Longest path, in bytes, an incomplete entry may name.
pub const MAX_INCOMPLETE_PATH_BYTES: usize = 1024;

/// Most not-measured sentences a document holds.
pub const MAX_NOT_MEASURED: usize = 64;

/// Longest not-measured sentence, in bytes.
pub const MAX_NOT_MEASURED_BYTES: usize = 512;

/// The language identifiers a document may name as searched.
const LANGUAGE_IDS: &[&str] = &["java", "go", "csharp", "ts", "js", "terraform", "python"];

string_enum! {
    /// Why a source file was not fully analyzed.
    IncompleteReason {
        /// The per-file time limit was reached.
        TimeLimit => "time-limit",
        /// The per-file match limit was reached.
        MatchLimit => "match-limit",
        /// The parse did not finish.
        ParseUnfinished => "parse-unfinished",
        /// The file is larger than the size limit.
        TooLarge => "too-large",
        /// The entry is deeper than the depth limit.
        TooDeep => "too-deep",
        /// The entry could not be listed or read.
        Unreadable => "unreadable",
        /// The file looks binary.
        Binary => "binary",
        /// A symlink inside the scan root; never followed.
        Symlink => "symlink",
        /// A symlink to a target outside the scan root, or one that cannot be resolved.
        SymlinkOutsideRoot => "symlink-outside-root",
        /// A device, socket or pipe.
        Special => "special",
    }
}

/// A file or directory that was not fully analyzed. Never holds file content.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct IncompleteEntry {
    /// Path relative to the scan root, `/` separated.
    pub file: String,
    /// Why it is incomplete.
    pub reason: IncompleteReason,
}

/// The scan's own account of what it covered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Source files read and searched, those with parse errors included.
    pub files_analyzed: u32,
    /// Files searched whose parse had errors.
    pub files_with_parse_errors: u32,
    /// Named entries that were not fully analyzed.
    pub incomplete: Vec<IncompleteEntry>,
    /// Entries beyond [`MAX_INCOMPLETE_ENTRIES`] that are counted but not named.
    pub incomplete_more: u32,
    /// Identifiers of the languages the scan searched; empty when a document does not say.
    pub searched_languages: Vec<String>,
    /// What the scan never examines, one sentence each; empty when a document does not say.
    pub not_measured: Vec<String>,
}

impl Coverage {
    /// Checks the limits of the contract.
    pub fn check(&self) -> Result<(), ContractError> {
        if self.incomplete.len() > MAX_INCOMPLETE_ENTRIES {
            return Err(ContractError::TooManyIncomplete);
        }
        for entry in &self.incomplete {
            if entry.file.is_empty() {
                return Err(ContractError::EmptyIncompletePath);
            }
            if entry.file.len() > MAX_INCOMPLETE_PATH_BYTES {
                return Err(ContractError::IncompletePathTooLong);
            }
        }
        self.check_marker()
    }

    fn check_marker(&self) -> Result<(), ContractError> {
        let mut seen = Vec::new();
        for id in &self.searched_languages {
            if !LANGUAGE_IDS.contains(&id.as_str()) || seen.contains(&id) {
                return Err(ContractError::BadSearchedLanguage);
            }
            seen.push(id);
        }
        let acceptable = |line: &String| !line.is_empty() && line.len() <= MAX_NOT_MEASURED_BYTES;
        if self.not_measured.len() > MAX_NOT_MEASURED || !self.not_measured.iter().all(acceptable) {
            return Err(ContractError::BadNotMeasured);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{ContractError, Coverage, IncompleteEntry, IncompleteReason};

    fn entry(file: &str) -> IncompleteEntry {
        IncompleteEntry {
            file: file.to_string(),
            reason: IncompleteReason::TooLarge,
        }
    }

    #[test]
    fn every_reason_round_trips_through_its_text() {
        for reason in IncompleteReason::ALL {
            assert_eq!(IncompleteReason::parse(reason.as_str()), Some(*reason));
        }
        assert_eq!(IncompleteReason::parse("nope"), None);
    }

    #[test]
    fn an_empty_path_is_refused() {
        let coverage = Coverage {
            incomplete: vec![entry("")],
            ..Coverage::default()
        };
        assert_eq!(coverage.check(), Err(ContractError::EmptyIncompletePath));
    }

    #[test]
    fn the_marker_refuses_unknown_languages_and_unbounded_sentences() {
        let languages = |ids: &[&str]| Coverage {
            searched_languages: ids.iter().map(ToString::to_string).collect(),
            ..Coverage::default()
        };
        assert_eq!(languages(&["java", "js", "terraform"]).check(), Ok(()));
        for bad in [&["cobol"][..], &["java", "java"][..]] {
            let error = Err(ContractError::BadSearchedLanguage);
            assert_eq!(languages(bad).check(), error);
        }
        for lines in [
            vec![String::new()],
            vec!["x".repeat(513)],
            vec!["x".into(); 65],
        ] {
            let coverage = Coverage {
                not_measured: lines,
                ..Coverage::default()
            };
            assert_eq!(coverage.check(), Err(ContractError::BadNotMeasured));
        }
    }

    #[test]
    fn entries_sort_by_path_then_reason() {
        let mut entries = [entry("b"), entry("a")];
        entries.sort();
        assert_eq!(entries[0].file, "a");
    }
}
