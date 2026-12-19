//! Scanning C# trees from the command line: exit codes, the stderr line and `--lang`.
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
fn a_clean_csharp_tree_exits_0_at_every_level() {
    for level in ["critical", "high", "medium", "low", "info", "none"] {
        assert_eq!(
            run("dotnet-clean", &["--fail-on", level]).0,
            Some(0),
            "{level}"
        );
    }
}

#[test]
fn one_high_csharp_finding_exits_1_at_high_and_0_at_critical() {
    assert_eq!(run("dotnet-one-high", &["--fail-on", "high"]).0, Some(1));
    assert_eq!(run("dotnet-one-high", &["--fail-on", "info"]).0, Some(1));
    assert_eq!(
        run("dotnet-one-high", &["--fail-on", "critical"]).0,
        Some(0)
    );
    assert_eq!(run("dotnet-one-high", &[]).0, Some(0));
}

#[test]
fn the_summary_counts_cs_files_and_names_the_razor_view_as_not_source() {
    let (code, stdout, stderr) = run("dotnet-mixed", &[]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("\"value\":\"csharp\""), "{stdout}");
    assert!(
        stderr.contains("scanned 6 files, skipped 2 (not-source 2)"),
        "{stderr}"
    );
    assert!(
        stderr.contains("15 findings: 1 critical, 10 high, 3 medium"),
        "{stderr}"
    );
}

#[test]
fn the_language_filter_selects_csharp_and_excludes_the_rest() {
    let (_, _, cs) = run("dotnet-mixed", &["--lang", "csharp"]);
    assert!(cs.contains("scanned 6 files"), "{cs}");
    for other in ["java", "ts", "js"] {
        let (code, _, stderr) = run("dotnet-mixed", &["--lang", other]);
        assert_eq!(code, Some(0));
        assert!(stderr.contains("0 files analyzed"), "{other}: {stderr}");
    }
}
