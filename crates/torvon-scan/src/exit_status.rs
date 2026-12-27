//! Outcome of a run, mapped to the documented process exit codes.

/// How a run ended. The numeric codes are public contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitStatus {
    /// The command completed and no gate tripped.
    Completed,
    /// The command completed and the `--fail-on` gate tripped (findings, or `--strict`).
    GateTripped,
    /// The command could not complete: usage, input, output or internal failure.
    CouldNotComplete,
}

impl ExitStatus {
    /// Process exit code for this outcome.
    pub const fn code(self) -> i32 {
        match self {
            Self::Completed => 0,
            Self::GateTripped => 1,
            Self::CouldNotComplete => 2,
        }
    }

    /// The same code, as the reports state it.
    pub const fn byte(self) -> u8 {
        match self {
            Self::Completed => 0,
            Self::GateTripped => 1,
            Self::CouldNotComplete => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ExitStatus;

    #[test]
    fn codes_follow_the_documented_contract() {
        assert_eq!(ExitStatus::Completed.code(), 0);
        assert_eq!(ExitStatus::GateTripped.code(), 1);
        assert_eq!(ExitStatus::CouldNotComplete.code(), 2);
    }
}
