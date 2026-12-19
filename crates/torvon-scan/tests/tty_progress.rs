//! The spinner against an in-memory terminal.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use torvon_endpoint::{ProbeProgress, ProbeStep};
use torvon_scan::tty_progress::TtyProgress;

#[derive(Clone, Default)]
struct Screen(Arc<Mutex<Vec<u8>>>);

impl Screen {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("lock").clone()).expect("UTF-8")
    }
}

impl Write for Screen {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("lock").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn step(index: usize, host: &str) -> ProbeStep<'_> {
    ProbeStep {
        target_index: index,
        target_count: 2,
        host_port: host,
        probe_index: 1,
        probe_count: 9,
        probe_name: "X25519",
    }
}

#[test]
fn it_draws_at_once_never_goes_back_and_erases_itself() {
    let screen = Screen::default();
    let progress = TtyProgress::new(screen.clone(), false);
    assert!(screen.text().starts_with("\r⠋ reading targets"));
    progress.probe_started(&step(2, "b.example:443"));
    progress.probe_started(&step(1, "a.example:443"));
    thread::sleep(Duration::from_millis(250));
    drop(progress);
    let text = screen.text();
    assert!(text.contains("⠙") && text.contains("[2/2] b.example:443 · probe 1/9: X25519"));
    assert!(!text.contains("a.example"));
    assert!(!text.contains('\u{1b}') && !text.contains('\n'));
    let last = text
        .trim_end_matches('\r')
        .rsplit('\r')
        .next()
        .expect("a frame");
    assert!(last.chars().all(|c| c == ' '), "{last:?}");
}

#[test]
fn a_classic_console_gets_ascii_only() {
    let screen = Screen::default();
    let progress = TtyProgress::new(screen.clone(), true);
    progress.probe_started(&step(1, "a.example:443"));
    thread::sleep(Duration::from_millis(200));
    drop(progress);
    assert!(screen.text().is_ascii());
}
