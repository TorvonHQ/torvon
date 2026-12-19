//! The targets of a `--targets` file: one per line, an invalid one kept and reported (FR-001).

use crate::target::{parse_target, Target, TargetError, TargetOrigin};

/// Entries read before stopping: one more than a run accepts, so the excess is still refused.
const MAX_ENTRIES: usize = 10_001;
/// The longest line read, in bytes.
const MAX_LINE_BYTES: usize = 1024;
/// The sentence for a line over the limit.
const TOO_LONG: &str = "the line is longer than 1024 bytes";
/// The sentence for a line that is not text.
const NOT_TEXT: &str = "the line is not valid UTF-8";
/// The sentence for words after the target that are not one `sni=NAME`.
const EXTRA_WORDS: &str = "only sni=NAME may follow a target";

/// Every target of `content`, in file order. Blank lines and `#` comments are skipped. A line
/// that cannot be read becomes a target marked invalid, which is never probed.
pub fn parse_target_file(content: &[u8]) -> Vec<Target> {
    content
        .split(|byte| *byte == b'\n')
        .enumerate()
        .filter_map(|(index, line)| parse_line(index + 1, line))
        .take(MAX_ENTRIES)
        .collect()
}

fn parse_line(number: usize, line: &[u8]) -> Option<Target> {
    let invalid = |reason| Some(Target::invalid_line(number, reason));
    if line.len() > MAX_LINE_BYTES {
        return invalid(TOO_LONG);
    }
    let Ok(text) = std::str::from_utf8(line) else {
        return invalid(NOT_TEXT);
    };
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() || text.starts_with('#') {
        return None;
    }
    match target_of(number, text) {
        Ok(target) => Some(target),
        Err(reason) => invalid(reason),
    }
}

fn target_of(number: usize, text: &str) -> Result<Target, &'static str> {
    let mut words = text.split_whitespace();
    let first = words.next().unwrap_or_default();
    let target = parse_target(first, TargetOrigin::File { line: number });
    let target = target.map_err(TargetError::reason)?;
    match (words.next(), words.next()) {
        (None, _) => Ok(target),
        (Some(word), None) => {
            let name = word.strip_prefix("sni=").ok_or(EXTRA_WORDS)?;
            target.with_sni(name).map_err(TargetError::reason)
        }
        _ => Err(EXTRA_WORDS),
    }
}
