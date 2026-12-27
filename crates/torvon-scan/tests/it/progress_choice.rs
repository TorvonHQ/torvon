//! Which progress an endpoint scan shows.

use torvon_scan::commands::progress_choice::{choose, Choice, Conditions};

const TERMINAL: Conditions = Conditions {
    terminal: true,
    ci: false,
    quiet: false,
    verbose: false,
};

#[test]
fn the_spinner_and_the_lines_are_chosen_apart() {
    let spinner = |spinner, lines| Choice { spinner, lines };
    for (conditions, expected) in [
        (TERMINAL, spinner(true, false)),
        (
            Conditions {
                terminal: false,
                ..TERMINAL
            },
            spinner(false, false),
        ),
        (
            Conditions {
                ci: true,
                ..TERMINAL
            },
            spinner(false, false),
        ),
        (
            Conditions {
                quiet: true,
                ..TERMINAL
            },
            spinner(false, false),
        ),
        (
            Conditions {
                verbose: true,
                ..TERMINAL
            },
            spinner(true, true),
        ),
        (
            Conditions {
                verbose: true,
                ci: true,
                ..TERMINAL
            },
            spinner(false, true),
        ),
        (
            Conditions {
                verbose: true,
                quiet: true,
                ..TERMINAL
            },
            spinner(false, false),
        ),
    ] {
        assert_eq!(choose(conditions), expected, "{conditions:?}");
    }
}
