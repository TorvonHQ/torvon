//! The summary line states the number of PQC-vulnerable findings.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod report_support;
mod torvon_command;

use report_support::{scan, tree};

fn run(case: &str, more: &[&str]) -> (Option<i32>, String) {
    let path = tree(case);
    let mut arguments = vec![path.to_str().expect("UTF-8 path")];
    arguments.extend(more);
    let output = scan(&arguments);
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    (output.status.code(), stderr)
}

#[test]
fn the_line_counts_the_vulnerable_findings_after_the_severities() {
    let (_, stderr) = run("java-mixed", &[]);
    assert!(stderr.contains("1 info; pqc-vulnerable 1; "), "{stderr}");
}

#[test]
fn zero_is_written_too() {
    let (_, stderr) = run("clean", &[]);
    assert!(stderr.contains("; pqc-vulnerable 0; "), "{stderr}");
}

#[test]
fn the_count_does_not_move_the_exit_code() {
    assert_eq!(run("java-mixed", &[]).0, Some(0));
    assert_eq!(run("java-mixed", &["--fail-on", "critical"]).0, Some(1));
    assert_eq!(run("clean", &["--fail-on", "info"]).0, Some(0));
}
