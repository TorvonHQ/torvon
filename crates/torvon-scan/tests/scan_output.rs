//! Where the CBOM goes, and that it is stable.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod report_support;
mod torvon_command;

use std::fs;

use report_support::{listing, scan, tree};
use tempfile::TempDir;
use torvon_cbom::{validate_cbom, Verdict};

#[test]
fn the_default_format_is_a_cbom_on_stdout_that_validates() {
    let path = tree("java-mixed");
    let output = scan(&[path.to_str().expect("UTF-8 path")]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(validate_cbom(&output.stdout), Verdict::Valid);
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.starts_with("scanned 4 files"), "{stderr}");
    assert!(
        stderr.contains("6 findings: 2 critical, 3 high, 0 medium, 0 low, 1 info"),
        "{stderr}"
    );
}

#[test]
fn out_writes_exactly_one_file_and_stdout_stays_empty() {
    let path = tree("java-mixed");
    let out = TempDir::new().expect("temp dir");
    let target = out.path().join("report");
    let output = scan(&[
        path.to_str().expect("UTF-8 path"),
        "--out",
        target.to_str().expect("UTF-8 path"),
    ]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert_eq!(listing(&target), ["torvon.cbom.json"]);
    let written = fs::read(target.join("torvon.cbom.json")).expect("read");
    assert_eq!(validate_cbom(&written), Verdict::Valid);
}

#[test]
fn the_output_directory_inside_the_tree_is_not_scanned_on_the_second_run() {
    let work = TempDir::new().expect("temp dir");
    fs::create_dir_all(work.path().join("src")).expect("make dir");
    fs::write(
        work.path().join("src/Keys.java"),
        "import java.security.KeyPairGenerator;\nclass K { void f(KeyPairGenerator g) { g.initialize(1024); } }\n",
    )
    .expect("write");
    let root = work.path().to_str().expect("UTF-8 path");
    let out = work.path().join("report");
    let out_text = out.to_str().expect("UTF-8 path");
    let first = scan(&[root, "--out", out_text]);
    let written_first = fs::read(out.join("torvon.cbom.json")).expect("read");
    let second = scan(&[root, "--out", out_text]);
    let written_second = fs::read(out.join("torvon.cbom.json")).expect("read");
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(second.status.code(), Some(0));
    // The second run does not see the first run's output: same findings, same bytes.
    assert_eq!(written_first, written_second);
    assert_eq!(listing(&out), ["torvon.cbom.json"]);
}

#[test]
fn the_same_tree_gives_the_same_bytes_when_the_epoch_is_set() {
    let path = tree("java-mixed");
    let root = path.to_str().expect("UTF-8 path");
    assert_eq!(scan(&[root]).stdout, scan(&[root]).stdout);
}

#[test]
fn scanning_does_not_touch_the_tree_it_reads() {
    let work = TempDir::new().expect("temp dir");
    fs::write(work.path().join("A.java"), "class A {}\n").expect("write");
    let before = listing(work.path());
    let out = TempDir::new().expect("temp dir");
    let _ = scan(&[
        work.path().to_str().expect("UTF-8 path"),
        "--out",
        out.path().to_str().expect("UTF-8 path"),
    ]);
    assert_eq!(listing(work.path()), before);
}

#[test]
fn an_empty_directory_exits_0_and_warns() {
    let work = TempDir::new().expect("temp dir");
    let output = scan(&[work.path().to_str().expect("UTF-8 path")]);
    assert_eq!(output.status.code(), Some(0));
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(
        stderr.starts_with("warning: 0 files analyzed\n"),
        "{stderr}"
    );
}

#[test]
fn quiet_drops_the_warning_and_the_summary_but_not_the_cbom() {
    let work = TempDir::new().expect("temp dir");
    let output = scan(&[work.path().to_str().expect("UTF-8 path"), "--quiet"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(validate_cbom(&output.stdout), Verdict::Valid);
}

#[test]
fn the_text_format_is_not_delivered_yet_and_exits_2_with_no_output() {
    let work = TempDir::new().expect("temp dir");
    let output = scan(&[
        work.path().to_str().expect("UTF-8 path"),
        "--format",
        "text",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("arrives in a later release"), "{stderr}");
}
