//! ANSI styling of a severity word, so severities differ at a glance on a terminal.

use torvon_rules::Severity;

const RESET: &str = "\u{1b}[0m";

/// The SGR parameters of a severity. Each severity has its own.
const fn code(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "1;31",
        Severity::High => "31",
        Severity::Medium => "33",
        Severity::Low => "36",
        Severity::Info => "2",
    }
}

/// `text` wrapped in the style of `severity`; the text inside is unchanged.
pub fn styled(severity: Severity, text: &str) -> String {
    format!("\u{1b}[{}m{text}{RESET}", code(severity))
}

#[cfg(test)]
mod tests {
    use super::{code, styled};
    use torvon_rules::Severity;

    #[test]
    fn every_severity_has_its_own_style() {
        let codes: Vec<&str> = Severity::ALL.iter().map(|s| code(*s)).collect();
        for (i, first) in codes.iter().enumerate() {
            assert!(!codes[i + 1..].contains(first), "style {first} is shared");
        }
    }

    #[test]
    fn the_text_inside_the_escapes_is_the_input_and_ends_with_a_reset() {
        let shown = styled(Severity::High, "high    ");
        assert!(shown.starts_with("\u{1b}[31m") && shown.ends_with("\u{1b}[0m"));
        assert!(shown.contains("high    "));
    }
}
