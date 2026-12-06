//! Why an entry was not analyzed, and how many were skipped for each reason.
//!
//! Carries a reason and a number only: never a path, content or system text.

use std::sync::atomic::{AtomicU64, Ordering};

const REASONS: usize = 7;

/// The one reason an entry was skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SkipReason {
    /// A file larger than the size limit.
    TooLarge,
    /// An entry beyond the depth limit.
    TooDeep,
    /// A symlink whose target is outside the scan root, or cannot be resolved.
    SymlinkOutsideRoot,
    /// A symlink whose target is inside the scan root. Symlinks are never followed.
    Symlink,
    /// An entry that could not be listed, opened or read.
    Unreadable,
    /// A file with a NUL byte in its first block.
    Binary,
    /// A device, socket or pipe.
    Special,
}

impl SkipReason {
    /// Every reason, in a fixed order.
    pub const ALL: [SkipReason; REASONS] = [
        SkipReason::TooLarge,
        SkipReason::TooDeep,
        SkipReason::SymlinkOutsideRoot,
        SkipReason::Symlink,
        SkipReason::Unreadable,
        SkipReason::Binary,
        SkipReason::Special,
    ];

    fn index(self) -> usize {
        match self {
            Self::TooLarge => 0,
            Self::TooDeep => 1,
            Self::SymlinkOutsideRoot => 2,
            Self::Symlink => 3,
            Self::Unreadable => 4,
            Self::Binary => 5,
            Self::Special => 6,
        }
    }
}

/// A snapshot of the skips counted so far.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SkipCounters {
    counts: [u64; REASONS],
}

impl SkipCounters {
    /// Entries skipped for `reason`.
    #[must_use]
    pub fn count(&self, reason: SkipReason) -> u64 {
        self.counts[reason.index()]
    }

    /// Entries skipped for any reason.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.counts.iter().sum()
    }
}

/// Counters that many threads can update at once.
#[derive(Debug, Default)]
pub(crate) struct SharedCounters {
    counts: [AtomicU64; REASONS],
}

impl SharedCounters {
    pub(crate) fn record(&self, reason: SkipReason) {
        self.counts[reason.index()].fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn snapshot(&self) -> SkipCounters {
        let mut counts = [0; REASONS];
        for (slot, shared) in counts.iter_mut().zip(&self.counts) {
            *slot = shared.load(Ordering::Relaxed);
        }
        SkipCounters { counts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_reason_has_its_own_count() {
        let shared = SharedCounters::default();
        shared.record(SkipReason::TooLarge);
        shared.record(SkipReason::TooLarge);
        shared.record(SkipReason::Binary);
        let counters = shared.snapshot();
        assert_eq!(counters.count(SkipReason::TooLarge), 2);
        assert_eq!(counters.count(SkipReason::Binary), 1);
        assert_eq!(counters.count(SkipReason::Special), 0);
    }

    #[test]
    fn the_total_is_the_sum_of_every_reason() {
        let shared = SharedCounters::default();
        for reason in SkipReason::ALL {
            shared.record(reason);
        }
        assert_eq!(shared.snapshot().total(), 7);
        for (position, reason) in SkipReason::ALL.iter().enumerate() {
            assert_eq!(reason.index(), position);
        }
    }
}
