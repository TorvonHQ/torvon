//! The summary table: one line per algorithm.

use super::algorithm_line::{self, AlgorithmLine, Use};
use crate::model::Report;
use crate::text_layout::{heading, Marker, Paint};

/// The most algorithms listed.
const LISTED: usize = 8;

const TITLES: [&str; 4] = ["ALGORITHM", "QUANTUM-VULNERABLE", "CODE", "TESTS"];

fn columns(line: &AlgorithmLine) -> [String; 4] {
    let uses: Vec<&str> = line.uses.iter().copied().map(Use::word).collect();
    let uses = if uses.is_empty() {
        "-".to_string()
    } else {
        uses.join(", ")
    };
    [
        line.name.clone(),
        uses,
        line.main.to_string(),
        line.test.to_string(),
    ]
}

fn row(cells: &[String; 4], widths: [usize; 4], last: &str) -> String {
    let [name, uses, main, test] = cells;
    let [a, b, c, d] = widths;
    format!("  {name:a$}  {uses:b$}  {main:>c$}  {test:>d$}  {last}")
}

fn worst(line: &AlgorithmLine, paint: Paint) -> String {
    let word = line
        .worst()
        .map_or_else(String::new, |s| paint.word(Marker::Severity(s)));
    if line.main == 0 {
        format!("{word} · tests only")
    } else {
        word
    }
}

pub(super) fn lines(report: &Report, paint: Paint) -> Vec<String> {
    let all = algorithm_line::all(&report.findings);
    if all.is_empty() {
        return Vec::new();
    }
    let titles = TITLES.map(str::to_string);
    let rows: Vec<[String; 4]> = all.iter().take(LISTED).map(columns).collect();
    let mut widths = [0; 4];
    for cells in rows.iter().chain(std::iter::once(&titles)) {
        for (width, text) in widths.iter_mut().zip(cells) {
            *width = (*width).max(text.chars().count());
        }
    }
    let mut lines = heading("Summary");
    lines.push(row(&titles, widths, "WORST"));
    lines.extend(
        rows.iter()
            .zip(&all)
            .map(|(cells, line)| row(cells, widths, &worst(line, paint))),
    );
    if all.len() > LISTED {
        lines.push(format!("  and {} more", all.len() - LISTED));
    }
    lines
}
