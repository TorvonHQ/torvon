//! Parses the duration given to `--file-timeout`: a whole number and a unit.

use std::time::Duration;

/// Longest duration accepted, in seconds, so a typo cannot make a limit meaningless.
const MAX_SECONDS: u64 = 24 * 60 * 60;

/// Reads `500ms`, `2s` or `1m`. Zero, a missing unit, a decimal point, a space or a value over
/// one day gives `None`.
pub fn parse_duration(text: &str) -> Option<Duration> {
    let (digits, unit) = text.split_at(text.find(|c: char| !c.is_ascii_digit())?);
    let value: u64 = digits.parse().ok().filter(|value| *value > 0)?;
    let duration = match unit {
        "ms" => Duration::from_millis(value),
        "s" => Duration::from_secs(value),
        "m" => Duration::from_secs(value.checked_mul(60)?),
        _ => return None,
    };
    (duration.as_secs() <= MAX_SECONDS).then_some(duration)
}

#[cfg(test)]
mod tests {
    use super::parse_duration;
    use std::time::Duration;

    #[test]
    fn milliseconds_seconds_and_minutes_are_read() {
        assert_eq!(parse_duration("500ms"), Some(Duration::from_millis(500)));
        assert_eq!(parse_duration("2s"), Some(Duration::from_secs(2)));
        assert_eq!(parse_duration("1m"), Some(Duration::from_secs(60)));
    }

    #[test]
    fn anything_else_is_refused() {
        for bad in [
            "",
            "0s",
            "0ms",
            "5",
            "s",
            "1.5s",
            "1 s",
            "-1s",
            "2h",
            "2S",
            "99999999999999999999s",
            "1441m",
            "86401s",
        ] {
            assert_eq!(parse_duration(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn one_day_is_the_longest() {
        assert_eq!(
            parse_duration("1440m").map(|duration| duration.as_secs()),
            Some(86_400)
        );
    }
}
