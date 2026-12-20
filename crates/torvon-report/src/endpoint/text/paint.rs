//! Columns, wrapping and color of the text report. Widths are counted without escape codes.

use torvon_cbom::Severity;

/// The column, counted from 1, where a severity or `OK` starts.
const MARKER_COLUMN: usize = 80;
/// The longest line a list is wrapped to.
const LIST_WIDTH: usize = 89;

/// What is written at the right of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Marker {
    Severity(Severity),
    Ok,
    Failed,
}

/// Whether severities and `OK` carry color.
#[derive(Debug, Clone, Copy)]
pub(super) struct Paint {
    pub(super) color: bool,
}

impl Paint {
    /// The word of a marker, colored when color is on.
    pub(super) fn word(self, marker: Marker) -> String {
        let (word, code) = match marker {
            Marker::Ok => ("OK".to_string(), "32"),
            Marker::Failed => ("FAILED".to_string(), "31"),
            Marker::Severity(severity) => {
                let code = match severity {
                    Severity::Critical => "1;31",
                    Severity::High => "31",
                    Severity::Medium => "33",
                    Severity::Low => "36",
                    Severity::Informational => "34",
                };
                (severity.as_str().to_ascii_uppercase(), code)
            }
        };
        if self.color {
            format!("\u{1b}[{code}m{word}\u{1b}[0m")
        } else {
            word
        }
    }

    /// `line` with the marker at its column, or two spaces after a line that reaches it.
    pub(super) fn marked(self, line: String, marker: Option<Marker>) -> String {
        let Some(marker) = marker else {
            return line;
        };
        let width = line.chars().count();
        let pad = (MARKER_COLUMN - 1).saturating_sub(width).max(2);
        format!("{line}{}{}", " ".repeat(pad), self.word(marker))
    }
}

/// `items` joined with commas after `prefix`, on as many lines as needed. The first line may be
/// narrower, to leave room for a marker. An item is never cut.
pub(super) fn wrapped(prefix: &str, items: &[String], marked: bool) -> Vec<String> {
    let indent = " ".repeat(prefix.chars().count());
    let first_width = if marked {
        MARKER_COLUMN - 3
    } else {
        LIST_WIDTH
    };
    let mut lines = Vec::new();
    let mut line = prefix.to_string();
    let mut empty = true;
    for (index, item) in items.iter().enumerate() {
        let comma = if index + 1 < items.len() { "," } else { "" };
        let width = if lines.is_empty() {
            first_width
        } else {
            LIST_WIDTH
        };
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
