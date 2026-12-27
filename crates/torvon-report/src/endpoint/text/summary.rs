//! The summary table: one line per target.

use crate::display_text::visible;
use crate::endpoint::model::EndpointView;
use crate::endpoint::overview;
use crate::text_layout::{Marker, Paint};

/// The columns of one target before its severity.
fn row(view: &EndpointView) -> [String; 3] {
    let host = visible(&view.label);
    if !overview::is_measured(view) {
        return [host, "-".to_string(), "-".to_string()];
    }
    let missing = if overview::certificate_unread(view) {
        "not read"
    } else {
        "none"
    };
    let key = view.certificates.first().map_or_else(
        || missing.to_string(),
        |leaf| visible(&overview::key_words(leaf)),
    );
    [host, overview::key_exchange_kind(view), key]
}

fn worst(view: &EndpointView, paint: Paint) -> String {
    if !overview::is_measured(view) {
        return paint.word(Marker::Failed);
    }
    let severity =
        overview::worst(view).map_or_else(|| "-".to_string(), |s| paint.word(Marker::Severity(s)));
    if overview::is_partial(view) {
        format!("{severity} · partial")
    } else {
        severity
    }
}

fn line(columns: &[String; 3], widths: [usize; 3], last: &str) -> String {
    let [host, kind, key] = columns;
    let [a, b, c] = widths;
    format!("  {host:a$}  {kind:b$}  {key:c$}  {last}")
}

pub(super) fn lines(ordered: &[&EndpointView], paint: Paint) -> Vec<String> {
    let heading = ["HOST", "KEY EXCHANGE", "CERTIFICATE"].map(str::to_string);
    let rows: Vec<[String; 3]> = ordered.iter().map(|view| row(view)).collect();
    let mut widths = [0; 3];
    for columns in rows.iter().chain(std::iter::once(&heading)) {
        for (width, text) in widths.iter_mut().zip(columns) {
            *width = (*width).max(text.chars().count());
        }
    }
    let mut lines = vec![
        String::new(),
        "── Summary ──".to_string(),
        line(&heading, widths, "WORST"),
    ];
    lines.extend(
        rows.iter()
            .zip(ordered)
            .map(|(columns, view)| line(columns, widths, &worst(view, paint))),
    );
    lines
}
