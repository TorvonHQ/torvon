//! How `rules list` shows its rules, decided once per run from the terminal facts.

use crate::color::{color_enabled, ColorInputs};

/// The form of the `rules list` output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presentation {
    /// One TAB-separated line per rule: the machine contract.
    Plain,
    /// Header, aligned rows and a count, for a person at a terminal.
    Table {
        /// Severity cells carry ANSI styling.
        color: bool,
    },
}

impl Presentation {
    /// The table only when standard output is a terminal; color under the CLI's color rule.
    pub const fn choose(inputs: ColorInputs) -> Self {
        if inputs.stdout_is_terminal {
            Self::Table {
                color: color_enabled(inputs),
            }
        } else {
            Self::Plain
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Presentation;
    use crate::color::ColorInputs;

    fn choose(stdout: bool, stderr: bool, no_color: bool) -> Presentation {
        Presentation::choose(ColorInputs {
            stdout_is_terminal: stdout,
            stderr_is_terminal: stderr,
            no_color_requested: no_color,
        })
    }

    #[test]
    fn stdout_not_a_terminal_is_plain_whatever_the_color_facts() {
        assert_eq!(choose(false, true, false), Presentation::Plain);
        assert_eq!(choose(false, false, true), Presentation::Plain);
    }

    #[test]
    fn a_terminal_gets_the_table_with_color_when_allowed() {
        assert_eq!(
            choose(true, true, false),
            Presentation::Table { color: true }
        );
    }

    #[test]
    fn a_terminal_without_color_permission_gets_an_uncolored_table() {
        assert_eq!(
            choose(true, true, true),
            Presentation::Table { color: false }
        );
        assert_eq!(
            choose(true, false, false),
            Presentation::Table { color: false }
        );
    }
}
