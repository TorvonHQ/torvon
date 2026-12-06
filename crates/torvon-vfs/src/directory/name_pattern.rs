//! A file name pattern: a whole name, or a prefix, a non-empty middle and a suffix. Names are
//! compared without regard to ASCII letter case, as Windows and IIS do (`Web.config`).

/// A pattern for the last segment of a path, never a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamePattern {
    /// The whole file name.
    Exact(&'static str),
    /// A name that starts with `prefix`, ends with `suffix` and has at least one character
    /// between them.
    Infix {
        /// The start of the name.
        prefix: &'static str,
        /// The end of the name.
        suffix: &'static str,
    },
}

impl NamePattern {
    /// True when `name`, a file name without folders, matches.
    #[must_use]
    pub fn matches(&self, name: &str) -> bool {
        match self {
            Self::Exact(exact) => name.eq_ignore_ascii_case(exact),
            Self::Infix { prefix, suffix } => {
                name.len() > prefix.len() + suffix.len()
                    && starts_with_folded(name, prefix)
                    && ends_with_folded(name, suffix)
            }
        }
    }
}

fn starts_with_folded(name: &str, prefix: &str) -> bool {
    name.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn ends_with_folded(name: &str, suffix: &str) -> bool {
    name.len()
        .checked_sub(suffix.len())
        .and_then(|start| name.get(start..))
        .is_some_and(|tail| tail.eq_ignore_ascii_case(suffix))
}

#[cfg(test)]
mod tests {
    use super::NamePattern;

    const INFIX: NamePattern = NamePattern::Infix {
        prefix: "web.",
        suffix: ".config",
    };

    #[test]
    fn an_exact_name_matches_in_any_letter_case() {
        let exact = NamePattern::Exact("web.config");
        assert!(exact.matches("web.config"));
        assert!(exact.matches("Web.config"));
        assert!(exact.matches("WEB.CONFIG"));
        assert!(!exact.matches("web.config.bak"));
        assert!(!exact.matches("myweb.config"));
    }

    #[test]
    fn an_infix_name_needs_a_non_empty_middle_in_any_letter_case() {
        assert!(INFIX.matches("web.Release.config"));
        assert!(INFIX.matches("Web.Release.config"));
        assert!(!INFIX.matches("web..config"));
        assert!(!INFIX.matches("web.config"));
        assert!(!INFIX.matches("webapp.config"));
        assert!(!INFIX.matches("web.Release.config.bak"));
    }

    #[test]
    fn a_name_with_multibyte_characters_never_panics() {
        assert!(!INFIX.matches("wé.config"));
        assert!(!INFIX.matches("web.é"));
        assert!(INFIX.matches("web.é.config"));
        assert!(!NamePattern::Exact("web.config").matches("ü"));
    }
}
