//! Why a directory source could not be opened. Kind only, never system text.

use std::fmt;

/// A failure that ends the run. Everything after `open` is a counted skip instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceError {
    /// The path does not exist.
    NotFound,
    /// The path exists but is not a directory.
    NotADirectory,
    /// The directory exists but cannot be read.
    Unreadable,
    /// An exclude pattern is not a valid glob.
    BadExcludeGlob,
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotFound => "not found",
            Self::NotADirectory => "is not a directory",
            Self::Unreadable => "cannot be read",
            Self::BadExcludeGlob => "not a valid glob",
        })
    }
}

impl std::error::Error for SourceError {}

#[cfg(test)]
mod tests {
    use super::SourceError;

    #[test]
    fn each_message_is_a_fixed_string() {
        assert_eq!(SourceError::NotFound.to_string(), "not found");
        assert_eq!(SourceError::NotADirectory.to_string(), "is not a directory");
        assert_eq!(SourceError::Unreadable.to_string(), "cannot be read");
        assert_eq!(SourceError::BadExcludeGlob.to_string(), "not a valid glob");
    }
}
