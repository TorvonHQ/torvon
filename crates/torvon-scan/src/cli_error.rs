//! Errors a command can report, and their stable message form.
//!
//! No variant carries scanned content or key material: messages name only
//! commands, options and values the user typed.

use crate::input_cause::InputCause;
use std::fmt;

/// A failure that ends a run with exit code 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    /// The arguments are well formed but not acceptable together.
    Usage {
        /// What failed.
        what: String,
        /// Why it failed.
        why: String,
        /// Optional fix, printed on its own `hint:` line.
        hint: Option<String>,
    },
    /// The command is recognized but its work is not delivered yet.
    NotImplemented {
        /// Command name as the user types it.
        command: String,
    },
    /// The input file or stream could not be used.
    Input {
        /// The path as the user typed it, or `-` for standard input.
        file: String,
        /// Why it could not be used.
        cause: InputCause,
    },
    /// Writing the requested output failed.
    Output {
        /// Reason reported by the operating system.
        reason: String,
    },
    /// The scan could not produce a CBOM: a defect in a rule or in this build.
    Scan {
        /// What went wrong, in fixed words; never scanned content.
        reason: String,
    },
    /// The built-in rules did not load: a defect in this build, not in the user's input.
    Catalogue {
        /// The first problem, as the rules crate words it: rule id, field and reason only.
        first: String,
    },
}

impl CliError {
    /// A usage error without a hint.
    pub fn usage(what: impl Into<String>, why: impl Into<String>) -> Self {
        Self::Usage {
            what: what.into(),
            why: why.into(),
            hint: None,
        }
    }

    /// Adds a hint to a usage error; other variants are returned unchanged.
    #[must_use]
    pub fn with_hint(self, fix: impl Into<String>) -> Self {
        match self {
            Self::Usage { what, why, .. } => Self::Usage {
                what,
                why,
                hint: Some(fix.into()),
            },
            other => other,
        }
    }

    /// The error for a built-in catalogue that failed to load.
    pub fn from_catalogue(problems: &[torvon_rules::RuleProblem]) -> Self {
        Self::Catalogue {
            first: problems
                .first()
                .map_or_else(|| "unknown problem".to_string(), ToString::to_string),
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage { what, why, hint } => {
                write!(f, "error: {what}")?;
                if !why.is_empty() {
                    write!(f, ": {why}")?;
                }
                if let Some(fix) = hint {
                    write!(f, "\nhint: {fix}")?;
                }
                Ok(())
            }
            Self::NotImplemented { command } => {
                write!(f, "error: {command}: not implemented in this build")
            }
            Self::Input { file, cause } => write!(f, "error: {file}: {cause}"),
            Self::Output { reason } => write!(f, "error: cannot write output: {reason}"),
            Self::Scan { reason } => write!(f, "error: scan failed: {reason}"),
            Self::Catalogue { first } => write!(
                f,
                "error: internal error: built-in rules: {first}
hint: this is a defect in this build; please report it"
            ),
        }
    }
}

impl std::error::Error for CliError {}

#[cfg(test)]
mod tests {
    use super::CliError;

    #[test]
    fn usage_error_has_one_error_line() {
        let text = CliError::usage("PATH does not exist", "./my-servic").to_string();
        assert_eq!(text, "error: PATH does not exist: ./my-servic");
    }

    #[test]
    fn usage_error_with_hint_adds_a_second_line() {
        let text = CliError::usage(
            "--out is required when more than one --format is given",
            "none given",
        )
        .with_hint("add --out <DIR>")
        .to_string();
        assert_eq!(
            text,
            "error: --out is required when more than one --format is given: none given\nhint: add --out <DIR>"
        );
    }

    #[test]
    fn usage_error_without_a_reason_has_no_trailing_colon() {
        let text = CliError::usage("--out is required", "").to_string();
        assert_eq!(text, "error: --out is required");
    }

    #[test]
    fn not_implemented_names_the_command() {
        let error = CliError::NotImplemented {
            command: "scan repo".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "error: scan repo: not implemented in this build"
        );
    }

    #[test]
    fn input_error_names_the_file_and_the_cause() {
        let error = CliError::Input {
            file: "-".to_string(),
            cause: crate::input_cause::InputCause::Read(torvon_vfs::InputError::NotFound),
        };
        assert_eq!(error.to_string(), "error: -: not found");
    }

    #[test]
    fn a_broken_catalogue_is_an_internal_error_with_a_hint() {
        let problem = torvon_rules::RuleProblem::new(
            "java.toml",
            "weak-key",
            Some("severity"),
            torvon_rules::ProblemKind::BadValue,
            "unknown value",
        );
        let error = CliError::from_catalogue(&[problem]);
        assert_eq!(
            error.to_string(),
            "error: internal error: built-in rules: rule weak-key: severity: unknown value (java.toml)
hint: this is a defect in this build; please report it"
        );
    }

    #[test]
    fn an_empty_problem_list_still_gives_a_message() {
        assert!(CliError::from_catalogue(&[])
            .to_string()
            .starts_with("error: internal error: built-in rules: "));
    }

    #[test]
    fn output_error_names_the_reason_only() {
        let error = CliError::Output {
            reason: "disk full".to_string(),
        };
        assert_eq!(error.to_string(), "error: cannot write output: disk full");
    }
}
