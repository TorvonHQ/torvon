//! The help screens match the approved text.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::successful_stdout;
use crate::torvon_command;

use successful_stdout::stdout_of;
use torvon_command::torvon;

#[test]
fn root_help_matches_the_approved_text() {
    insta::assert_snapshot!("root", stdout_of(&["--help"]));
}

#[test]
fn scan_help_matches_the_approved_text() {
    insta::assert_snapshot!("scan", stdout_of(&["scan", "--help"]));
}

#[test]
fn scan_repo_help_matches_the_approved_text() {
    insta::assert_snapshot!("scan_repo", stdout_of(&["scan", "repo", "--help"]));
}

#[test]
fn scan_endpoint_help_matches_the_approved_text() {
    insta::assert_snapshot!("scan_endpoint", stdout_of(&["scan", "endpoint", "--help"]));
}

#[test]
fn validate_help_matches_the_approved_text() {
    insta::assert_snapshot!("validate", stdout_of(&["validate", "--help"]));
}

#[test]
fn rules_list_help_matches_the_approved_text() {
    insta::assert_snapshot!("rules_list", stdout_of(&["rules", "list", "--help"]));
}

#[test]
fn langs_list_help_matches_the_approved_text() {
    insta::assert_snapshot!("langs_list", stdout_of(&["langs", "list", "--help"]));
}

fn words_at_width(columns: &str) -> String {
    let output = torvon()
        .env("COLUMNS", columns)
        .args(["scan", "repo", "--help"])
        .output()
        .expect("run torvon");
    let text = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn wording_does_not_change_with_terminal_width() {
    assert_eq!(words_at_width("60"), words_at_width("140"));
}
