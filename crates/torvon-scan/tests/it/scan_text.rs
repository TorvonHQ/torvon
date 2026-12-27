//! The text report of `scan repo` through the command line. Its layout is checked by the golden
//! files of `torvon-report`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_support;
use crate::torvon_command;

use std::fs;

use report_support::{scan, scan_to_dir, text, tree, written};
use tempfile::TempDir;
use torvon_command::torvon;

#[test]
fn the_text_report_goes_to_stdout_and_stderr_stays_empty() {
    let path = tree("java-mixed");
    let output = scan(&[text(&path), "--format", "text"]);
    assert_eq!(output.status.code(), Some(0));
    let report = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(report.starts_with("Torvon Scan "), "{report}");
    assert!(report.contains("── Result ──"), "{report}");
    assert!(report.contains("exit 0 (--fail-on none)"), "{report}");
    assert!(!report.contains('\u{1b}'), "{report}");
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn the_report_states_the_exit_code_of_the_run() {
    let path = tree("java-mixed");
    let output = scan(&[text(&path), "--format", "text", "--fail-on", "low"]);
    assert_eq!(output.status.code(), Some(1));
    let report = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(report.contains("exit 1 (--fail-on low)"), "{report}");
}

#[test]
fn the_file_holds_what_stdout_would() {
    let path = tree("java-mixed");
    let shown = scan(&[text(&path), "--format", "text"]);
    let (out, output) = scan_to_dir(&path, "text", &[]);
    assert!(output.stdout.is_empty());
    assert_eq!(written(&out, "torvon-report.txt").as_bytes(), shown.stdout);
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("scanned "));
}

#[test]
fn without_a_terminal_the_default_is_still_the_cbom() {
    let path = tree("java-mixed");
    let output = scan(&[text(&path)]);
    let verdict = torvon_cbom::validate_cbom(&output.stdout);
    assert_eq!(verdict, torvon_cbom::Verdict::Valid);
}

#[test]
fn an_empty_tree_says_that_nothing_was_checked() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("notes.md"), "nothing\n").expect("write");
    let output = scan(&[text(dir.path()), "--format", "text"]);
    let report = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(
        report.contains("This is not a pass: nothing was checked."),
        "{report}"
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn several_formats_need_out_and_two_runs_are_the_same() {
    let path = tree("java-mixed");
    let refused = scan(&[text(&path), "--format", "text,json"]);
    assert_eq!(refused.status.code(), Some(2));
    let first = scan(&[text(&path), "--format", "text"]);
    let second = scan(&[text(&path), "--format", "text"]);
    assert_eq!(first.stdout, second.stdout);
}

/// The counts line of the text report against the summary of the `json` of the same run.
fn assert_counts_agree(name: &str) {
    let (out, output) = scan_to_dir(&tree(name), "json,text", &[]);
    assert_eq!(output.status.code(), Some(0), "{name}");
    let json: serde_json::Value =
        serde_json::from_str(&written(&out, "torvon.findings.json")).expect("JSON");
    let report = written(&out, "torvon-report.txt");
    // The counts of the JSON summary, libraries included.
    for severity in ["critical", "high", "medium", "low", "informational"] {
        let count = json["summary"]["by_severity"][severity]
            .as_u64()
            .expect("a count");
        let shown = format!("{count} {severity}");
        assert_eq!(
            report.contains(&shown),
            count > 0,
            "{name}: {shown}\n{report}"
        );
    }
}

#[test]
fn the_result_counts_are_those_of_the_json_for_every_corpus_tree() {
    let names: Vec<String> = fs::read_dir(tree(""))
        .expect("corpus")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    // A debug scan takes seconds, so the trees run side by side.
    std::thread::scope(|scope| {
        let runs: Vec<_> = names
            .iter()
            .map(|name| scope.spawn(|| assert_counts_agree(name)))
            .collect();
        for run in runs {
            run.join().expect("the counts agree for every tree");
        }
    });
}

#[test]
fn the_exit_code_is_that_of_the_cbom_run() {
    let path = tree("java-mixed");
    std::thread::scope(|scope| {
        for level in ["critical", "high", "medium", "low", "info", "none"] {
            let path = &path;
            scope.spawn(move || {
                for extra in [&["--fail-on", level][..], &["--fail-on", level, "--strict"]] {
                    let run = |format| {
                        let mut arguments = vec![text(path), "--format", format];
                        arguments.extend_from_slice(extra);
                        scan(&arguments).status.code()
                    };
                    assert_eq!(run("text"), run("cbom"), "{extra:?}");
                }
            });
        }
    });
}

#[test]
fn an_empty_format_variable_is_no_format() {
    let path = tree("java-mixed");
    let output = torvon()
        .env("TORVON_FORMAT", "")
        .args(["scan", "repo", text(&path)])
        .output()
        .expect("run torvon");
    let verdict = torvon_cbom::validate_cbom(&output.stdout);
    assert_eq!(verdict, torvon_cbom::Verdict::Valid);
}
