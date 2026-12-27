//! `scan endpoint` refuses arguments it cannot act on, before any connection (spec 005,
//! `contracts/cli.md`). Every target here is a name reserved for documentation.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use torvon_command::torvon;

/// Runs `scan endpoint` with `args` and returns the exit code, standard output and error.
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let output = torvon()
        .args(["scan", "endpoint"])
        .args(args)
        .output()
        .expect("run torvon");
    let text = |bytes| String::from_utf8(bytes).expect("UTF-8");
    (
        output.status.code(),
        text(output.stdout),
        text(output.stderr),
    )
}

fn assert_refused(args: &[&str], expected: &str) {
    let (code, stdout, stderr) = run(args);
    assert_eq!(code, Some(2), "{args:?}: {stderr}");
    assert!(stdout.is_empty(), "{args:?}: {stdout}");
    assert!(stderr.contains(expected), "{args:?}: {stderr}");
}

#[test]
fn a_target_or_a_targets_file_is_needed() {
    assert_refused(&[], "no target given");
}

#[test]
fn a_server_name_is_for_one_target_only() {
    let expected = "--sni applies to a single target";
    assert_refused(&["--sni", "n.example", "a.example", "b.example"], expected);
    assert_refused(&["--sni", "n.example", "--targets", "list.txt"], expected);
}

#[test]
fn sarif_is_refused_by_name() {
    assert_refused(
        &["a.example", "--format", "sarif"],
        "SARIF describes source files",
    );
}

#[test]
fn summary_is_only_for_the_text_report() {
    let expected = "--summary applies to --format text";
    assert_refused(&["a.example", "--summary"], expected);
    assert_refused(&["a.example", "--format", "json", "--summary"], expected);
}

#[test]
fn concurrency_starts_at_one() {
    assert_refused(&["a.example", "--concurrency", "0"], "--concurrency");
}

#[test]
fn a_timeout_needs_a_number_and_a_unit() {
    assert_refused(&["a.example", "--timeout", "5"], "--timeout");
}

#[test]
fn several_formats_need_a_directory() {
    assert_refused(&["a.example", "--format", "cbom,json"], "--out is required");
}

#[test]
fn a_bad_target_is_refused_without_repeating_its_text() {
    let (code, _, stderr) = run(&["user:hunter2@a.example"]);
    assert_eq!(code, Some(2), "{stderr}");
    assert!(stderr.contains("invalid target"), "{stderr}");
    assert!(!stderr.contains("hunter2"), "{stderr}");
}

/// Standard output is a pipe here, so no `--format` means the CBOM, which `--summary` refuses.
#[test]
fn without_a_terminal_the_default_is_the_cbom_and_an_empty_variable_changes_nothing() {
    let output = torvon()
        .env("TORVON_FORMAT", "")
        .args(["scan", "endpoint", "a.example", "--summary"])
        .output()
        .expect("run torvon");
    let stderr = String::from_utf8(output.stderr).expect("UTF-8");
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("--summary applies to --format text"),
        "{stderr}"
    );
}
