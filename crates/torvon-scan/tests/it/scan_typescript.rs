//! Scanning TypeScript trees from the command line: exit codes, the stderr line and `--lang`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::path::{Path, PathBuf};

use torvon_command::torvon;

fn tree(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/trees")
        .join(name)
}

fn run(name: &str, extra: &[&str]) -> (Option<i32>, String, String) {
    let path = tree(name);
    let output = torvon()
        .args(["scan", "repo", path.to_str().expect("UTF-8 path")])
        .args(extra)
        .output()
        .expect("run torvon");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("UTF-8"),
        String::from_utf8(output.stderr).expect("UTF-8"),
    )
}

#[test]
fn a_clean_typescript_tree_exits_0_at_every_level() {
    for level in ["critical", "high", "medium", "low", "info", "none"] {
        assert_eq!(run("ts-clean", &["--fail-on", level]).0, Some(0), "{level}");
    }
}

#[test]
fn one_high_typescript_finding_exits_1_at_high_and_0_at_critical() {
    assert_eq!(run("ts-one-high", &["--fail-on", "high"]).0, Some(1));
    assert_eq!(run("ts-one-high", &["--fail-on", "info"]).0, Some(1));
    assert_eq!(run("ts-one-high", &["--fail-on", "critical"]).0, Some(0));
    assert_eq!(run("ts-one-high", &[]).0, Some(0));
}

#[test]
fn the_summary_counts_tsx_files_and_names_the_declaration_file() {
    let (code, stdout, stderr) = run("ts-mixed", &[]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("\"torvon:finding:0:language\""), "{stdout}");
    assert!(stdout.contains("\"value\":\"ts\""));
    assert!(
        stderr.contains("scanned 6 files, skipped 2 (not-source 1, declaration-file 1)"),
        "{stderr}"
    );
    assert!(
        stderr.contains("12 findings: 2 critical, 6 high, 2 medium"),
        "{stderr}"
    );
}

#[test]
fn the_language_filter_selects_typescript_and_excludes_the_rest() {
    let (_, _, ts) = run("ts-mixed", &["--lang", "ts"]);
    assert!(ts.contains("scanned 6 files"), "{ts}");
    for other in ["java", "js"] {
        let (code, _, stderr) = run("ts-mixed", &["--lang", other]);
        assert_eq!(code, Some(0));
        assert!(stderr.contains("0 files analyzed"), "{other}: {stderr}");
        assert!(!stderr.contains("declaration-file"), "{other}: {stderr}");
    }
}
