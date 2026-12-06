//! The run-dependent parts of a CBOM: timestamp, serial number policy and tool version.
//!
//! Pure: this module never reads the clock or the environment. The caller supplies the
//! instant (and, for a random serial, the entropy), so tests and reproducible builds
//! control every byte.

use crate::serial_number;
use std::fmt;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// Timestamp, serial policy and tool version of one CBOM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildStamp {
    timestamp: String,
    entropy: Option<[u8; 16]>,
    tool_version: String,
}

/// The instant is not a usable number of seconds since 1970 (for example a bad
/// `SOURCE_DATE_EPOCH`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidEpoch;

impl fmt::Display for InvalidEpoch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a valid number of seconds since 1970")
    }
}

impl std::error::Error for InvalidEpoch {}

impl BuildStamp {
    /// A reproducible stamp: this instant and a serial derived from the content.
    pub fn fixed(unix_seconds: i64, tool_version: impl Into<String>) -> Result<Self, InvalidEpoch> {
        Ok(Self {
            timestamp: format_instant(unix_seconds)?,
            entropy: None,
            tool_version: tool_version.into(),
        })
    }

    /// A reproducible stamp from the text of `SOURCE_DATE_EPOCH`.
    ///
    /// Digits only. An unusable value is an error, never a silent fallback to the clock.
    pub fn from_source_date_epoch(
        text: &str,
        tool_version: impl Into<String>,
    ) -> Result<Self, InvalidEpoch> {
        if text.is_empty() || text.len() > 15 || !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(InvalidEpoch);
        }
        let seconds: i64 = text.parse().map_err(|_| InvalidEpoch)?;
        Self::fixed(seconds, tool_version)
    }

    /// A stamp with this instant and a random serial made from `entropy`.
    pub fn random(
        unix_seconds: i64,
        entropy: [u8; 16],
        tool_version: impl Into<String>,
    ) -> Result<Self, InvalidEpoch> {
        Ok(Self {
            timestamp: format_instant(unix_seconds)?,
            entropy: Some(entropy),
            tool_version: tool_version.into(),
        })
    }

    /// The tool version written into `metadata.tools`.
    pub fn tool_version(&self) -> &str {
        &self.tool_version
    }

    /// The instant as RFC 3339 in UTC.
    pub fn timestamp(&self) -> &str {
        &self.timestamp
    }

    /// The serial number for a document whose canonical text is `canonical`.
    pub fn serial(&self, canonical: &str) -> String {
        match self.entropy {
            None => serial_number::derived(canonical),
            Some(entropy) => serial_number::random(entropy),
        }
    }
}

fn format_instant(unix_seconds: i64) -> Result<String, InvalidEpoch> {
    OffsetDateTime::from_unix_timestamp(unix_seconds)
        .map_err(|_| InvalidEpoch)?
        .format(&Rfc3339)
        .map_err(|_| InvalidEpoch)
}

#[cfg(test)]
mod tests {
    use super::{BuildStamp, InvalidEpoch};

    fn stamp(seconds: i64) -> BuildStamp {
        BuildStamp::fixed(seconds, "t").expect("valid instant")
    }

    #[test]
    fn known_epochs_format_as_utc() {
        assert_eq!(stamp(0).timestamp(), "1970-01-01T00:00:00Z");
        assert_eq!(stamp(1).timestamp(), "1970-01-01T00:00:01Z");
        assert_eq!(stamp(1_709_164_800).timestamp(), "2024-02-29T00:00:00Z");
    }

    #[test]
    fn source_date_epoch_makes_the_stamp_reproducible() {
        let first = BuildStamp::from_source_date_epoch("1", "t").expect("valid");
        let second = BuildStamp::from_source_date_epoch("1", "t").expect("valid");
        assert_eq!(first, second);
        assert_eq!(first.serial("x"), second.serial("x"));
    }

    #[test]
    fn an_invalid_epoch_is_an_error() {
        for bad in ["", "abc", "-1", "1.5", "99999999999999999999"] {
            assert_eq!(
                BuildStamp::from_source_date_epoch(bad, "t"),
                Err(InvalidEpoch),
                "{bad}"
            );
        }
        assert_eq!(BuildStamp::fixed(i64::MAX, "t"), Err(InvalidEpoch));
    }

    #[test]
    fn a_random_stamp_follows_its_entropy() {
        let first = BuildStamp::random(1, [1; 16], "t").expect("valid");
        let second = BuildStamp::random(1, [2; 16], "t").expect("valid");
        assert_ne!(first.serial("x"), second.serial("x"));
        assert_eq!(first.serial("x"), first.serial("y"));
    }
}
