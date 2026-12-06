//! One entry of a file scope: an exact file name, `*.extension`, or `prefix*suffix`.

use crate::rule::LetterCase;

const MAX_ENTRY_CHARS: usize = 64;

/// A parsed scope entry. It matches the last segment of a path, never a folder. In a folded
/// scope an exact or infix entry ignores ASCII letter case, like the configuration names the
/// scan reads (`torvon_vfs::NamePattern`, which this crate may not depend on).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ScopeEntry {
    /// The whole file name.
    Exact(String),
    /// Any file with a non-empty name before `.extension`; the field holds `.extension`. It keeps
    /// letter case, like the extension rule of the scan (`SourceLanguage::by_extension`).
    Extension(String),
    /// A name that starts with `prefix`, ends with `suffix` and has at least one character
    /// between them.
    Infix { prefix: String, suffix: String },
}

impl ScopeEntry {
    /// Reads `text`, or says why it is not an entry.
    pub(crate) fn parse(text: &str) -> Result<Self, &'static str> {
        if text.is_empty() || text.trim() != text {
            return Err("an entry must not be empty or have spaces around it");
        }
        if text.chars().count() > MAX_ENTRY_CHARS {
            return Err("an entry is too long");
        }
        if text
            .chars()
            .any(|c| matches!(c, '/' | '\\') || c.is_control())
        {
            return Err("an entry is a file name, not a path");
        }
        match text.split_once('*') {
            None => Ok(Self::Exact(text.to_string())),
            Some((_, rest)) if rest.contains('*') => Err(WILDCARD_FORM),
            Some(("", suffix)) => match suffix.strip_prefix('.') {
                Some(extension) if !extension.is_empty() => Ok(Self::Extension(suffix.to_string())),
                _ => Err(WILDCARD_FORM),
            },
            Some((_, "")) => Err(WILDCARD_FORM),
            Some((prefix, suffix)) => Ok(Self::Infix {
                prefix: prefix.to_string(),
                suffix: suffix.to_string(),
            }),
        }
    }

    /// True when `name`, a file name without folders, matches in the given letter case.
    pub(crate) fn matches(&self, name: &str, case: LetterCase) -> bool {
        let same = |part: &str, wanted: &str| match case {
            LetterCase::Exact => part == wanted,
            LetterCase::Folded => part.eq_ignore_ascii_case(wanted),
        };
        match self {
            Self::Exact(exact) => same(name, exact),
            Self::Extension(suffix) => name.len() > suffix.len() && name.ends_with(suffix.as_str()),
            Self::Infix { prefix, suffix } => {
                name.len() > prefix.len() + suffix.len()
                    && name
                        .get(..prefix.len())
                        .is_some_and(|head| same(head, prefix))
                    && name
                        .get(name.len() - suffix.len()..)
                        .is_some_and(|tail| same(tail, suffix))
            }
        }
    }

    /// The extension of the files this entry can match, when it names one.
    pub(crate) fn extension(&self) -> Option<&str> {
        let tail = match self {
            Self::Exact(tail) | Self::Extension(tail) | Self::Infix { suffix: tail, .. } => {
                tail.as_str()
            }
        };
        tail.rsplit_once('.').map(|(_, extension)| extension)
    }
}

const WILDCARD_FORM: &str = "a wildcard is written as *.extension or prefix*suffix";

#[cfg(test)]
mod tests {
    use super::ScopeEntry;
    use crate::rule::LetterCase;

    const FOLDED: LetterCase = LetterCase::Folded;

    fn entry(text: &str) -> ScopeEntry {
        ScopeEntry::parse(text).expect("a valid entry")
    }

    #[test]
    fn the_three_forms_parse() {
        assert_eq!(entry("Keys.java"), ScopeEntry::Exact("Keys.java".into()));
        assert_eq!(entry("*.java"), ScopeEntry::Extension(".java".into()));
        assert_eq!(
            entry("appsettings.*.json"),
            ScopeEntry::Infix {
                prefix: "appsettings.".into(),
                suffix: ".json".into()
            }
        );
    }

    #[test]
    fn an_infix_entry_needs_a_non_empty_middle() {
        let infix = entry("appsettings.*.json");
        assert!(infix.matches("appsettings.Production.json", FOLDED));
        assert!(infix.matches("Appsettings.Production.json", FOLDED));
        assert!(!infix.matches("appsettings-x.json", FOLDED));
        assert!(!infix.matches("appsettings.json", FOLDED));
        assert!(!infix.matches("appsettings.jsonx", FOLDED));
        assert!(!infix.matches("xappsettings.Production.json", FOLDED));
    }

    #[test]
    fn an_exact_entry_ignores_letter_case_only_when_folded() {
        let exact = entry("web.config");
        assert!(exact.matches("Web.config", FOLDED));
        assert!(!exact.matches("Web.config", LetterCase::Exact));
        assert!(!exact.matches("Web.config.bak", FOLDED));
        assert!(!entry("web.*.config").matches("wé.config", FOLDED));
    }

    #[test]
    fn an_extension_entry_needs_a_name_before_the_dot() {
        let extension = entry("*.java");
        assert!(extension.matches("A.java", FOLDED));
        assert!(!extension.matches(".java", FOLDED));
        assert!(!extension.matches("A.javax", FOLDED));
    }

    #[test]
    fn bad_entries_are_refused() {
        for text in [
            "",
            " a.java",
            "a.java ",
            "src/a.java",
            "a\\b.java",
            "*",
            "*.",
            "*a",
            "a*",
            "a**b",
            "a*b*c",
            "*.j*",
            "*.*",
        ] {
            assert!(ScopeEntry::parse(text).is_err(), "{text:?}");
        }
        assert!(ScopeEntry::parse(&"a".repeat(65)).is_err());
        assert!(ScopeEntry::parse(&"a".repeat(64)).is_ok());
    }

    #[test]
    fn the_extension_is_the_text_after_the_last_dot_of_the_tail() {
        assert_eq!(entry("web.config").extension(), Some("config"));
        assert_eq!(entry("*.java").extension(), Some("java"));
        assert_eq!(entry("appsettings.*.json").extension(), Some("json"));
        assert_eq!(entry("Makefile").extension(), None);
    }
}
