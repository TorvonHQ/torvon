//! The limit flags and `--strict`: a file that cannot be finished is listed, and `--strict`
//! turns that into an exit code.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::fs;

use tempfile::TempDir;
use torvon_cbom::{validate_cbom, Verdict};
use torvon_command::torvon;

fn run(root: &str, extra: &[&str]) -> std::process::Output {
    torvon()
        .env("SOURCE_DATE_EPOCH", "1700000000")
        .args(["scan", "repo", root])
        .args(extra)
        .output()
        .expect("run torvon")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("UTF-8")
}

/// A tree with one Java file larger than the size limit used by the tests below.
fn tree_with_a_large_source() -> TempDir {
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("Big.java"),
        "class Big { int a; }\n".repeat(20),
    )
    .expect("write");
    fs::write(dir.path().join("Small.java"), "class S {}\n").expect("write");
    dir
}

#[test]
fn a_source_file_over_the_size_limit_is_listed_by_name_in_the_summary_and_the_cbom() {
    let dir = tree_with_a_large_source();
    let output = run(
        dir.path().to_str().expect("path"),
        &["--max-file-size", "100B"],
    );
    assert_eq!(output.status.code(), Some(0));
    let stderr = text(&output.stderr);
    assert!(stderr.contains("incomplete 1 (too-large 1)"), "{stderr}");
    assert!(
        stderr.contains("incomplete: Big.java (too-large)"),
        "{stderr}"
    );
    let cbom = text(&output.stdout);
    assert!(cbom.contains("\"torvon:incomplete:0:file\""), "{cbom}");
    assert!(cbom.contains("Big.java"), "{cbom}");
    assert_eq!(validate_cbom(cbom.as_bytes()), Verdict::Valid);
}

#[test]
fn strict_turns_an_incomplete_source_into_exit_1() {
    let dir = tree_with_a_large_source();
    let root = dir.path().to_str().expect("path");
    let limit = ["--max-file-size", "100B"];
    assert_eq!(run(root, &limit).status.code(), Some(0));
    let mut strict = limit.to_vec();
    strict.push("--strict");
    assert_eq!(run(root, &strict).status.code(), Some(1));
}

#[test]
fn strict_does_not_fail_a_complete_scan() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("A.java"), "class A {}\n").expect("write");
    let output = run(dir.path().to_str().expect("path"), &["--strict"]);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_binary_file_with_a_source_name_is_listed_but_does_not_trip_strict() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("Odd.java"), b"class\0Odd {}").expect("write");
    let output = run(dir.path().to_str().expect("path"), &["--strict"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(text(&output.stderr).contains("incomplete: Odd.java (binary)"));
}

#[test]
fn the_limit_flags_are_checked() {
    let dir = TempDir::new().expect("temp dir");
    let root = dir.path().to_str().expect("path");
    for flags in [
        ["--file-timeout", "fast"],
        ["--file-timeout", "0s"],
        ["--max-matches", "0"],
        ["--max-matches", "many"],
    ] {
        let output = run(root, &flags);
        assert_eq!(output.status.code(), Some(2), "{flags:?}");
        assert!(output.stdout.is_empty(), "{flags:?}");
    }
}

#[test]
fn a_match_limit_of_one_lists_the_file_that_reaches_it() {
    let dir = TempDir::new().expect("temp dir");
    let calls = "MessageDigest.getInstance(\"MD5\"); ".repeat(5);
    fs::write(
        dir.path().join("Many.java"),
        format!("import java.security.KeyPairGenerator;\nclass M {{ KeyPairGenerator k; void f() {{ {calls} k.initialize(1024); k.initialize(2048); }} }}\n"),
    )
    .expect("write");
    let output = run(
        dir.path().to_str().expect("path"),
        &["--max-matches", "1", "--strict"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("incomplete: Many.java (match-limit)"));
}
