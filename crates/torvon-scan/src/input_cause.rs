//! Why an input could not be used, in the words of the command line.
//!
//! Wraps the two sources of that answer, reading the input (`torvon-vfs`) and parsing it
//! (`torvon-cbom`), and adds only presentation. Values carry positions and limits, never content.

use std::fmt;
use torvon_cbom::InputProblem;
use torvon_vfs::{InputError, SourceError};

const MIB: usize = 1024 * 1024;

/// The reason an input was rejected before any rule could run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputCause {
    /// The input could not be read.
    Read(InputError),
    /// The input was read but is not a document the validator can parse.
    Parse(InputProblem),
    /// The directory to scan could not be opened.
    Source(SourceError),
}

impl From<SourceError> for InputCause {
    fn from(error: SourceError) -> Self {
        Self::Source(error)
    }
}

impl From<InputError> for InputCause {
    fn from(error: InputError) -> Self {
        Self::Read(error)
    }
}

impl From<InputProblem> for InputCause {
    fn from(problem: InputProblem) -> Self {
        Self::Parse(problem)
    }
}

impl fmt::Display for InputCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(InputError::TooLarge { limit }) if limit % MIB == 0 => {
                write!(f, "larger than {} MiB", limit / MIB)
            }
            Self::Read(error) => error.fmt(f),
            Self::Source(error) => error.fmt(f),
            Self::Parse(InputProblem::NotUtf8) => f.write_str("input is not valid UTF-8"),
            Self::Parse(InputProblem::NotJson { line, column }) => {
                write!(f, "not valid JSON at line {line} column {column}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::InputCause;
    use torvon_cbom::InputProblem;
    use torvon_vfs::{InputError, SourceError};

    #[test]
    fn every_cause_has_its_message() {
        let cases = [
            (InputCause::from(InputError::NotFound), "not found"),
            (InputCause::from(InputError::NotAFile), "is not a file"),
            (InputCause::from(InputError::Unreadable), "cannot be read"),
            (
                InputCause::from(InputError::TooLarge {
                    limit: 32 * 1024 * 1024,
                }),
                "larger than 32 MiB",
            ),
            (
                InputCause::from(InputError::TooLarge { limit: 10 }),
                "larger than 10 bytes",
            ),
            (InputCause::from(SourceError::NotFound), "not found"),
            (
                InputCause::from(SourceError::NotADirectory),
                "is not a directory",
            ),
            (
                InputCause::from(InputProblem::NotUtf8),
                "input is not valid UTF-8",
            ),
            (
                InputCause::from(InputProblem::NotJson { line: 3, column: 7 }),
                "not valid JSON at line 3 column 7",
            ),
        ];
        for (cause, text) in cases {
            assert_eq!(cause.to_string(), text);
        }
    }
}
