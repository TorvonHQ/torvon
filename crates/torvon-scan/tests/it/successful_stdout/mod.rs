//! Standard output of a `torvon` run that must succeed.

use crate::torvon_command::torvon;

/// Runs `torvon` with `arguments`, asserts exit 0, and returns standard output as text.
pub fn stdout_of(arguments: &[&str]) -> String {
    let output = torvon().args(arguments).output().expect("run torvon");
    assert!(output.status.success(), "torvon {arguments:?} failed");
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}
