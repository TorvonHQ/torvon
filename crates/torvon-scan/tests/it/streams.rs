//! The stream rules: data on stdout, diagnostics on stderr,
//! no ANSI bytes unless a person reads a terminal, no noise on a closed pipe.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::process::{Command, Stdio};
use torvon_command::torvon;

const ESCAPE: u8 = 0x1b;

fn run(arguments: &[&str], no_color_variable: Option<&str>) -> (Vec<u8>, Vec<u8>) {
    let mut command = torvon();
    if let Some(value) = no_color_variable {
        command.env("NO_COLOR", value);
    }
    let output = command.args(arguments).output().expect("run torvon");
    (output.stdout, output.stderr)
}

#[test]
fn no_ansi_bytes_when_not_a_terminal() {
    for arguments in [vec!["--help"], vec!["scan", "repo", "."], vec!["scan"]] {
        let (stdout, stderr) = run(&arguments, None);
        assert!(!stdout.contains(&ESCAPE), "stdout of {arguments:?}");
        assert!(!stderr.contains(&ESCAPE), "stderr of {arguments:?}");
    }
}

#[test]
fn no_ansi_bytes_with_no_color_variable_or_flag() {
    for arguments in [vec!["--help"], vec!["scan", "repo", "."]] {
        let (stdout, stderr) = run(&arguments, Some("1"));
        assert!(!stdout.contains(&ESCAPE) && !stderr.contains(&ESCAPE));
        let mut with_flag = arguments.clone();
        with_flag.push("--no-color");
        let (stdout, stderr) = run(&with_flag, None);
        assert!(!stdout.contains(&ESCAPE) && !stderr.contains(&ESCAPE));
    }
}

#[test]
fn diagnostics_go_to_stderr_and_stdout_stays_empty() {
    let (stdout, stderr) = run(&["scan", "repo", ".", "--format", "cbom,html"], None);
    assert!(stdout.is_empty());
    assert!(!stderr.is_empty());
}

#[test]
fn every_error_line_starts_with_error_or_hint() {
    let (_, stderr) = run(&["scan", "repo", ".", "--format", "cbom,html"], None);
    let text = String::from_utf8(stderr).expect("stderr is UTF-8");
    for line in text.lines() {
        assert!(
            line.starts_with("error: ") || line.starts_with("hint: "),
            "unexpected line: {line}"
        );
    }
    assert!(!text.contains("stack backtrace"));
}

#[test]
fn quiet_never_hides_errors() {
    let (stdout, stderr) = run(&["scan", "repo", "./no-such-directory", "--quiet"], None);
    assert!(stdout.is_empty());
    let text = String::from_utf8(stderr).expect("stderr is UTF-8");
    assert!(text.contains("not found"), "{text}");
}

/// Starts the binary with stdout closed before it can write, as `| head` would.
/// Whether the write loses the race or not, there must be no panic text and no 101.
#[test]
fn closed_stdout_pipe_makes_no_noise() {
    for arguments in [["--help"], ["--version"]] {
        let program = assert_cmd::cargo::cargo_bin!("torvon");
        let mut child = Command::new(program)
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn torvon");
        drop(child.stdout.take());
        let output = child.wait_with_output().expect("wait for torvon");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!stderr.contains("panicked"), "{stderr}");
        assert!(!stderr.contains("internal error"), "{stderr}");
        assert_ne!(output.status.code(), Some(101));
    }
}
