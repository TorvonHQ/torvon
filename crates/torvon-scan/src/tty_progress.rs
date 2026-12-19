//! The spinner of an endpoint scan (FR-028): one line on a terminal, redrawn in place with `\r`
//! and padded with spaces, no ANSI sequences. It is erased when dropped.

use std::io::Write;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use torvon_endpoint::{ProbeProgress, ProbeStep};

const BRAILLE: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const ASCII: [&str; 4] = ["|", "/", "-", "\\"];
const FRAME: Duration = Duration::from_millis(80);

struct Line<W> {
    out: W,
    text: String,
    frame: usize,
    /// The width of the line on screen, to cover it with spaces.
    drawn: usize,
    /// The highest target index shown; the line never goes back.
    index: usize,
    ascii: bool,
    started: Instant,
}

impl<W: Write> Line<W> {
    /// Redraws the line. A failure to write is ignored: progress is never worth ending a scan.
    fn draw(&mut self) {
        let frames: &[&str] = if self.ascii { &ASCII } else { &BRAILLE };
        let dot = if self.ascii { "-" } else { "·" };
        let seconds = self.started.elapsed().as_secs_f32();
        let line = format!(
            "{} {} {dot} {seconds:.1}s",
            frames[self.frame % frames.len()],
            self.text
        );
        let width = line.chars().count();
        let padding = " ".repeat(self.drawn.saturating_sub(width));
        let _ = write!(self.out, "\r{line}{padding}");
        let _ = self.out.flush();
        self.drawn = width;
        self.frame += 1;
    }

    fn erase(&mut self) {
        let _ = write!(self.out, "\r{}\r", " ".repeat(self.drawn));
        let _ = self.out.flush();
        self.drawn = 0;
    }
}

/// The spinner. Its thread redraws until the value is dropped.
pub struct TtyProgress<W: Write + Send + 'static> {
    line: Arc<Mutex<Line<W>>>,
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

fn lock<W>(line: &Mutex<Line<W>>) -> MutexGuard<'_, Line<W>> {
    line.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<W: Write + Send + 'static> TtyProgress<W> {
    /// Draws the first frame at once. `ascii` picks `| / - \` for a console without braille.
    pub fn new(out: W, ascii: bool) -> Self {
        let mut first = Line {
            out,
            text: "reading targets".to_string(),
            frame: 0,
            drawn: 0,
            index: 0,
            ascii,
            started: Instant::now(),
        };
        first.draw();
        let line = Arc::new(Mutex::new(first));
        let (stop, stopped) = mpsc::channel::<()>();
        let drawn = Arc::clone(&line);
        let thread = thread::spawn(move || {
            while stopped.recv_timeout(FRAME) == Err(RecvTimeoutError::Timeout) {
                lock(&drawn).draw();
            }
        });
        Self {
            line,
            stop: Some(stop),
            thread: Some(thread),
        }
    }
}

impl<W: Write + Send + 'static> ProbeProgress for TtyProgress<W> {
    fn targets_read(&self, count: usize) {
        lock(&self.line).text = format!("reading {count} targets");
    }

    fn probe_started(&self, step: &ProbeStep<'_>) {
        let mut line = lock(&self.line);
        if step.target_index < line.index {
            return;
        }
        line.index = step.target_index;
        let dot = if line.ascii { "-" } else { "·" };
        line.text = format!(
            "[{}/{}] {} {dot} probe {}/{}: {}",
            step.target_index,
            step.target_count,
            step.host_port,
            step.probe_index,
            step.probe_count,
            step.probe_name
        );
    }

    fn target_finished(&self, _target_index: usize) {}
}

impl<W: Write + Send + 'static> Drop for TtyProgress<W> {
    fn drop(&mut self) {
        // Closing the channel ends the thread's wait.
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        lock(&self.line).erase();
    }
}
