//! Result of validating a CBOM: valid, a list of located violations, or unreadable input.

/// Most violations a verdict lists; the rest are only counted.
pub const MAX_VIOLATIONS: usize = 200;

/// One located problem. The message never contains a value copied from the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// RFC 6901 JSON pointer to the problem; empty for the whole document.
    pub pointer: String,
    /// Fixed text chosen by the kind of problem.
    pub message: String,
}

impl Violation {
    /// A violation at `pointer`.
    pub fn new(pointer: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            pointer: pointer.into(),
            message: message.into(),
        }
    }
}

/// Why the input could not be checked at all. Positions only, never content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputProblem {
    /// The bytes are not valid UTF-8.
    NotUtf8,
    /// The text is not JSON.
    NotJson {
        /// 1-based line of the first problem.
        line: usize,
        /// 1-based column of the first problem.
        column: usize,
    },
}

/// Outcome of `validate_cbom`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The document conforms to `CycloneDX` 1.6.
    Valid,
    /// The document parsed but breaks the schema or the Torvon property rules.
    Invalid {
        /// At most `MAX_VIOLATIONS` entries, in document order.
        violations: Vec<Violation>,
        /// How many further violations were not listed.
        omitted: usize,
    },
    /// The input could not be parsed.
    Unreadable(InputProblem),
}

impl Verdict {
    /// `Valid` for an empty list, otherwise `Invalid` capped at `MAX_VIOLATIONS`.
    pub fn from_violations(mut violations: Vec<Violation>) -> Self {
        if violations.is_empty() {
            return Self::Valid;
        }
        let omitted = violations.len().saturating_sub(MAX_VIOLATIONS);
        violations.truncate(MAX_VIOLATIONS);
        Self::Invalid {
            violations,
            omitted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Verdict, Violation, MAX_VIOLATIONS};

    #[test]
    fn an_empty_list_is_valid() {
        assert_eq!(Verdict::from_violations(Vec::new()), Verdict::Valid);
    }

    #[test]
    fn a_short_list_is_kept_whole() {
        let verdict = Verdict::from_violations(vec![Violation::new("/a", "x")]);
        assert_eq!(
            verdict,
            Verdict::Invalid {
                violations: vec![Violation::new("/a", "x")],
                omitted: 0
            }
        );
    }

    #[test]
    fn a_long_list_is_capped_and_counted() {
        let many = (0..MAX_VIOLATIONS + 7)
            .map(|i| Violation::new(format!("/{i}"), "x"))
            .collect();
        let Verdict::Invalid {
            violations,
            omitted,
        } = Verdict::from_violations(many)
        else {
            unreachable!("a non-empty list is invalid");
        };
        assert_eq!(violations.len(), MAX_VIOLATIONS);
        assert_eq!(omitted, 7);
    }
}
