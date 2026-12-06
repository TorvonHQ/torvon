//! The readable form of `rules list`: header, aligned rows and a count.
//!
//! Pure: it turns rules into lines and never writes to a stream.

use crate::rule_line::{ListedRow, COLUMN_NAMES, SEVERITY_COLUMN};
use crate::severity_style::styled;
use torvon_rules::Severity;

const HEADER: [&str; 5] = COLUMN_NAMES;
const GAP: &str = "  ";
const LAST_COLUMN: usize = HEADER.len() - 1;

/// The lines to print for `rows`, in the order given. The severity cell is styled
/// when `color` is set; padding is computed on the plain text, so columns stay aligned.
pub fn render(rows: &[ListedRow<'_>], color: bool) -> Vec<String> {
    if rows.is_empty() {
        return vec![count_line(0)];
    }
    let widths = widths(rows);
    let mut lines = vec![row_line(&HEADER, &widths, None)];
    for row in rows {
        let style = color.then_some(row.severity);
        lines.push(row_line(&row.cells, &widths, style));
    }
    lines.push(String::new());
    lines.push(count_line(rows.len()));
    lines
}

fn widths(rows: &[ListedRow<'_>]) -> [usize; 5] {
    let mut widths = HEADER.map(|cell| cell.chars().count());
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(&row.cells) {
            *width = (*width).max(cell.chars().count());
        }
    }
    widths
}

fn row_line(cells: &[&str; 5], widths: &[usize; 5], colorize: Option<Severity>) -> String {
    let mut line = String::new();
    for (index, (cell, width)) in cells.iter().zip(widths).enumerate() {
        if index > 0 {
            line.push_str(GAP);
        }
        if index == LAST_COLUMN {
            line.push_str(cell);
            continue;
        }
        let padded = format!("{cell:<width$}");
        match colorize {
            Some(severity) if index == SEVERITY_COLUMN => {
                line.push_str(&styled(severity, &padded));
            }
            _ => line.push_str(&padded),
        }
    }
    line
}

fn count_line(count: usize) -> String {
    let noun = if count == 1 { "rule" } else { "rules" };
    format!("{count} {noun}")
}

#[cfg(test)]
mod tests {
    use super::render;
    use crate::rule_line::ListedRow;
    use torvon_rules::{ContextWords, Language, Pattern, Rule, Severity, Track};

    fn rule(id: &str, language: Language, severity: Severity) -> Rule {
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
                severity,
                "r",
            )
        }
    }

    fn sample() -> Vec<Rule> {
        let mut rsa = rule("bc-rsa-key-size-java", Language::Java, Severity::High);
        rsa.algorithm = Some("RSA".to_string());
        rsa.track = Some(Track::B);
        vec![
            rule("a-go", Language::Go, Severity::Info),
            rsa,
            rule("weak-digest-python", Language::Python, Severity::Critical),
        ]
    }

    fn lines(rules: &[Rule], color: bool) -> Vec<String> {
        let rows: Vec<ListedRow<'_>> = rules.iter().map(ListedRow::from).collect();
        render(&rows, color)
    }

    fn strip_escapes(text: &str) -> String {
        let mut out = String::new();
        let mut in_escape = false;
        for ch in text.chars() {
            match (in_escape, ch) {
                (false, '\u{1b}') => in_escape = true,
                (true, 'm') => in_escape = false,
                (false, _) => out.push(ch),
                (true, _) => {}
            }
        }
        out
    }

    #[test]
    fn the_first_line_is_the_header() {
        let shown = lines(&sample(), false);
        let header: Vec<&str> = shown[0].split_whitespace().collect();
        assert_eq!(header, ["ID", "LANGUAGE", "ALGORITHM", "SEVERITY", "TRACK"]);
    }

    #[test]
    fn every_column_starts_at_the_same_offset_in_every_line() {
        let shown = lines(&sample(), false);
        let language_at = shown[0].find("LANGUAGE").expect("header has LANGUAGE");
        let severity_at = shown[0].find("SEVERITY").expect("header has SEVERITY");
        for line in &shown[1..4] {
            assert_eq!(&line[language_at - 2..language_at], "  ");
            assert!(line[language_at..].chars().next().is_some_and(|c| c != ' '));
            assert!(line[severity_at..].chars().next().is_some_and(|c| c != ' '));
        }
    }

    #[test]
    fn a_missing_algorithm_or_track_is_a_dash_and_ids_are_never_cut() {
        let shown = lines(&sample(), false);
        assert!(shown[1].starts_with("a-go "));
        assert!(shown[1].ends_with(" -"));
        assert!(shown[2].starts_with("bc-rsa-key-size-java  java"));
        assert!(shown[2].ends_with(" B"));
    }

    #[test]
    fn no_line_has_trailing_spaces() {
        for line in lines(&sample(), false) {
            assert_eq!(line, line.trim_end());
        }
    }

    #[test]
    fn a_blank_line_and_the_count_close_the_table() {
        let shown = lines(&sample(), false);
        assert_eq!(&shown[4..], ["", "3 rules"]);
    }

    #[test]
    fn one_rule_is_singular() {
        let one = vec![rule("a-go", Language::Go, Severity::Low)];
        assert_eq!(
            lines(&one, false).last().map(String::as_str),
            Some("1 rule")
        );
    }

    #[test]
    fn no_rules_is_only_the_count() {
        assert_eq!(lines(&[], false), ["0 rules"]);
    }

    #[test]
    fn the_table_layout_is_stable() {
        insta::assert_snapshot!("rule_table", lines(&sample(), false).join("\n"));
    }

    #[test]
    fn color_adds_escapes_only_around_severity_and_not_to_the_text() {
        let plain = lines(&sample(), false);
        let colored = lines(&sample(), true);
        assert!(plain.iter().all(|line| !line.contains('\u{1b}')));
        assert!(colored[1..4].iter().all(|line| line.contains('\u{1b}')));
        let stripped: Vec<String> = colored.iter().map(|l| strip_escapes(l)).collect();
        assert_eq!(stripped, plain);
    }
}
