//! The only version text a report may hold. A manifest value is repository content, so what
//! is not shaped like a version or a range is dropped: free words, identifiers and addresses
//! with their marks. Plain numbers shaped like a version cannot be told apart from one.

/// Longest version text kept, in bytes.
const MAX_VERSION_BYTES: usize = 128;
/// Longest run of digits in one numeric part, and most numeric parts.
const MAX_NUMBER_DIGITS: usize = 10;
const MAX_NUMBER_PARTS: usize = 4;
/// Most versions in one range.
const MAX_TERMS: usize = 6;
/// What may follow the numbers after a dot.
const DOTTED_LABELS: [&str; 3] = ["release", "final", "ga"];
/// What may start a qualifier after `-` or `+`, each with optional digits (`rc1`).
const LABELS: [&str; 17] = [
    "alpha", "beta", "rc", "cr", "preview", "pre", "dev", "snapshot", "m", "release", "final",
    "ga", "canary", "nightly", "build", "jre", "android",
];
/// What separates the terms of a range.
const SEPARATORS: [char; 7] = [' ', ',', '|', '[', ']', '(', ')'];

/// `text` trimmed, when every term of it is a version, a wildcard or a range sign.
pub(super) fn accepted(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.len() > MAX_VERSION_BYTES {
        return None;
    }
    let mut versions = 0_usize;
    for term in text.split(SEPARATORS) {
        let bare = term.trim_start_matches(['^', '~', '=', '<', '>']);
        match bare {
            "" | "-" => {}
            "*" | "x" => versions += 1,
            _ if is_version(bare) => versions += 1,
            _ => return None,
        }
    }
    (1..=MAX_TERMS)
        .contains(&versions)
        .then(|| text.to_string())
}

fn is_number(part: &str) -> bool {
    !part.is_empty() && part.len() <= MAX_NUMBER_DIGITS && part.bytes().all(|b| b.is_ascii_digit())
}

fn is_version(term: &str) -> bool {
    let term = term.strip_prefix('v').unwrap_or(term);
    let end = term.find(['-', '+']).unwrap_or(term.len());
    let (core, tail) = term.split_at(end);
    let parts: Vec<&str> = core.split('.').collect();
    let numeric = parts
        .iter()
        .take_while(|part| is_number(part) || matches!(**part, "x" | "*"))
        .count();
    let dotted = &parts[numeric..];
    let labelled = match dotted {
        [] => true,
        [label] => DOTTED_LABELS.contains(&label.to_ascii_lowercase().as_str()),
        _ => false,
    };
    parts.first().is_some_and(|first| is_number(first))
        && numeric <= MAX_NUMBER_PARTS
        && labelled
        && (tail.is_empty() || is_qualifier(&tail[1..]))
}

/// A known label, then only numbers and known labels.
fn is_qualifier(text: &str) -> bool {
    let is_label = |word: &str| {
        let stem = word.trim_end_matches(|c: char| c.is_ascii_digit());
        word.len() - stem.len() <= MAX_NUMBER_DIGITS
            && LABELS.contains(&stem.to_ascii_lowercase().as_str())
    };
    let mut words = text.split(['.', '-', '+']);
    words.next().is_some_and(is_label) && words.all(|word| is_number(word) || is_label(word))
}

#[cfg(test)]
mod tests {
    use super::accepted;

    #[test]
    fn versions_and_ranges_are_kept() {
        for text in [
            "1.2.3",
            "1.70",
            "2",
            "v1.0.0",
            "5.3.9.RELEASE",
            "1.0-SNAPSHOT",
            "8.0.0-preview.1.23110.8",
            "9.0.0-rc.2.24473.5",
            "33.0.0-jre",
            "2.0.0-M3",
            "1.0.0-beta1",
            "1.2.3+build.5",
            "1.2.*",
            "*",
            "1.x",
            "^1.2.3",
            "~1.0",
            ">= 1.0 < 2.0",
            "1.0.0 - 2.0.0",
            "^1.0 || ^2.0",
            "[1.0, )",
            "(,2.0]",
            "[1.0]",
        ] {
            assert_eq!(accepted(text).as_deref(), Some(text), "{text}");
        }
    }

    #[test]
    fn anything_else_is_dropped() {
        for text in [
            "",
            "latest",
            "$(Version)",
            "${db.password}",
            "ghp_0123456789abcdef",
            "hunter2",
            "1.0-0123456789abcdef0123",
            "12345678901234567890",
            "1.0 hunter2",
            "https://user:pw@host/x",
            "git+ssh://host",
            "file:../x",
            "workspace:*",
            "npm:left-pad@1",
            "1.hunter2",
            "1-550e8400-e29b-41d4-a716-446655440000",
            "123.456.789-09",
            "1.0-secretword",
            "1.2.3.4.5",
            "1 2 3 4 5 6 7",
            ">=",
            "()",
        ] {
            assert_eq!(accepted(text), None, "{text}");
        }
        assert_eq!(accepted(&"1 ".repeat(100)), None);
    }
}
