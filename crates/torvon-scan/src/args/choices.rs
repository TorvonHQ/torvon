//! Closed sets of values accepted by options.

use clap::ValueEnum;

/// `--fail-on` when not given.
pub const DEFAULT_FAIL_ON: &str = "none";

/// Output format of `scan repo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[allow(missing_docs)] // variant names are the documented option values; help text stays inline
pub enum Format {
    Cbom,
    Json,
    Html,
    Sarif,
    Text,
}

/// Severity at which `--fail-on` makes the run exit 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[allow(missing_docs)] // variant names are the documented option values; help text stays inline
pub enum FailOn {
    Critical,
    High,
    Medium,
    Low,
    Info,
    None,
}

impl FailOn {
    /// The option value that selects this level.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Info => "info",
            Self::None => "none",
        }
    }

    /// The least severe finding that fails the run, or `None` when findings never do.
    pub const fn threshold(self) -> Option<torvon_rules::Severity> {
        match self {
            Self::Critical => Some(torvon_rules::Severity::Critical),
            Self::High => Some(torvon_rules::Severity::High),
            Self::Medium => Some(torvon_rules::Severity::Medium),
            Self::Low => Some(torvon_rules::Severity::Low),
            Self::Info => Some(torvon_rules::Severity::Info),
            Self::None => None,
        }
    }
}

/// Language identifiers accepted by `--lang`: those with built-in rules. No aliases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[allow(missing_docs)] // variant names are the documented option values; help text stays inline
pub enum Lang {
    Java,
    Csharp,
    Ts,
    Js,
    Terraform,
}

impl From<Lang> for torvon_rules::Language {
    fn from(lang: Lang) -> Self {
        match lang {
            Lang::Java => Self::Java,
            Lang::Csharp => Self::Csharp,
            Lang::Ts => Self::Ts,
            Lang::Js => Self::Js,
            Lang::Terraform => Self::Terraform,
        }
    }
}

#[cfg(test)]
mod language_tests {
    use super::Lang;
    use clap::ValueEnum;
    use torvon_rules::{Language, RuleSet};

    #[test]
    fn every_lang_maps_to_the_rule_language_with_the_same_text() {
        for lang in Lang::value_variants() {
            let option_text = lang
                .to_possible_value()
                .map(|value| value.get_name().to_string())
                .unwrap_or_default();
            let language = Language::from(*lang);
            assert_eq!(language.as_str(), option_text);
        }
    }

    #[test]
    fn the_accepted_languages_are_those_with_built_in_rules() {
        let set = torvon_rules::builtin_rules().expect("the catalogue loads");
        let with_rules: Vec<Language> = Language::ALL
            .iter()
            .copied()
            .filter(|language| set.rules().iter().any(|rule| rule.language == *language))
            .collect();
        let accepted: Vec<Language> = Lang::value_variants()
            .iter()
            .map(|lang| Language::from(*lang))
            .collect();
        assert_eq!(accepted, with_rules);
    }
}
