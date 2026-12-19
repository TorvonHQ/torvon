//! Builds the `torvon` command for black-box tests with a controlled environment.

use assert_cmd::Command;

/// Variables that change behavior and must not leak in from the developer's shell.
const CONTROLLED_VARIABLES: [&str; 8] = [
    "SOURCE_DATE_EPOCH",
    "NO_COLOR",
    "TORVON_FORMAT",
    "TORVON_OUT",
    "TORVON_FAIL_ON",
    "TORVON_LANG",
    "TORVON_VERBOSE",
    "TORVON_FAULT",
];

/// A `torvon` command with the controlled variables removed and a fixed terminal width.
pub fn torvon() -> Command {
    let mut command = assert_cmd::cargo::cargo_bin_cmd!("torvon");
    for name in CONTROLLED_VARIABLES {
        command.env_remove(name);
    }
    command.env("COLUMNS", "100");
    command
}
