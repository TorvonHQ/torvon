//! Color and the column of severities. Widths are counted without escape codes.

use torvon_cbom::Severity;

/// The column, counted from 1, where a severity or `OK` starts.
pub(super) const MARKER_COLUMN: usize = 80;

/// What is written at the right of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Marker {
    Severity(Severity),
    Ok,
    Failed,
}

/// Whether severities and `OK` carry color.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Paint {
    pub(crate) color: bool,
}

impl Paint {
    /// The word of a marker, colored when color is on.
    pub(crate) fn word(self, marker: Marker) -> String {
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
    pub(crate) fn marked(self, line: String, marker: Option<Marker>) -> String {
        let Some(marker) = marker else {
            return line;
        };
        let width = line.chars().count();
        let pad = (MARKER_COLUMN - 1).saturating_sub(width).max(2);
        format!("{line}{}{}", " ".repeat(pad), self.word(marker))
    }
}
