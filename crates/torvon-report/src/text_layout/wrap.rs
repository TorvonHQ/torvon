//! Wraps text to the width of the report: a sentence at its spaces, a list at its items.

use super::paint::MARKER_COLUMN;

/// The longest line text is wrapped to.
const WIDTH: usize = 89;

/// `text` after `first`, continued after `indent`. A word is never cut.
pub(crate) fn paragraph(first: &str, indent: &str, text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = first.to_string();
    let mut empty = true;
    for word in text.split_whitespace() {
        if !empty && line.chars().count() + 1 + word.chars().count() > WIDTH {
            lines.push(std::mem::replace(&mut line, indent.to_string()));
            empty = true;
        }
        if !empty {
            line.push(' ');
        }
        line.push_str(word);
        empty = false;
    }
    lines.push(line);
    lines
}

/// `items` joined with commas after `prefix`, on as many lines as needed. The first line may be
/// narrower, to leave room for a marker. An item is never cut.
pub(crate) fn wrapped(prefix: &str, items: &[String], marked: bool) -> Vec<String> {
    let indent = " ".repeat(prefix.chars().count());
    let first_width = if marked { MARKER_COLUMN - 3 } else { WIDTH };
    let mut lines = Vec::new();
    let mut line = prefix.to_string();
    let mut empty = true;
    for (index, item) in items.iter().enumerate() {
        let comma = if index + 1 < items.len() { "," } else { "" };
        let width = if lines.is_empty() { first_width } else { WIDTH };
        if !empty && line.chars().count() + 1 + item.chars().count() + comma.len() > width {
            lines.push(std::mem::replace(&mut line, indent.clone()));
            empty = true;
        }
        let space = if empty { "" } else { " " };
        line = format!("{line}{space}{item}{comma}");
        empty = false;
    }
    lines.push(line);
    lines
}

#[cfg(test)]
mod tests {
    use super::{paragraph, WIDTH};

    #[test]
    fn a_short_text_stays_on_one_line() {
        assert_eq!(paragraph("  - ", "    ", "a b"), ["  - a b"]);
    }

    #[test]
    fn a_word_longer_than_the_line_is_not_cut() {
        let long = "x".repeat(WIDTH + 10);
        let lines = paragraph("", "  ", &format!("a {long} b"));
        assert_eq!(
            lines,
            ["a".to_string(), format!("  {long}"), "  b".to_string()]
        );
    }

    #[test]
    fn a_line_of_exactly_the_width_is_kept() {
        let text = format!("{} {}", "a".repeat(WIDTH - 2), "b");
        assert_eq!(paragraph("", "", &text).len(), 1);
        assert_eq!(paragraph(" ", "", &text).len(), 2);
    }
}
