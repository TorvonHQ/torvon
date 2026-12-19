//! Which progress an endpoint scan shows.

use torvon_scan::commands::progress_choice::{choose, Choice, Conditions};

const TERMINAL: Conditions = Conditions {
    terminal: true,
    ci: false,
    quiet: false,
    verbose: false,
};

#[test]
fn a_spinner_only_on_a_terminal_outside_ci_without_flags() {
    assert_eq!(choose(TERMINAL), Choice::Spinner);
    for (conditions, expected) in [
        (
            Conditions {
                terminal: false,
                ..TERMINAL
            },
            Choice::Silent,
        ),
        (
            Conditions {
                ci: true,
                ..TERMINAL
            },
            Choice::Silent,
        ),
        (
            Conditions {
                quiet: true,
                ..TERMINAL
            },
            Choice::Silent,
        ),
        (
            Conditions {
                verbose: true,
                ..TERMINAL
            },
            Choice::Lines,
        ),
        (
            Conditions {
                verbose: true,
                ci: true,
                ..TERMINAL
            },
            Choice::Lines,
        ),
        (
            Conditions {
                verbose: true,
                quiet: true,
                ..TERMINAL
            },
            Choice::Silent,
        ),
    ] {
        assert_eq!(choose(conditions), expected, "{conditions:?}");
    }
}
