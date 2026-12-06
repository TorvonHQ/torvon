//! The words a file must contain before a rule applies, compiled for linear-time search.

use regex::bytes::{RegexSet, RegexSetBuilder};
use torvon_rules::{ContextWords, LetterCase, SCANNER_REGEX_SIZE_LIMIT};

/// `context_any` and `context_all` of one rule as sets of literal words.
#[derive(Debug)]
pub struct ContextCheck {
    any: Option<RegexSet>,
    all: Option<RegexSet>,
    all_count: usize,
}

impl ContextCheck {
    /// Compiles the words in the given letter case. `None` when a set cannot be built within
    /// the size limit.
    #[must_use]
    pub fn new(words: &ContextWords, case: LetterCase) -> Option<Self> {
        Some(Self {
            any: literal_set(&words.any, case).ok()?,
            all: literal_set(&words.all, case).ok()?,
            all_count: words.all.len(),
        })
    }

    /// True when the text satisfies both conditions. No condition is always satisfied.
    #[must_use]
    pub fn holds(&self, text: &[u8]) -> bool {
        let any_ok = self.any.as_ref().is_none_or(|set| set.is_match(text));
        let all_ok = self
            .all
            .as_ref()
            .is_none_or(|set| set.matches(text).iter().count() == self.all_count);
        any_ok && all_ok
    }

    /// True when the rule has no condition at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.any.is_none() && self.all.is_none()
    }
}

/// A set that matches each word literally; no set for an empty list.
fn literal_set(words: &[String], case: LetterCase) -> Result<Option<RegexSet>, regex::Error> {
    if words.is_empty() {
        return Ok(None);
    }
    RegexSetBuilder::new(words.iter().map(|word| regex::escape(word)))
        .case_insensitive(case == LetterCase::Folded)
        .size_limit(SCANNER_REGEX_SIZE_LIMIT)
        .build()
        .map(Some)
}

#[cfg(test)]
mod tests {
    use super::ContextCheck;
    use torvon_rules::{ContextWords, LetterCase};

    fn check(any: &[&str], all: &[&str]) -> ContextCheck {
        let words = ContextWords {
            any: any.iter().map(ToString::to_string).collect(),
            all: all.iter().map(ToString::to_string).collect(),
        };
        ContextCheck::new(&words, LetterCase::Exact).expect("compiles")
    }

    #[test]
    fn letter_case_is_ignored_only_when_asked() {
        let words = ContextWords {
            any: vec!["SslProtocols".to_string()],
            all: Vec::new(),
        };
        let folded = ContextCheck::new(&words, LetterCase::Folded).expect("compiles");
        let exact = ContextCheck::new(&words, LetterCase::Exact).expect("compiles");
        assert!(folded.holds(b"\"sslprotocols\": []"));
        assert!(!exact.holds(b"\"sslprotocols\": []"));
    }

    #[test]
    fn no_condition_always_holds() {
        let none = check(&[], &[]);
        assert!(none.is_empty());
        assert!(none.holds(b"anything"));
    }

    #[test]
    fn any_needs_one_word_and_all_needs_every_word() {
        let c = check(&["Alpha", "Beta"], &["one", "two"]);
        assert!(c.holds(b"Beta one two"));
        assert!(!c.holds(b"Gamma one two"));
        assert!(!c.holds(b"Alpha one"));
    }

    #[test]
    fn words_are_literal_and_case_sensitive() {
        let c = check(&["a.b(c)"], &[]);
        assert!(c.holds(b"x a.b(c) y"));
        assert!(!c.holds(b"x aXb(c) y"));
        assert!(!check(&["Key"], &[]).holds(b"key"));
    }
}
