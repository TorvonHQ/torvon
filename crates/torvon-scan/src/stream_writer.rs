//! Writes a line to a stream and treats a closed pipe as a quiet end of output.

use crate::cli_error::CliError;
use std::io::{ErrorKind, Write};

/// Writes `line` followed by a newline.
///
/// A reader that closed the pipe early (for example `| head`) is not an error:
/// the output simply stops, with no message.
pub fn write_line(stream: &mut impl Write, line: &str) -> Result<(), CliError> {
    match writeln!(stream, "{line}") {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(CliError::Output {
            reason: error.kind().to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::write_line;
    use crate::cli_error::CliError;
    use std::io::{self, ErrorKind, Write};

    struct FailingStream(ErrorKind);

    impl Write for FailingStream {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(self.0))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn writes_the_line_and_a_newline() {
        let mut buffer = Vec::new();
        write_line(&mut buffer, "hello").expect("write to a vector");
        assert_eq!(buffer, b"hello\n");
    }

    #[test]
    fn closed_pipe_is_a_quiet_end() {
        let mut stream = FailingStream(ErrorKind::BrokenPipe);
        assert_eq!(write_line(&mut stream, "hello"), Ok(()));
    }

    #[test]
    fn other_failures_become_output_errors() {
        let mut stream = FailingStream(ErrorKind::PermissionDenied);
        assert!(matches!(
            write_line(&mut stream, "hello"),
            Err(CliError::Output { .. })
        ));
    }
}
