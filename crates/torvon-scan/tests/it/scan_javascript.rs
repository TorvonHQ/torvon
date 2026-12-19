//! Scanning JavaScript trees from the command line: the stderr line and `--lang js`.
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
fn the_summary_counts_js_mjs_cjs_and_jsx_files_and_names_the_language() {
    let (code, stdout, stderr) = run("js-mixed", &[]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("\"value\":\"js\""), "{stdout}");
    assert!(
        stderr.contains("scanned 6 files, skipped 1 (not-source 1)"),
        "{stderr}"
    );
    assert!(
        stderr.contains("12 findings: 2 critical, 6 high, 2 medium"),
        "{stderr}"
    );
}

#[test]
fn the_same_calls_in_javascript_and_typescript_give_the_same_totals() {
    let totals = |name: &str| {
        let (_, _, stderr) = run(name, &[]);
        let line = stderr
            .lines()
            .find(|line| line.contains(" findings: "))
            .expect("a findings line")
            .to_string();
        line.split("findings: ")
            .nth(1)
            .and_then(|rest| rest.split(';').next())
            .map(str::to_string)
            .expect("the counts")
    };
    assert_eq!(totals("js-mixed"), totals("ts-mixed"));
}

#[test]
fn the_language_filter_selects_javascript_and_excludes_the_rest() {
    let (_, _, js) = run("js-mixed", &["--lang", "js"]);
    assert!(js.contains("scanned 6 files"), "{js}");
    for other in ["java", "ts"] {
        let (code, _, stderr) = run("js-mixed", &["--lang", other]);
        assert_eq!(code, Some(0));
        assert!(stderr.contains("0 files analyzed"), "{other}: {stderr}");
    }
}

#[test]
fn a_mixed_tree_is_scanned_in_one_run_and_split_by_the_language_filter() {
    let (_, _, all) = run("mixed-java-ts-js", &[]);
    assert!(all.contains("scanned 3 files"), "{all}");
    for language in ["java", "ts", "js"] {
        let (_, _, only) = run("mixed-java-ts-js", &["--lang", language]);
        assert!(only.contains("scanned 1 files"), "{language}: {only}");
    }
}
