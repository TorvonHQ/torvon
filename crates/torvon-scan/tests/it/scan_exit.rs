//! The exit code follows `--fail-on`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::path::{Path, PathBuf};

use torvon_command::torvon;

fn tree(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/trees")
        .join(name)
}

fn exit_code(arguments: &[&str]) -> Option<i32> {
    torvon()
        .args(["scan", "repo"])
        .args(arguments)
        .output()
        .expect("run torvon")
        .status
        .code()
}

fn with_tree(name: &str, extra: &[&str]) -> Option<i32> {
    let path = tree(name);
    let mut arguments = vec![path.to_str().expect("UTF-8 path")];
    arguments.extend_from_slice(extra);
    exit_code(&arguments)
}

#[test]
fn a_clean_tree_exits_0_at_every_level() {
    for level in ["critical", "high", "medium", "low", "info", "none"] {
        assert_eq!(
            with_tree("clean", &["--fail-on", level]),
            Some(0),
            "{level}"
        );
    }
}

#[test]
fn one_high_finding_exits_1_at_high_and_0_at_critical() {
    assert_eq!(with_tree("one-high", &["--fail-on", "high"]), Some(1));
    assert_eq!(with_tree("one-high", &["--fail-on", "medium"]), Some(1));
    assert_eq!(with_tree("one-high", &["--fail-on", "info"]), Some(1));
    assert_eq!(with_tree("one-high", &["--fail-on", "critical"]), Some(0));
    assert_eq!(with_tree("one-high", &["--fail-on", "none"]), Some(0));
    assert_eq!(with_tree("one-high", &[]), Some(0));
}

#[test]
fn the_environment_sets_the_level_and_beats_the_flag() {
    let path = tree("one-high");
    let status = torvon()
        .env("TORVON_FAIL_ON", "high")
        .args(["scan", "repo", path.to_str().expect("UTF-8 path")])
        .args(["--fail-on", "critical"])
        .output()
        .expect("run torvon")
        .status;
    assert_eq!(status.code(), Some(1));
}

#[test]
fn a_missing_path_still_exits_2() {
    assert_eq!(exit_code(&["./no-such-directory"]), Some(2));
}

#[test]
fn a_small_key_fails_a_build_that_fails_on_critical() {
    for (bits, expected) in [(1024, Some(1)), (2048, Some(0))] {
        let root = tempfile::tempdir().expect("temporary tree");
        let source = format!(
            "const crypto = require(\"crypto\");\ncrypto.generateKeyPairSync(\"rsa\", {{ modulusLength: {bits} }});\n"
        );
        std::fs::write(root.path().join("a.js"), source).expect("write source");
        let path = root.path().to_str().expect("UTF-8 path");
        assert_eq!(
            exit_code(&[path, "--fail-on", "critical"]),
            expected,
            "{bits}"
        );
    }
}
