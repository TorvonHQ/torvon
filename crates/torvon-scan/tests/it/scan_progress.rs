//! `--verbose` prints the stages of a scan on standard error, and nothing else changes.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;
use torvon_command::torvon;
use torvon_detect::MAX_COUNT_LINES;

/// The most stderr lines a `--verbose` run may print.
const LINE_CAP: usize = 50;
/// Lines outside the count lines: rules, found, up to four output files, up to three summary.
const FIXED_LINES: usize = 1 + 1 + 1 + 4 + 3;

fn tree(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/trees")
        .join(name)
}

fn scan(path: &Path, extra: &[&str], variables: &[(&str, &str)]) -> Output {
    let mut command = torvon();
    command.env("SOURCE_DATE_EPOCH", "1700000000");
    for (name, value) in variables {
        command.env(name, value);
    }
    command
        .args(["scan", "repo"])
        .arg(path)
        .args(extra)
        .output()
        .expect("run torvon")
}

fn lines_of(bytes: &[u8]) -> Vec<String> {
    String::from_utf8(bytes.to_vec())
        .expect("UTF-8")
        .lines()
        .map(str::to_string)
        .collect()
}

fn is_stage_line(line: &str) -> bool {
    ["loaded ", "walking ", "found ", "analyzed ", "wrote "]
        .iter()
        .any(|prefix| line.starts_with(prefix))
}

fn stage_lines(output: &Output) -> Vec<String> {
    lines_of(&output.stderr)
        .into_iter()
        .filter(|line| is_stage_line(line))
        .collect()
}

/// The summary line without its elapsed time.
fn summary_without_time(output: &Output) -> String {
    let lines = lines_of(&output.stderr);
    let line = lines
        .iter()
        .find(|line| line.starts_with("scanned "))
        .expect("a summary line");
    line.rsplit_once("; ").expect("elapsed part").0.to_string()
}

fn files_in(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            let entry = entry.expect("entry");
            (
                entry.file_name().to_string_lossy().into_owned(),
                fs::read(entry.path()).expect("read"),
            )
        })
        .collect();
    files.sort();
    files
}

#[test]
fn the_stages_come_in_order_and_the_summary_is_unchanged() {
    let out = TempDir::new().expect("temp dir");
    let out_arg = out.path().join("report");
    let out_arg = out_arg.to_str().expect("path");
    let plain = scan(&tree("java-mixed"), &["--out", out_arg], &[]);
    let verbose = scan(&tree("java-mixed"), &["--verbose", "--out", out_arg], &[]);
    let stages = stage_lines(&verbose);
    assert!(stages[0].starts_with("loaded ") && stages[0].ends_with(" rules"));
    assert_eq!(stages[1], "walking the tree");
    assert!(stages[2].starts_with("found ") && stages[2].ends_with(" files"));
    let last = stages.last().expect("stage lines");
    assert_eq!(last, "wrote torvon.cbom.json");
    assert!(stages[3..stages.len() - 1]
        .iter()
        .all(|line| line.starts_with("analyzed ") && line.contains(" of ")));
    let all = lines_of(&verbose.stderr);
    assert!(all.last().expect("lines").starts_with("scanned "));
    assert_eq!(summary_without_time(&plain), summary_without_time(&verbose));
}

#[test]
fn a_large_tree_stays_within_the_line_cap() {
    const { assert!(FIXED_LINES + MAX_COUNT_LINES <= LINE_CAP) };
    let dir = TempDir::new().expect("temp dir");
    for number in 0..10_000 {
        let folder = dir.path().join(format!("d{}", number % 100));
        fs::create_dir_all(&folder).expect("make dir");
        fs::write(folder.join(format!("C{number}.java")), "class C {}\n").expect("write");
    }
    let verbose = scan(dir.path(), &["--verbose"], &[]);
    let lines = lines_of(&verbose.stderr);
    assert!(lines.len() <= LINE_CAP, "{} lines", lines.len());
    assert!(lines
        .iter()
        .any(|line| line == "analyzed 10000 of 10000 files"));
}

#[test]
fn without_the_flag_stderr_holds_no_stage_line() {
    let plain = scan(&tree("java-mixed"), &[], &[]);
    assert!(stage_lines(&plain).is_empty());
}

/// One corpus tree, with and without `-v`: the same stdout, exit code and output files.
fn assert_unchanged_by_verbose(name: &str) {
    let base = TempDir::new().expect("temp dir");
    let (one, two) = (base.path().join("a"), base.path().join("b"));
    let high = ["--fail-on", "high"];
    let plain = scan(&tree(name), &high, &[]);
    let verbose = scan(&tree(name), &["-v", "--fail-on", "high"], &[]);
    assert_eq!(plain.status.code(), verbose.status.code(), "{name}");
    assert_eq!(plain.stdout, verbose.stdout, "{name}");
    scan(&tree(name), &["--out", one.to_str().expect("path")], &[]);
    scan(
        &tree(name),
        &["-v", "--out", two.to_str().expect("path")],
        &[],
    );
    assert_eq!(files_in(&one), files_in(&two), "{name}");
}

#[test]
fn stdout_files_and_exit_code_do_not_change_for_any_corpus_tree() {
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
            .map(|name| scope.spawn(|| assert_unchanged_by_verbose(name)))
            .collect();
        for run in runs {
            run.join().expect("the comparison held for every tree");
        }
    });
}

