//! `torvon rules list`: prints what the binary detects, one rule or known library per line.

use crate::args::rules_list::RulesListArgs;
use crate::cli_error::CliError;
use crate::exit_status::ExitStatus;
use crate::presentation::Presentation;
use crate::rule_line::{plain_line, ListedRow};
use crate::rule_table;
use crate::stream_writer::write_line;
use std::io;
use torvon_rules::{Language, RuleSet};

/// Runs `rules list` over the already-loaded rule set.
pub fn run(
    args: &RulesListArgs,
    rules: &dyn RuleSet,
    presentation: Presentation,
) -> Result<ExitStatus, CliError> {
    let languages: Vec<Language> = args.lang.iter().map(|lang| (*lang).into()).collect();
    let mut out = io::stdout().lock();
    for line in lines(rules, &languages, presentation) {
        write_line(&mut out, &line)?;
    }
    Ok(ExitStatus::Completed)
}

/// The lines to print: the rules and libraries of the given languages (all when empty), sorted
/// by id.
fn lines(rules: &dyn RuleSet, languages: &[Language], presentation: Presentation) -> Vec<String> {
    let libraries = rules
        .libraries()
        .iter()
        .filter(|library| library.selected_by(languages));
    let mut selected: Vec<ListedRow<'_>> = rules
        .for_languages(languages)
        .into_iter()
        .map(ListedRow::from)
        .chain(libraries.map(ListedRow::from))
        .collect();
    selected.sort_by_key(|row| row.cells[0]);
    match presentation {
        Presentation::Plain => selected.iter().map(plain_line).collect(),
        Presentation::Table { color } => rule_table::render(&selected, color),
    }
}

#[cfg(test)]
mod tests {
    use super::lines;
    use crate::presentation::Presentation;
    use torvon_rules::{ContextWords, Language, LoadedRuleSet, Pattern, Rule, Severity};

    fn rule(id: &str, language: Language) -> Rule {
        Rule {
            positive: vec!["p".to_string()],
            negative: vec!["n".to_string()],
            ..Rule::new(
                id,
                language,
                Pattern::Regex {
                    expression: "x".to_string(),
                    context: ContextWords::default(),
                },
                Severity::Medium,
                "r",
            )
        }
    }

    fn set() -> LoadedRuleSet {
        LoadedRuleSet::new(vec![
            rule("c-go", Language::Go),
            rule("a-java", Language::Java),
            rule("b-python", Language::Python),
        ])
    }

    fn ids(lines: &[String]) -> Vec<&str> {
        lines
            .iter()
            .filter_map(|line| line.split('\t').next())
            .collect()
    }

    #[test]
    fn every_rule_is_listed_sorted_by_id() {
        let all = lines(&set(), &[], Presentation::Plain);
        assert_eq!(ids(&all), ["a-java", "b-python", "c-go"]);
    }

    #[test]
    fn one_language_keeps_only_its_rules() {
        let go = lines(&set(), &[Language::Go], Presentation::Plain);
        assert_eq!(ids(&go), ["c-go"]);
    }

    #[test]
    fn two_languages_keep_the_id_order() {
        let both = lines(
            &set(),
            &[Language::Python, Language::Java],
            Presentation::Plain,
        );
        assert_eq!(ids(&both), ["a-java", "b-python"]);
    }

    #[test]
    fn a_language_without_rules_gives_no_lines() {
        assert!(lines(&set(), &[Language::Csharp], Presentation::Plain).is_empty());
        assert!(lines(&LoadedRuleSet::default(), &[], Presentation::Plain).is_empty());
    }

    #[test]
    fn plain_lines_have_no_header_no_blank_and_no_count() {
        let shown = lines(&set(), &[], Presentation::Plain);
        assert_eq!(shown.len(), 3);
        assert!(shown.iter().all(|line| line.split('\t').count() == 5));
    }

    #[test]
    fn the_table_counts_only_the_filtered_rules() {
        let shown = lines(
            &set(),
            &[Language::Go],
            Presentation::Table { color: false },
        );
        assert_eq!(shown.last().map(String::as_str), Some("1 rule"));
    }
}
