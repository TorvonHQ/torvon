//! The spinner against an in-memory terminal.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use torvon_detect::ScanProgress;
use torvon_endpoint::{ProbeProgress, ProbeStep};
use torvon_rules::Language;
use torvon_scan::endpoint_spinner::EndpointSpinner;
use torvon_scan::repo_spinner::RepoSpinner;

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
    let progress = EndpointSpinner::new(screen.clone(), false);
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
    let progress = EndpointSpinner::new(screen.clone(), true);
    progress.probe_started(&step(1, "a.example:443"));
    thread::sleep(Duration::from_millis(200));
    drop(progress);
    assert!(screen.text().is_ascii());
}

#[test]
fn lines_printed_above_are_kept_and_the_spinner_is_drawn_again() {
    let screen = Screen::default();
    let progress = EndpointSpinner::new(screen.clone(), true);
    progress.print_above(&["[1/1] a.example:443: the name did not resolve".to_string()]);
    let text = screen.text();
    let after = text
        .split_once("the name did not resolve\n")
        .expect("the line")
        .1;
    assert!(after.contains("reading targets"), "{after:?}");
}

#[test]
fn the_stages_of_a_scan_share_one_line() {
    let screen = Screen::default();
    let progress = RepoSpinner::new(screen.clone(), false);
    let shows = |expected: &str| {
        thread::sleep(Duration::from_millis(200));
        assert!(screen.text().contains(expected), "{expected}");
    };
    shows("[1/3] Finding files · 0.");
    progress.files_found(9);
    progress.preparing_language(Language::Ts, 2, 2);
    shows("[2/3] Preparing rules · ts, 2 of 2 · 0.");
    progress.rules_prepared(140, &[Language::Ts, Language::Js]);
    progress.files_analyzed(5, 9);
    progress.files_analyzed(4, 9);
    shows("[3/3] Reading files · 5 of 9 · 0.");
    drop(progress);
    let text = screen.text();
    assert!(!text.contains("4 of 9"));
    assert!(!text.contains('\n') && !text.contains('\u{1b}'), "{text:?}");
    assert!(text.ends_with('\r'), "erased at the end");
}

#[test]
fn stage_two_says_when_there_is_no_rule_to_prepare() {
    let screen = Screen::default();
    let progress = RepoSpinner::new(screen.clone(), false);
    progress.files_found(1);
    progress.rules_prepared(0, &[]);
    // No wait: the stage ends as soon as it starts, so it is drawn at once.
    let text = screen.text();
    drop(progress);
    assert!(
        text.contains("[2/3] Preparing rules · none needed"),
        "{text:?}"
    );
}

#[test]
fn a_classic_console_gets_ascii_stages() {
    let screen = Screen::default();
    let progress = RepoSpinner::new(screen.clone(), true);
    progress.files_found(3);
    progress.preparing_language(Language::Java, 1, 1);
    thread::sleep(Duration::from_millis(200));
    drop(progress);
    assert!(screen.text().is_ascii());
}