#[test]
fn verbose_with_quiet_is_a_usage_error_before_any_work() {
    for flags in [["-v", "-q"], ["--verbose", "--quiet"]] {
        let output = scan(Path::new("./no-such-directory"), &flags, &[]);
        assert_eq!(output.status.code(), Some(2), "{flags:?}");
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).expect("UTF-8");
        assert!(
            stderr.contains("--verbose") && stderr.contains("--quiet"),
            "{stderr}"
        );
        assert!(!stderr.contains("not found"), "{stderr}");
    }
}

#[test]
fn no_marker_from_the_tree_or_the_output_path_reaches_stderr() {
    let dir = TempDir::new().expect("temp dir");
    let folder = dir.path().join("MARKERDIR8f3a");
    fs::create_dir_all(&folder).expect("make dir");
    let source = "class K {\n  String k = \"-----BEGIN PRIVATE KEY-----MARKERBODY8f3a\";\n  int h = 0x4d41524b45524845;\n  String password = \"MARKERSECRET8f3a\";\n}\n";
    fs::write(folder.join("MARKERFILE8f3a.java"), source).expect("write");
    let out = TempDir::new().expect("temp dir");
    let out_path = out.path().join("OUTMARKER8f3a");
    let verbose = scan(
        dir.path(),
        &["--verbose", "--out", out_path.to_str().expect("path")],
        &[],
    );
    let stderr = String::from_utf8(verbose.stderr).expect("UTF-8");
    for marker in ["8f3a", "MARKER", "4d41524b", "PRIVATE KEY"] {
        assert!(!stderr.contains(marker), "{marker} in {stderr}");
    }
    assert!(stderr.contains("wrote torvon.cbom.json"));
}

#[test]
fn stderr_holds_only_printable_ascii_and_newlines_with_or_without_no_color() {
    for variables in [vec![], vec![("NO_COLOR", "1")]] {
        let verbose = scan(&tree("java-mixed"), &["--verbose"], &variables);
        assert!(!verbose.stderr.is_empty());
        assert!(
            verbose
                .stderr
                .iter()
                .all(|byte| *byte == b'\n' || (0x20..=0x7e).contains(byte)),
            "{:?}",
            String::from_utf8_lossy(&verbose.stderr)
        );
    }
}

#[test]
fn the_environment_variable_turns_the_stages_on_and_off() {
    let tree = tree("java-mixed");
    assert!(!stage_lines(&scan(&tree, &[], &[("TORVON_VERBOSE", "1")])).is_empty());
    assert!(!stage_lines(&scan(&tree, &[], &[("TORVON_VERBOSE", "on")])).is_empty());
    assert!(stage_lines(&scan(&tree, &["-v"], &[("TORVON_VERBOSE", "0")])).is_empty());
    assert!(stage_lines(&scan(&tree, &[], &[("TORVON_VERBOSE", "")])).is_empty());
    let quiet = scan(&tree, &["-q"], &[("TORVON_VERBOSE", "1")]);
    assert!(quiet.stderr.is_empty(), "{:?}", lines_of(&quiet.stderr));
    let bad = scan(&tree, &[], &[("TORVON_VERBOSE", "maybe")]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("TORVON_VERBOSE"));
}

#[test]
fn an_empty_tree_says_zero_files_and_prints_no_count() {
    let dir = TempDir::new().expect("temp dir");
    let verbose = scan(dir.path(), &["--verbose"], &[]);
    let stages = stage_lines(&verbose);
    assert!(stages.contains(&"found 0 files".to_string()), "{stages:?}");
    assert!(stages.iter().all(|line| !line.starts_with("analyzed ")));
}

#[test]
fn a_closed_stderr_does_not_change_the_exit_code() {
    let program = assert_cmd::cargo::cargo_bin!("torvon");
    let run = |extra: &[&str]| {
        let mut child = Command::new(program)
            .args(["scan", "repo"])
            .arg(tree("java-mixed"))
            .args(extra)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn");
        drop(child.stderr.take());
        child.wait_with_output().expect("wait").status.code()
    };
    assert_eq!(run(&["--verbose"]), run(&[]));
}

#[test]
fn a_refused_format_prints_no_stage_line_and_a_limited_file_only_the_summary() {
    let refused = scan(&tree("java-mixed"), &["-v", "--format", "text"], &[]);
    assert_eq!(refused.status.code(), Some(2));
    assert!(stage_lines(&refused).is_empty());
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("Big.java"),
        "class Big { int a; }\n".repeat(20),
    )
    .expect("write");
    let limited = scan(dir.path(), &["-v", "--max-file-size", "100B"], &[]);
    assert!(stage_lines(&limited)
        .iter()
        .all(|line| !line.contains("Big.java")));
    assert!(String::from_utf8_lossy(&limited.stderr).contains("Big.java"));
}

#[test]
fn the_help_lists_the_flag_and_the_variable() {
    let help = torvon()
        .args(["scan", "repo", "--help"])
        .output()
        .expect("run torvon");
    let text = String::from_utf8(help.stdout).expect("UTF-8");
    assert!(text.contains("-v, --verbose"), "{text}");
    assert!(text.contains("TORVON_VERBOSE"), "{text}");
}
