//! `torvon validate`: exit codes and streams.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::path::PathBuf;
use torvon_command::torvon;

const FAKE_SECRET: &str = "FAKE-SECRET-DO-NOT-USE";

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/cbom")
        .join(name)
}

fn validate(arguments: &[&str]) -> Run {
    finish(torvon().arg("validate").args(arguments))
}

fn finish(command: &mut assert_cmd::Command) -> Run {
    let output = command.output().expect("run torvon");
    Run {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    }
}

fn path_arg(name: &str) -> String {
    fixture(name).to_string_lossy().into_owned()
}

#[test]
fn a_valid_document_prints_one_line_and_exits_0() {
    let run = validate(&[&path_arg("valid.json")]);
    assert_eq!(run.code, Some(0));
    assert_eq!(run.stdout, "valid: CycloneDX 1.6\n");
    assert!(run.stderr.is_empty());
}

#[test]
fn quiet_silences_the_success_line() {
    let run = validate(&["--quiet", &path_arg("valid.json")]);
    assert_eq!(run.code, Some(0));
    assert!(run.stdout.is_empty());
    assert!(run.stderr.is_empty());
}

#[test]
fn a_byte_order_mark_is_accepted() {
    let run = validate(&[&path_arg("bom.utf8bom.json")]);
    assert_eq!(run.code, Some(0));
}

#[test]
fn a_corrupted_document_exits_2_with_a_pointer_on_each_line() {
    let run = validate(&[&path_arg("bad-schema.json")]);
    assert_eq!(run.code, Some(2));
    assert!(run.stderr.is_empty(), "{}", run.stderr);
    assert!(!run.stdout.is_empty());
    for line in run.stdout.lines() {
        let (pointer, message) = line.split_once('\t').expect("pointer TAB message");
        assert!(pointer.starts_with('/') || pointer == "(root)", "{line}");
        assert!(!message.is_empty());
    }
    assert!(run.stdout.starts_with("/version\t"), "{}", run.stdout);
}

#[test]
fn another_spec_version_names_the_version_found() {
    let run = validate(&[&path_arg("spec-1-5.json")]);
    assert_eq!(run.code, Some(2));
    assert!(run.stdout.contains("/specVersion\t"));
    assert!(run.stdout.contains("1.5"));
}

#[test]
fn a_root_array_is_reported_at_the_root() {
    let run = validate(&[&path_arg("root-array.json")]);
    assert_eq!(run.code, Some(2));
    assert!(run.stdout.starts_with("(root)\t"), "{}", run.stdout);
}

#[test]
fn text_that_is_not_json_gives_one_error_line_on_stderr() {
    let path = path_arg("not-json.txt");
    let run = validate(&[&path]);
    assert_eq!(run.code, Some(2));
    assert!(run.stdout.is_empty());
    assert!(run
        .stderr
        .starts_with(&format!("error: {path}: not valid JSON at line ")));
    assert_eq!(run.stderr.lines().count(), 1);
}

#[test]
fn a_missing_file_and_a_directory_exit_2() {
    let missing = path_arg("missing.json");
    let run = validate(&[&missing]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stderr, format!("error: {missing}: not found\n"));
    let dir = fixture("").to_string_lossy().into_owned();
    let run = validate(&[&dir]);
    assert_eq!(run.code, Some(2));
    assert!(run.stderr.ends_with("is not a file\n"), "{}", run.stderr);
    assert!(run.stdout.is_empty());
}

#[test]
fn standard_input_gives_the_same_result_as_a_file() {
    let valid = std::fs::read(fixture("valid.json")).expect("read fixture");
    let run = finish(torvon().args(["validate", "-"]).write_stdin(valid));
    assert_eq!(run.code, Some(0));
    assert_eq!(run.stdout, "valid: CycloneDX 1.6\n");
    let broken = std::fs::read(fixture("not-json.txt")).expect("read fixture");
    let run = finish(torvon().args(["validate", "-"]).write_stdin(broken));
    assert_eq!(run.code, Some(2));
    assert!(
        run.stderr.starts_with("error: -: not valid JSON"),
        "{}",
        run.stderr
    );
}

#[test]
fn nothing_leaks_the_fake_secret() {
    let run = validate(&[&path_arg("secret-in-field.json")]);
    assert_eq!(run.code, Some(2));
    assert!(!run.stdout.contains(FAKE_SECRET));
    assert!(!run.stderr.contains(FAKE_SECRET));
}

#[test]
fn an_oversized_input_exits_2_with_the_limit() {
    let dir = std::env::temp_dir().join(format!("torvon-validate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create dir");
    let big = dir.join("big.json");
    std::fs::write(&big, vec![b' '; 32 * 1024 * 1024 + 1]).expect("write big file");
    let path = big.to_string_lossy().into_owned();
    let run = validate(&[&path]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stderr, format!("error: {path}: larger than 32 MiB\n"));
}

#[test]
fn the_input_file_is_not_modified_and_exit_1_never_happens() {
    for name in ["valid.json", "bad-schema.json", "not-json.txt"] {
        let path = fixture(name);
        let before = std::fs::read(&path).expect("read before");
        let run = validate(&[&path.to_string_lossy()]);
        assert_ne!(run.code, Some(1));
        assert_eq!(std::fs::read(&path).expect("read after"), before);
    }
}

#[test]
fn a_missing_argument_is_a_usage_error() {
    let run = finish(torvon().arg("validate"));
    assert_eq!(run.code, Some(2));
    assert!(run.stdout.is_empty());
}
