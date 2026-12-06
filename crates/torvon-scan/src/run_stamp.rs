//! The clock, the environment and the entropy of one run, turned into the CBOM stamp.
//!
//! The one place that reads `SOURCE_DATE_EPOCH` and the clock; the contract crate takes the
//! stamp as a value, so its output is reproducible whenever the caller says so.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli_error::CliError;
use torvon_cbom::BuildStamp;

/// The stamp for this run: reproducible when `SOURCE_DATE_EPOCH` is set, current otherwise.
pub fn for_this_run(
    source_date_epoch: Option<&str>,
    tool_version: &str,
) -> Result<BuildStamp, CliError> {
    match source_date_epoch.filter(|text| !text.is_empty()) {
        Some(text) => BuildStamp::from_source_date_epoch(text, tool_version).map_err(|_| {
            CliError::usage("SOURCE_DATE_EPOCH", "not a number of seconds since 1970")
        }),
        None => BuildStamp::random(now_seconds(), entropy(), tool_version)
            .map_err(|_| CliError::usage("the system clock", "is not a usable instant")),
    }
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0))
}

/// Sixteen bytes that differ from run to run. Not for secrets: they only make a serial number
/// unique.
fn entropy() -> [u8; 16] {
    let mut bytes = [0_u8; 16];
    for half in bytes.chunks_mut(8) {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u128(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_nanos()),
        );
        half.copy_from_slice(&hasher.finish().to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::for_this_run;

    #[test]
    fn a_source_date_epoch_makes_the_stamp_reproducible() {
        let first = for_this_run(Some("1700000000"), "t").expect("valid");
        let second = for_this_run(Some("1700000000"), "t").expect("valid");
        assert_eq!(first, second);
        assert_eq!(first.timestamp(), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn a_bad_epoch_is_an_error_not_a_fallback_to_the_clock() {
        for bad in ["abc", "-1", "1.5"] {
            assert!(for_this_run(Some(bad), "t").is_err(), "{bad}");
        }
    }

    #[test]
    fn an_empty_epoch_is_treated_as_unset_and_two_runs_differ() {
        let first = for_this_run(Some(""), "t").expect("valid");
        let second = for_this_run(None, "t").expect("valid");
        assert_ne!(first.serial("x"), second.serial("x"));
    }
}
