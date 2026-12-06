//! Limits that protect a scan from oversized or very deep trees.

/// The limits in force for one walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkLimits {
    /// A file larger than this many bytes is skipped; one equal to it is read.
    pub max_file_size: u64,
    /// Directory levels below the root that are read. Entries one level deeper are
    /// counted as skipped and never descended into.
    pub max_depth: usize,
}

impl Default for WalkLimits {
    fn default() -> Self {
        Self {
            max_file_size: 2 * 1024 * 1024,
            max_depth: 32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WalkLimits;

    #[test]
    fn the_defaults_are_two_mebibytes_and_thirty_two_levels() {
        let limits = WalkLimits::default();
        assert_eq!(limits.max_file_size, 2_097_152);
        assert_eq!(limits.max_depth, 32);
    }
}
