//! Why a rule was refused: which rule, which field, what.
//!
//! Messages carry the rule id, the field and a short reason. Values from the rule text are
//! cut to a few characters, and nothing from a scanned target can reach here.

use std::fmt;

/// The `rule` label of a problem about a whole file. It cannot be a rule id: ids never
/// contain angle brackets.
pub(crate) const FILE_LEVEL: &str = "<file>";

/// Longest piece of rule text echoed in a message, in characters.
const ECHO_CHARS: usize = 40;

/// The class of defect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemKind {
    /// The text is not valid in the rule format (or not UTF-8).
    Syntax,
    /// A required field is missing.
    MissingField,
    /// A field that the format does not define.
    UnknownField,
    /// A field holds a value it may not hold.
    BadValue,
    /// Fields that are each fine alone but do not agree with each other.
    Inconsistent,
    /// Two rules share an id.
    DuplicateId,
    /// An id outside lowercase letters, digits and hyphens.
    BadId,
    /// A pattern that cannot be parsed.
    BadPattern,
    /// A pattern that matches the empty string.
    PatternTooBroad,
    /// A rule with no positive or no negative example.
    NoExamples,
    /// A missing or unknown schema version.
    UnknownSchema,
    /// A value over one of the fixed limits.
    OverLimit,
    /// Further problems that were counted and not listed.
    Truncated,
}

/// One refused rule or file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleProblem {
    /// Name of the embedded file or test string.
    pub source: String,
    /// Rule id, or `rule #N` when the id is missing.
    pub rule: String,
    /// The field at fault, when there is one.
    pub field: Option<String>,
    /// Class of defect.
    pub kind: ProblemKind,
    /// What was wrong, in words.
    pub detail: String,
    /// Line in the source, when the parser gives one.
    pub line: Option<usize>,
}

impl RuleProblem {
    /// A problem about one field of one rule.
    pub fn new(
        source: &str,
        rule: &str,
        field: Option<&str>,
        kind: ProblemKind,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            source: source.to_string(),
            rule: rule.to_string(),
            field: field.map(ToString::to_string),
            kind,
            detail: detail.into(),
            line: None,
        }
    }

    /// The same problem with the line where it was found.
    #[must_use]
    pub(crate) fn at_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }
}

/// Cuts rule text to a few characters before it is placed in a message.
#[must_use]
pub(crate) fn echo(text: &str) -> String {
    let mut shown: String = text.chars().take(ECHO_CHARS).collect();
    if text.chars().count() > ECHO_CHARS {
        shown.push_str("...");
    }
    shown
}

impl fmt::Display for RuleProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.kind == ProblemKind::Truncated {
            return write!(f, "{}", self.detail);
        }
        if self.rule == FILE_LEVEL {
            f.write_str("file: ")?;
        } else {
            write!(f, "rule {}: ", self.rule)?;
        }
        if let Some(field) = &self.field {
            write!(f, "{field}: ")?;
        }
        write!(f, "{}", self.detail)?;
        match self.line {
            Some(line) => write!(f, " ({}, line {line})", self.source),
            None => write!(f, " ({})", self.source),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{echo, ProblemKind, RuleProblem, FILE_LEVEL};

    #[test]
    fn a_problem_names_the_rule_the_field_and_the_source() {
        let problem = RuleProblem::new(
            "go.toml",
            "weak-hash",
            Some("severity"),
            ProblemKind::BadValue,
            "unknown value",
        );
        assert_eq!(
            problem.to_string(),
            "rule weak-hash: severity: unknown value (go.toml)"
        );
    }

    #[test]
    fn a_line_is_added_when_known() {
        let problem =
            RuleProblem::new("a.toml", "rule #2", None, ProblemKind::Syntax, "bad").at_line(7);
        assert_eq!(problem.to_string(), "rule rule #2: bad (a.toml, line 7)");
    }

    #[test]
    fn a_file_level_problem_says_file_and_not_rule() {
        let problem = RuleProblem::new(
            "a.toml",
            FILE_LEVEL,
            Some("schema"),
            ProblemKind::UnknownSchema,
            "missing",
        );
        assert_eq!(problem.to_string(), "file: schema: missing (a.toml)");
    }

    #[test]
    fn echoed_text_is_cut() {
        assert_eq!(echo("short"), "short");
        let long = "x".repeat(100);
        assert_eq!(echo(&long), format!("{}...", "x".repeat(40)));
    }

    #[test]
    fn the_truncation_note_is_only_its_detail() {
        let note = RuleProblem::new("", "", None, ProblemKind::Truncated, "... and 3 more");
        assert_eq!(note.to_string(), "... and 3 more");
    }
}
