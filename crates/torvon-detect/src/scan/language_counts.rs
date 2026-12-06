//! Files analyzed and files with parse errors, counted for each rule language.

use torvon_rules::Language;

const LANGUAGES: usize = Language::ALL.len();

/// The files of one language that were searched.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileCounts {
    /// Files read and searched, those that stopped early or had parse errors included.
    pub analyzed: u32,
    /// Searched files whose parse had errors.
    pub with_parse_errors: u32,
}

/// File counts for every rule language, in the order of [`Language::ALL`].
#[derive(Debug, Clone, Default)]
pub struct LanguageCounts {
    counts: [FileCounts; LANGUAGES],
}

impl LanguageCounts {
    /// Counts one searched file of `language`.
    pub fn record(&mut self, language: Language, parse_errors: bool) {
        let counts = &mut self.counts[slot(language)];
        counts.analyzed = counts.analyzed.saturating_add(1);
        if parse_errors {
            counts.with_parse_errors = counts.with_parse_errors.saturating_add(1);
        }
    }

    /// The counts of `language`; zero for a language with no files.
    #[must_use]
    pub fn of(&self, language: Language) -> FileCounts {
        self.counts[slot(language)]
    }
}

// The fallback is unreachable while `Language::ALL` lists every variant, which
// `every_language_has_its_own_slot` checks; clippy forbids a panic here.
fn slot(language: Language) -> usize {
    Language::ALL
        .iter()
        .position(|candidate| *candidate == language)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::{FileCounts, LanguageCounts};
    use torvon_rules::Language;

    #[test]
    fn a_file_is_counted_under_its_own_language_only() {
        let mut counts = LanguageCounts::default();
        counts.record(Language::Go, false);
        counts.record(Language::Go, true);
        counts.record(Language::Java, false);
        assert_eq!(
            counts.of(Language::Go),
            FileCounts {
                analyzed: 2,
                with_parse_errors: 1
            }
        );
        assert_eq!(counts.of(Language::Java).analyzed, 1);
        assert_eq!(counts.of(Language::Python), FileCounts::default());
    }

    #[test]
    fn every_language_has_its_own_slot() {
        let mut counts = LanguageCounts::default();
        for language in Language::ALL {
            counts.record(*language, false);
        }
        for language in Language::ALL {
            assert_eq!(counts.of(*language).analyzed, 1, "{language:?}");
        }
    }
}
