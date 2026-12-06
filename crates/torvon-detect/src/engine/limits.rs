//! The time and match limits for one file, and the clock that enforces the time.

use std::time::{Duration, Instant};

/// Default time for parsing and matching one file.
pub const DEFAULT_FILE_TIME: Duration = Duration::from_secs(5);

/// Default number of matches kept from one file.
pub const DEFAULT_FILE_MATCHES: usize = 10_000;

/// The most matches tree-sitter may keep in progress at once; an internal limit, not the
/// total. The user-visible limit is [`Limits::matches`].
pub const IN_PROGRESS_MATCHES: u32 = 65_536;

/// How much work the engine does on one file before it stops and says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Time for parsing and matching one file.
    pub time: Duration,
    /// Matches kept from one file.
    pub matches: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            time: DEFAULT_FILE_TIME,
            matches: DEFAULT_FILE_MATCHES,
        }
    }
}

/// A started clock for one file.
#[derive(Debug, Clone, Copy)]
pub struct FileClock {
    started: Instant,
    allowed: Duration,
}

impl FileClock {
    /// Starts counting now.
    #[must_use]
    pub fn start(limits: &Limits) -> Self {
        Self {
            started: Instant::now(),
            allowed: limits.time,
        }
    }

    /// True once the allowed time is used up.
    #[must_use]
    pub fn expired(&self) -> bool {
        self.started.elapsed() > self.allowed
    }
}

#[cfg(test)]
mod tests {
    use super::{FileClock, Limits};
    use std::time::Duration;

    #[test]
    fn the_defaults_are_five_seconds_and_ten_thousand_matches() {
        let limits = Limits::default();
        assert_eq!(limits.time, Duration::from_secs(5));
        assert_eq!(limits.matches, 10_000);
    }

    #[test]
    fn a_zero_allowance_expires_once_time_passes_and_a_long_one_does_not() {
        let none = Limits {
            time: Duration::ZERO,
            ..Limits::default()
        };
        let clock = FileClock::start(&none);
        std::thread::sleep(Duration::from_millis(5));
        assert!(clock.expired());
        assert!(!FileClock::start(&Limits::default()).expired());
    }
}
