//! `--version` is one line with the documented shape.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod successful_stdout;
mod torvon_command;

use successful_stdout::stdout_of;

#[test]
fn version_is_one_line_with_revision_cyclonedx_and_rule_count() {
    let text = stdout_of(&["--version"]);
    assert_eq!(text.lines().count(), 1, "one line only: {text:?}");
    let line = text.trim_end();
    let rest = line.strip_prefix("torvon ").expect("starts with the name");
    let (semver, rest) = rest.split_once(" (").expect("revision in parentheses");
    assert_eq!(semver.split('.').count(), 3, "semver: {semver}");
    let (revision, rest) = rest.split_once(") ").expect("closing parenthesis");
    assert!(!revision.is_empty() && !revision.contains(' '));
    // The count in the version line is the number of lines `rules list` prints.
    let listed = stdout_of(&["rules", "list"]).lines().count();
    assert_eq!(rest, format!("cyclonedx-1.6 rules-{listed}"));
}
