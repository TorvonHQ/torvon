//! The scan target is checked before anything else.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use torvon_command::torvon;

fn run_scan(arguments: &[&str]) -> (Option<i32>, String, String) {
    let output = torvon()
        .args(["scan", "repo"])
        .args(arguments)
        .output()
        .expect("run torvon");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    )
}

fn path_text(path: &Path) -> String {
    path.to_str().expect("UTF-8 path").to_string()
}

#[test]
fn a_missing_path_exits_2_and_says_not_found() {
    let dir = TempDir::new().expect("temp dir");
    let missing = path_text(&dir.path().join("missing"));
    let (code, stdout, stderr) = run_scan(&[&missing]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty(), "stdout must stay empty");
    assert_eq!(stderr.trim_end(), format!("error: {missing}: not found"));
}

#[test]
fn a_file_path_exits_2_and_says_it_is_not_a_directory() {
    let dir = TempDir::new().expect("temp dir");
    let file = dir.path().join("a.txt");
    fs::write(&file, "x").expect("write file");
    let file = path_text(&file);
    let (code, stdout, stderr) = run_scan(&[&file]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    assert_eq!(
        stderr.trim_end(),
        format!("error: {file}: is not a directory")
    );
}

#[cfg(unix)]
#[test]
fn an_unreadable_path_exits_2_and_says_it_cannot_be_read() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().expect("temp dir");
    let locked = dir.path().join("locked");
    fs::create_dir(&locked).expect("make dir");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("lock");
    let readable_anyway = fs::read_dir(&locked).is_ok(); // running as root
    let text = path_text(&locked);
    let (code, _, stderr) = run_scan(&[&text]);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).expect("unlock");
    if !readable_anyway {
        assert_eq!(code, Some(2));
        assert_eq!(stderr.trim_end(), format!("error: {text}: cannot be read"));
    }
}

#[test]
fn a_malformed_exclude_glob_exits_2_and_names_the_glob() {
    let dir = TempDir::new().expect("temp dir");
    let root = path_text(dir.path());
    let (code, stdout, stderr) = run_scan(&[&root, "--exclude", "[unclosed"]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    assert!(
        stderr.starts_with("error: --exclude <GLOB>: not a valid glob"),
        "{stderr}"
    );
    assert!(
        stderr.contains("hint:") && stderr.contains("[unclosed"),
        "{stderr}"
    );
}

#[test]
fn a_valid_empty_directory_scans_clean_with_a_warning() {
    let dir = TempDir::new().expect("temp dir");
    let root = path_text(dir.path());
    let (code, stdout, stderr) = run_scan(&[&root]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("\"bomFormat\":\"CycloneDX\""), "{stdout}");
    assert!(stderr.starts_with("warning: 0 files analyzed"), "{stderr}");
}

#[test]
fn a_file_over_max_file_size_is_skipped_and_the_run_reaches_the_scan() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("big.txt"), [b'a'; 100]).expect("write file");
    let root = path_text(dir.path());
    let (code, _, stderr) = run_scan(&[&root, "--max-file-size", "10B"]);
    assert_eq!(code, Some(0));
    assert!(stderr.contains("skipped 1 (too-large 1)"), "{stderr}");
}

#[test]
fn a_bad_max_file_size_exits_2_with_a_hint() {
    let dir = TempDir::new().expect("temp dir");
    let root = path_text(dir.path());
    let (code, stdout, stderr) = run_scan(&[&root, "--max-file-size", "2GB"]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    assert!(
        stderr.starts_with("error: --max-file-size: not a size"),
        "{stderr}"
    );
    assert!(
        stderr.contains("hint:") && stderr.contains("MiB"),
        "{stderr}"
    );
}
