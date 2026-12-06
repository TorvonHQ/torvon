//! What `torvon validate` prints on standard output.
//!
//! Formatting only: which verdict maps to which exit status is decided by the command.
//! Lines are never colored and never repeat a value from the document.

use crate::cli_error::CliError;
use crate::stream_writer::write_line;
use std::io::Write;
use torvon_cbom::{Violation, CYCLONEDX_SPEC_VERSION};

/// Pointer shown for a violation of the whole document.
const ROOT_POINTER: &str = "(root)";

/// Prints the success line, unless `quiet`.
pub fn print_valid(quiet: bool, out: &mut impl Write) -> Result<(), CliError> {
    if quiet {
        return Ok(());
    }
    write_line(out, &format!("valid: CycloneDX {CYCLONEDX_SPEC_VERSION}"))
}

/// Prints one line per violation, then how many more were left out.
pub fn print_violations(
    violations: &[Violation],
    omitted: usize,
    out: &mut impl Write,
) -> Result<(), CliError> {
    for violation in violations {
        write_line(out, &violation_line(violation))?;
    }
    if omitted > 0 {
        write_line(out, &format!("... and {omitted} more"))?;
    }
    Ok(())
}

fn violation_line(violation: &Violation) -> String {
    let pointer = if violation.pointer.is_empty() {
        ROOT_POINTER
    } else {
        &violation.pointer
    };
    format!("{pointer}\t{}", violation.message)
}

#[cfg(test)]
mod tests {
    use super::{print_valid, print_violations};
    use torvon_cbom::Violation;

    fn text(buffer: Vec<u8>) -> String {
        String::from_utf8(buffer).expect("UTF-8")
    }

    #[test]
    fn valid_prints_one_line() {
        let mut buffer = Vec::new();
        print_valid(false, &mut buffer).expect("write to a vector");
        assert_eq!(text(buffer), "valid: CycloneDX 1.6\n");
    }

    #[test]
    fn quiet_prints_nothing_for_valid() {
        let mut buffer = Vec::new();
        print_valid(true, &mut buffer).expect("write to a vector");
        assert!(buffer.is_empty());
    }

    #[test]
    fn violations_print_pointer_tab_message_and_the_root_form() {
        let violations = [
            Violation::new("/version", "bad"),
            Violation::new("", "root"),
        ];
        let mut buffer = Vec::new();
        print_violations(&violations, 3, &mut buffer).expect("write to a vector");
        assert_eq!(
            text(buffer),
            "/version\tbad\n(root)\troot\n... and 3 more\n"
        );
    }
}
