//! Decides whether output may use ANSI color.

use std::ffi::OsString;

/// Facts the color decision depends on.
#[derive(Debug, Clone, Copy)]
pub struct ColorInputs {
    /// Standard output is a terminal.
    pub stdout_is_terminal: bool,
    /// Standard error is a terminal.
    pub stderr_is_terminal: bool,
    /// Color was turned off by `--no-color` or a non-empty `NO_COLOR`.
    pub no_color_requested: bool,
}

/// Color is allowed only when both streams are terminals and nobody opted out.
pub const fn color_enabled(inputs: ColorInputs) -> bool {
    inputs.stdout_is_terminal && inputs.stderr_is_terminal && !inputs.no_color_requested
}

/// True when `--no-color` is among the raw arguments (before any `--`) or `NO_COLOR` is non-empty.
pub fn no_color_requested(args: &[OsString], no_color_variable: Option<&str>) -> bool {
    let flag_given = args
        .iter()
        .take_while(|arg| *arg != "--")
        .any(|arg| arg == "--no-color");
    let variable_set = no_color_variable.is_some_and(|value| !value.is_empty());
    flag_given || variable_set
}

#[cfg(test)]
mod tests {
    use super::{color_enabled, no_color_requested, ColorInputs};
    use std::ffi::OsString;

    fn inputs(stdout: bool, stderr: bool, no_color: bool) -> ColorInputs {
        ColorInputs {
            stdout_is_terminal: stdout,
            stderr_is_terminal: stderr,
            no_color_requested: no_color,
        }
    }

    #[test]
    fn color_needs_two_terminals_and_no_opt_out() {
        assert!(color_enabled(inputs(true, true, false)));
        assert!(!color_enabled(inputs(false, true, false)));
        assert!(!color_enabled(inputs(true, false, false)));
        assert!(!color_enabled(inputs(true, true, true)));
    }

    #[test]
    fn flag_or_non_empty_variable_turns_color_off() {
        let with_flag = [OsString::from("torvon"), OsString::from("--no-color")];
        let without_flag = [OsString::from("torvon")];
        assert!(no_color_requested(&with_flag, None));
        assert!(no_color_requested(&without_flag, Some("1")));
        assert!(!no_color_requested(&without_flag, Some("")));
        assert!(!no_color_requested(&without_flag, None));
    }

    #[test]
    fn flag_after_the_double_dash_is_not_an_option() {
        let after_separator = [
            OsString::from("torvon"),
            OsString::from("--"),
            OsString::from("--no-color"),
        ];
        assert!(!no_color_requested(&after_separator, None));
    }
}
