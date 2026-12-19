//! Why a built-in data file could not be read: a defect in this build, not in the user's input.

use std::fmt;

/// A problem in one of the data files built into the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataError {
    /// The file name.
    pub file: &'static str,
    /// What is wrong, in fixed words.
    pub problem: &'static str,
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.problem)
    }
}

impl std::error::Error for DataError {}
