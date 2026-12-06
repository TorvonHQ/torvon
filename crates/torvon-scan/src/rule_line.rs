//! One rule as one line of `rules list`: five columns separated by single TABs.
//!
//! The column order and the `-` for an empty column are a command-line contract.

use torvon_rules::{Library, Rule, Severity};

/// Shown in place of an empty column, so every line has the same number of columns.
const EMPTY_COLUMN: &str = "-";

/// The column names, in the order `rule_cells` returns the cells.
pub const COLUMN_NAMES: [&str; 5] = ["ID", "LANGUAGE", "ALGORITHM", "SEVERITY", "TRACK"];

/// Position of the severity column in `rule_cells` and `COLUMN_NAMES`.
pub const SEVERITY_COLUMN: usize = 3;

/// One row of `rules list`: the text of each column, and the severity that colors it.
pub struct ListedRow<'a> {
    /// In the order of [`COLUMN_NAMES`].
    pub cells: [&'a str; 5],
    /// The severity shown in its column.
    pub severity: Severity,
}

impl<'a> From<&'a Rule> for ListedRow<'a> {
    fn from(rule: &'a Rule) -> Self {
        Self {
            cells: rule_cells(rule),
            severity: rule.severity,
        }
    }
}

/// A library shows its package type in the language column; it has no algorithm or track and
/// its severity is always `info`.
impl<'a> From<&'a Library> for ListedRow<'a> {
    fn from(library: &'a Library) -> Self {
        Self {
            cells: [
                library.id.as_str(),
                library.package_type.as_str(),
                EMPTY_COLUMN,
                Severity::Info.as_str(),
                EMPTY_COLUMN,
            ],
            severity: Severity::Info,
        }
    }
}

/// `id`, `language`, `algorithm`, `severity`, `track`, as the text shown for each column.
fn rule_cells(rule: &Rule) -> [&str; 5] {
    [
        rule.id.as_str(),
        rule.language.as_str(),
        rule.algorithm.as_deref().unwrap_or(EMPTY_COLUMN),
        rule.severity.as_str(),
        rule.track.map_or(EMPTY_COLUMN, |track| track.as_str()),
    ]
}

/// The cells joined by TABs, without the final newline.
pub fn plain_line(row: &ListedRow<'_>) -> String {
    row.cells.join("\t")
}

#[cfg(test)]
mod tests {
    use super::{plain_line, rule_cells, ListedRow};
    use torvon_rules::{ContextWords, Language, Pattern, Rule, Severity, Track};

    fn rule() -> Rule {
        Rule {
            positive: vec!["p".to_string()],
            negative: vec!["n".to_string()],
            algorithm: Some("RSA".to_string()),
            track: Some(Track::B),
            ..Rule::new(
                "weak-rsa-key",
                Language::Go,
                Pattern::Regex {
                    expression: "x".to_string(),
                    context: ContextWords::default(),
                },
                Severity::High,
                "r",
            )
        }
    }

    fn rule_line(rule: &Rule) -> String {
        plain_line(&ListedRow::from(rule))
    }

    #[test]
    fn a_full_rule_has_five_columns_in_the_documented_order() {
        assert_eq!(rule_line(&rule()), "weak-rsa-key\tgo\tRSA\thigh\tB");
    }

    #[test]
    fn a_missing_algorithm_or_track_is_a_dash() {
        let mut anti_pattern = rule();
        anti_pattern.algorithm = None;
        anti_pattern.track = None;
        assert_eq!(rule_line(&anti_pattern), "weak-rsa-key\tgo\t-\thigh\t-");
    }

    #[test]
    fn the_severity_column_position_matches_the_names_and_the_cells() {
        assert_eq!(super::COLUMN_NAMES[super::SEVERITY_COLUMN], "SEVERITY");
        assert_eq!(rule_cells(&rule())[super::SEVERITY_COLUMN], "high");
    }

    #[test]
    fn a_line_has_no_trailing_space_or_newline() {
        let line = rule_line(&rule());
        assert!(!line.ends_with(' ') && !line.ends_with('\n'));
        assert_eq!(line.split('\t').count(), 5);
    }
}
