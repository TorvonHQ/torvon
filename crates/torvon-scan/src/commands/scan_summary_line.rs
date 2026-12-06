//! The text printed on standard error at the end of a scan. Counts, relative paths and an
//! elapsed time only; never source text.

use std::time::Duration;

use torvon_cbom::IncompleteReason;
use torvon_detect::ScanSummary;
use torvon_rules::Severity;
use torvon_vfs::SkipReason;

/// Incomplete files named after the summary line; the rest are in the CBOM.
const NAMED_INCOMPLETE: usize = 20;

/// The summary line, then the incomplete files by name when there are any.
#[must_use]
pub fn lines(summary: &ScanSummary, elapsed: Duration) -> Vec<String> {
    let mut lines = vec![main_line(summary, elapsed)];
    if !summary.incomplete.is_empty() {
        lines.push(incomplete_line(summary));
    }
    lines
}

/// The warning for a scan that read no source file.
pub const EMPTY_SCAN_WARNING: &str = "warning: 0 files analyzed";

fn main_line(summary: &ScanSummary, elapsed: Duration) -> String {
    let mut parts = vec![format!(
        "scanned {} files{}",
        summary.files_analyzed,
        read_parts(summary)
    )];
    parts.extend(skipped_part(summary));
    parts.extend(incomplete_part(summary));
    format!(
        "{}; {}; pqc-vulnerable {}; {}",
        parts.join(", "),
        findings_part(summary),
        summary.pqc_vulnerable,
        seconds(elapsed)
    )
}

/// The parenthesis after the file count: configuration files, manifests, then the parse errors
/// of code and of configuration. Empty when there is nothing to say.
fn read_parts(summary: &ScanSummary) -> String {
    let mut parts = Vec::new();
    if summary.config_files > 0 {
        parts.push(format!("config {}", summary.config_files));
    }
    if summary.manifest_files > 0 {
        parts.push(format!("manifests {}", summary.manifest_files));
    }
    if summary.files_with_parse_errors > 0 {
        parts.push(format!(
            "{} with parse errors",
            summary.files_with_parse_errors
        ));
    }
    if summary.config_parse_errors > 0 {
        parts.push(format!(
            "{} config with parse errors",
            summary.config_parse_errors
        ));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(", "))
    }
}

fn skipped_part(summary: &ScanSummary) -> Option<String> {
    let mut parts = Vec::new();
    if summary.not_source > 0 {
        parts.push(format!("not-source {}", summary.not_source));
    }
    if summary.declaration_files > 0 {
        parts.push(format!("declaration-file {}", summary.declaration_files));
    }
    for reason in SkipReason::ALL {
        let found = summary.skipped.count(reason);
        if found > 0 {
            parts.push(format!("{} {found}", skip_name(reason)));
        }
    }
    let total: u64 = u64::from(summary.not_source)
        + u64::from(summary.declaration_files)
        + summary.skipped.total();
    (total > 0).then(|| format!("skipped {total} ({})", parts.join(", ")))
}

fn incomplete_part(summary: &ScanSummary) -> Option<String> {
    let total = summary.incomplete.len() + summary.incomplete_more as usize;
    if total == 0 {
        return None;
    }
    let mut counts: Vec<(IncompleteReason, usize)> = Vec::new();
    for entry in &summary.incomplete {
        match counts
            .iter_mut()
            .find(|(reason, _)| *reason == entry.reason)
        {
            Some((_, found)) => *found += 1,
            None => counts.push((entry.reason, 1)),
        }
    }
    let parts: Vec<String> = counts
        .iter()
        .map(|(reason, found)| format!("{} {found}", reason.as_str()))
        .collect();
    let more = if summary.incomplete_more > 0 {
        format!(", {} more", summary.incomplete_more)
    } else {
        String::new()
    };
    Some(format!("incomplete {total} ({}{more})", parts.join(", ")))
}

fn findings_part(summary: &ScanSummary) -> String {
    let counts: Vec<String> = Severity::ALL
        .iter()
        .map(|severity| format!("{} {}", summary.findings_of(*severity), severity.as_str()))
        .collect();
    format!(
        "{} findings: {}",
        summary.findings_total(),
        counts.join(", ")
    )
}

fn incomplete_line(summary: &ScanSummary) -> String {
    let named: Vec<String> = summary
        .incomplete
        .iter()
        .take(NAMED_INCOMPLETE)
        .map(|entry| format!("{} ({})", printable(&entry.file), entry.reason.as_str()))
        .collect();
    let total = summary.incomplete.len() + summary.incomplete_more as usize;
    let rest = total.saturating_sub(named.len());
    let tail = if rest > 0 {
        format!(", and {rest} more in the CBOM")
    } else {
        String::new()
    };
    format!("incomplete: {}{tail}", named.join(", "))
}

/// A file name as safe terminal text: control characters (escape sequences, line breaks)
/// become `\u{..}` so a hostile name cannot forge or rewrite a summary line.
fn printable(name: &str) -> String {
    name.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_unicode().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

fn seconds(elapsed: Duration) -> String {
    format!("{:.1}s", elapsed.as_secs_f64())
}

const fn skip_name(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::TooLarge => "too-large",
        SkipReason::TooDeep => "too-deep",
        SkipReason::SymlinkOutsideRoot => "symlink-outside-root",
        SkipReason::Symlink => "symlink",
        SkipReason::Unreadable => "unreadable",
        SkipReason::Binary => "binary",
        SkipReason::Special => "special",
    }
}

