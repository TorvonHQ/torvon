//! Checks on single values of a rule that the shape alone cannot make.

use regex_syntax::ast::ErrorKind;
use regex_syntax::{Error, ParserBuilder};

use crate::rule_limits::{MAX_ID_CHARS, REGEX_NEST_LIMIT};

/// Why a regular expression was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PatternFault {
    /// It does not parse.
    Invalid,
    /// It nests deeper than the limit.
    TooDeep,
    /// It can match the empty string.
    MatchesEmpty,
}

impl PatternFault {
    pub(crate) const fn message(self) -> &'static str {
        match self {
            Self::Invalid => "not a valid regular expression",
            Self::TooDeep => "regular expression is nested too deeply",
            Self::MatchesEmpty => "regular expression matches the empty string",
        }
    }
}

/// Why an id was refused, or `None` when it is fine.
pub(crate) fn id_fault(id: &str) -> Option<&'static str> {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return Some("must not be empty");
    };
    if id.chars().count() > MAX_ID_CHARS {
        return Some("is too long");
    }
    if !first.is_ascii_lowercase() {
        return Some("must start with a lowercase letter");
    }
    if chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        None
    } else {
        Some("may only hold lowercase letters, digits and hyphens")
    }
}

/// Why an example path was refused, or `None` when it is fine. An example is a path
/// relative to the corpus root, written with `/`, that cannot leave the root.
pub(crate) fn example_fault(path: &str) -> Option<&'static str> {
    if path.is_empty() || path.trim() != path {
        return Some("must be a path without spaces around it");
    }
    if path.chars().any(char::is_control) {
        return Some("must not hold control characters");
    }
    if path.contains('\\') || path.contains(':') || path.starts_with('/') {
        return Some("must be relative and use / as separator");
    }
    if path
        .split('/')
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Some("must not have empty, . or .. parts");
    }
    None
}

/// Checks that `expression` parses within the nesting limit and cannot match nothing.
/// Parsing only: no automaton is built, so loading stays fast.
pub(crate) fn regex_fault(expression: &str) -> Option<PatternFault> {
    let mut parser = ParserBuilder::new().nest_limit(REGEX_NEST_LIMIT).build();
    match parser.parse(expression) {
        Ok(hir) if hir.properties().minimum_len() == Some(0) => Some(PatternFault::MatchesEmpty),
        Ok(_) => None,
        Err(Error::Parse(error)) if matches!(error.kind(), ErrorKind::NestLimitExceeded(_)) => {
            Some(PatternFault::TooDeep)
        }
        Err(_) => Some(PatternFault::Invalid),
    }
}

#[cfg(test)]
mod tests {
    use super::{example_fault, id_fault, regex_fault, PatternFault};

    #[test]
    fn good_ids_pass() {
        for id in ["a", "hardcoded-key-length", "rsa-2048", "x1-y2"] {
            assert_eq!(id_fault(id), None, "{id}");
        }
    }

    #[test]
    fn bad_ids_are_refused() {
        for id in ["", "A", "1a", "-a", "a_b", "a b", "é", &"a".repeat(81)] {
            assert!(id_fault(id).is_some(), "{id}");
        }
    }

    #[test]
    fn good_example_paths_pass() {
        for path in [
            "java/weak-key/positive-01.java",
            "a.txt",
            "go/x/negative-02.go",
        ] {
            assert_eq!(example_fault(path), None, "{path}");
        }
    }

    #[test]
    fn example_paths_that_could_leave_the_corpus_are_refused() {
        for path in [
            "",
            " a",
            "a ",
            "/etc/passwd",
            "C:/x",
            "C:\\x",
            "a\\b",
            "../x",
            "a/../x",
            "a//b",
            "./a",
            "a/",
        ] {
            assert!(example_fault(path).is_some(), "{path:?}");
        }
    }

    #[test]
    fn a_useful_expression_passes() {
        assert_eq!(regex_fault(r"initialize\(\s*\d+\s*\)"), None);
        assert_eq!(regex_fault("a+"), None);
    }

    #[test]
    fn an_expression_that_can_match_nothing_is_refused() {
        for expression in ["", "a*", "(foo)?", "^$", "a|"] {
            assert_eq!(
                regex_fault(expression),
                Some(PatternFault::MatchesEmpty),
                "{expression}"
            );
        }
    }

    #[test]
    fn a_broken_expression_is_refused() {
        for expression in ["(", "[a", "a{2,1}", r"\p{Nope}"] {
            assert_eq!(
                regex_fault(expression),
                Some(PatternFault::Invalid),
                "{expression}"
            );
        }
    }

    #[test]
    fn a_deeply_nested_expression_is_refused() {
        let nested = format!("{}a{}", "(".repeat(300), ")".repeat(300));
        assert_eq!(regex_fault(&nested), Some(PatternFault::TooDeep));
    }
}
