//! Prints the stages of a scan as plain lines. A failure to print is ignored: a closed stream
//! ends the output quietly and the scan goes on.

use std::io::Write;
use std::sync::Mutex;

use crate::stage_line;
use crate::stream_writer::write_line;
use torvon_detect::ScanProgress;

/// A progress sink that writes stage lines to a stream.
#[derive(Debug)]
pub struct StderrProgress<W: Write + Send> {
    state: Mutex<State<W>>,
}

#[derive(Debug)]
struct State<W> {
    stream: W,
    last_count: usize,
}

impl<W: Write + Send> StderrProgress<W> {
    /// A sink that writes to `stream`.
    #[must_use]
    pub fn new(stream: W) -> Self {
        Self {
            state: Mutex::new(State {
                stream,
                last_count: 0,
            }),
        }
    }

    fn print(&self, line: &str) {
        if let Ok(mut state) = self.state.lock() {
            let _ = write_line(&mut state.stream, line);
        }
    }
}

impl<W: Write + Send> ScanProgress for StderrProgress<W> {
    fn rules_loaded(&self, count: usize) {
        self.print(&stage_line::rules_loaded(count));
    }

    fn walk_started(&self) {
        self.print(&stage_line::walk_started());
    }

    fn files_found(&self, count: usize) {
        self.print(&stage_line::files_found(count));
    }

    /// Workers race, so a smaller count can arrive after a larger one: it is dropped, and the
    /// lines printed only go forward.
    fn files_analyzed(&self, done: usize, total: usize) {
        if let Ok(mut state) = self.state.lock() {
            if done <= state.last_count {
                return;
            }
            state.last_count = done;
            let _ = write_line(&mut state.stream, &stage_line::files_analyzed(done, total));
        }
    }

    fn output_written(&self, name: &'static str) {
        self.print(&stage_line::output_written(name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{self, ErrorKind};

    fn text_of(progress: StderrProgress<Vec<u8>>) -> String {
        let state = progress.state.into_inner().expect("not poisoned");
        String::from_utf8(state.stream).expect("UTF-8")
    }

    #[test]
    fn stages_are_printed_one_per_line() {
        let progress = StderrProgress::new(Vec::new());
        progress.rules_loaded(3);
        progress.walk_started();
        progress.files_found(10);
        progress.files_analyzed(10, 10);
        progress.output_written("torvon.cbom.json");
        assert_eq!(
            text_of(progress),
            "loaded 3 rules\nwalking the tree\nfound 10 files\nanalyzed 10 of 10 files\nwrote torvon.cbom.json\n"
        );
    }

    #[test]
    fn a_count_that_goes_back_or_repeats_is_dropped() {
        let progress = StderrProgress::new(Vec::new());
        progress.files_analyzed(2000, 3000);
        progress.files_analyzed(1000, 3000);
        progress.files_analyzed(2000, 3000);
        progress.files_analyzed(3000, 3000);
        assert_eq!(
            text_of(progress),
            "analyzed 2000 of 3000 files\nanalyzed 3000 of 3000 files\n"
        );
    }

    struct Closed;

    impl Write for Closed {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_closed_stream_is_a_quiet_end() {
        let progress = StderrProgress::new(Closed);
        progress.rules_loaded(1);
        progress.files_analyzed(1, 1);
    }
}