#[cfg(test)]
mod tests {
    use super::{lines, printable, skip_name};
    use std::time::Duration;
    use torvon_cbom::{IncompleteEntry, IncompleteReason};
    use torvon_detect::ScanSummary;
    use torvon_rules::Severity;
    use torvon_vfs::SkipReason;

    fn summary() -> ScanSummary {
        let mut summary = ScanSummary {
            files_analyzed: 4,
            files_with_parse_errors: 1,
            not_source: 3,
            ..ScanSummary::default()
        };
        summary.count_finding(Severity::High);
        summary.count_finding(Severity::Critical);
        summary
    }

    #[test]
    fn a_hostile_file_name_cannot_carry_control_characters() {
        let shown = printable("a\u{1b}[2Jb\nforged: line.java");
        assert!(!shown.chars().any(char::is_control));
        assert!(shown.contains("\\u{1b}") && shown.contains("\\u{a}"));
    }

    #[test]
    fn the_main_line_has_counts_findings_and_the_elapsed_time() {
        let text = lines(&summary(), Duration::from_millis(1800));
        assert_eq!(
            text,
            ["scanned 4 files (1 with parse errors), skipped 3 (not-source 3); 2 findings: 1 critical, 1 high, 0 medium, 0 low, 0 info; pqc-vulnerable 0; 1.8s"]
        );
    }

    fn first_part(scan: &ScanSummary) -> String {
        let line = &lines(scan, Duration::ZERO)[0];
        line.split(';').next().unwrap_or_default().to_string()
    }

    #[test]
    fn the_configuration_count_follows_the_file_count() {
        let none = ScanSummary {
            files_analyzed: 12,
            ..ScanSummary::default()
        };
        assert_eq!(first_part(&none), "scanned 12 files");
        let some = ScanSummary {
            config_files: 3,
            ..none.clone()
        };
        assert_eq!(first_part(&some), "scanned 12 files (config 3)");
    }

    #[test]
    fn the_manifest_count_follows_the_configuration_count() {
        let scan = ScanSummary {
            files_analyzed: 12,
            config_files: 3,
            manifest_files: 2,
            ..ScanSummary::default()
        };
        assert_eq!(
            first_part(&scan),
            "scanned 12 files (config 3, manifests 2)"
        );
    }

    #[test]
    fn code_and_configuration_parse_errors_have_their_own_parts() {
        let scan = ScanSummary {
            files_analyzed: 12,
            files_with_parse_errors: 2,
            config_files: 3,
            config_parse_errors: 1,
            ..ScanSummary::default()
        };
        assert_eq!(
            first_part(&scan),
            "scanned 12 files (config 3, 2 with parse errors, 1 config with parse errors)"
        );
    }

    #[test]
    fn only_configuration_gives_zero_code_files_and_the_count() {
        let scan = ScanSummary {
            config_files: 3,
            ..ScanSummary::default()
        };
        assert_eq!(first_part(&scan), "scanned 0 files (config 3)");
    }

    #[test]
    fn declaration_files_are_shown_after_not_source_and_counted_in_the_total() {
        let scan = ScanSummary {
            declaration_files: 3,
            ..summary()
        };
        let text = lines(&scan, Duration::from_millis(1800));
        assert!(
            text[0].starts_with("scanned 4 files (1 with parse errors), skipped 6 (not-source 3, declaration-file 3);"),
            "{}",
            text[0]
        );
        let only = ScanSummary {
            declaration_files: 2,
            not_source: 0,
            ..summary()
        };
        assert!(lines(&only, Duration::ZERO)[0].contains("skipped 2 (declaration-file 2)"));
        let none = lines(&summary(), Duration::ZERO);
        assert!(!none[0].contains("declaration-file"));
    }

    #[test]
    fn incomplete_files_are_counted_and_named_on_a_second_line() {
        let mut scan = summary();
        scan.set_incomplete(vec![
            IncompleteEntry {
                file: "src/Big.java".to_string(),
                reason: IncompleteReason::TooLarge,
            },
            IncompleteEntry {
                file: "src/Slow.java".to_string(),
                reason: IncompleteReason::TimeLimit,
            },
        ]);
        let text = lines(&scan, Duration::from_secs(2));
        assert!(
            text[0].contains("incomplete 2 (too-large 1, time-limit 1)"),
            "{}",
            text[0]
        );
        assert_eq!(
            text[1],
            "incomplete: src/Big.java (too-large), src/Slow.java (time-limit)"
        );
    }

    #[test]
    fn at_most_twenty_names_are_printed_and_the_rest_is_a_count() {
        let mut scan = summary();
        scan.set_incomplete(
            (0..25)
                .map(|n| IncompleteEntry {
                    file: format!("f{n:02}.java"),
                    reason: IncompleteReason::TooLarge,
                })
                .collect(),
        );
        let second = &lines(&scan, Duration::ZERO)[1];
        assert_eq!(second.matches(".java (too-large)").count(), 20);
        assert!(second.ends_with("and 5 more in the CBOM"), "{second}");
    }

    #[test]
    fn walker_skips_are_named_by_reason() {
        for reason in SkipReason::ALL {
            assert!(!skip_name(reason).is_empty());
        }
    }
}
