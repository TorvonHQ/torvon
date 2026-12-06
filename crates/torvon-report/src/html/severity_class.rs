//! The style class of each severity. The words are always printed too.

use torvon_cbom::Severity;

/// The class suffix of a severity: `c-<suffix>` colors a dot or bar, `<name>` colors a word.
pub(super) const fn color(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "crit",
        Severity::High => "high",
        Severity::Medium => "med",
        Severity::Low => "low",
        Severity::Informational => "none",
    }
}

/// The severity as a word with its colored dot.
pub(super) fn word(severity: Severity) -> String {
    format!(
        "<span class=\"sev {name}\"><i class=\"dot c-{color}\"></i>{name}</span>",
        name = severity.as_str(),
        color = color(severity)
    )
}

/// The severity as a heading word: `High`, `Informational`.
pub(super) fn label(severity: Severity) -> String {
    let name = severity.as_str();
    let mut letters = name.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::label;
    use torvon_cbom::Severity;

    #[test]
    fn a_label_is_the_severity_word_with_a_capital() {
        assert_eq!(label(Severity::High), "High");
        assert_eq!(label(Severity::Informational), "Informational");
    }
}
