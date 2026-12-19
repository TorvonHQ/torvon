//! An internal fault exits 2 and never leaks content.
#![cfg(feature = "fault-injection")]
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use torvon_command::torvon;

#[test]
fn forced_panic_exits_2_with_a_safe_message() {
    let output = torvon()
        .env("TORVON_FAULT", "panic")
        .args(["scan", "repo", "."])
        .output()
        .expect("run torvon");
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(output.stdout.is_empty());
    assert!(stderr.starts_with("internal error: "), "{stderr}");
    assert!(stderr.contains("report"), "asks for a report: {stderr}");
    assert!(
        !stderr.contains("forced fault"),
        "payload must not be printed"
    );
    assert!(!stderr.contains("panicked at"), "no default panic text");
}
