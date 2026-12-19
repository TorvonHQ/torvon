//! The progress port: a scan with a sink gives the outcome of a scan without one, and the
//! counts it reports never go back or past the total.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::sync::Mutex;

use support::{detector, open, stamp, tree};
use torvon_cbom::to_cbom_json;
use torvon_detect::{Detector, NoProgress, ScanOptions, ScanProgress};
use torvon_vfs::{FileSource, WalkLimits};

/// Remembers every `files_analyzed` call, in the order it arrived.
#[derive(Default)]
struct Recorder {
    counts: Mutex<Vec<(usize, usize)>>,
}

impl ScanProgress for Recorder {
    fn rules_loaded(&self, _count: usize) {}

    fn walk_started(&self) {}

    fn files_found(&self, _count: usize) {}

    fn files_analyzed(&self, done: usize, total: usize) {
        self.counts.lock().expect("lock").push((done, total));
    }

    fn output_written(&self, _name: &'static str) {}
}

const MIXED: &str = "mixed-java-ts-csharp";

#[test]
fn a_sink_does_not_change_the_outcome() {
    let source = open(&tree(MIXED), WalkLimits::default());
    let options = ScanOptions::default();
    let plain = detector().scan(&source, &options).expect("scan");
    let recorder = Recorder::default();
    let reported = detector()
        .scan_with_progress(&source, &options, &recorder)
        .expect("scan");
    let silent = detector()
        .scan_with_progress(&source, &options, &NoProgress)
        .expect("scan");
    let json = |outcome: &torvon_detect::ScanOutcome| {
        to_cbom_json(&outcome.content, &stamp()).expect("serialize")
    };
    assert_eq!(json(&plain), json(&reported));
    assert_eq!(json(&plain), json(&silent));
    assert_eq!(
        format!("{:?}", plain.summary),
        format!("{:?}", reported.summary)
    );
}

#[test]
fn counts_only_go_forward_and_end_on_the_total_on_any_thread_count() {
    let source = open(&tree(MIXED), WalkLimits::default());
    let total = source.files().len();
    for threads in [Some(1), None] {
        let recorder = Recorder::default();
        let options = ScanOptions {
            threads,
            ..ScanOptions::default()
        };
        detector()
            .scan_with_progress(&source, &options, &recorder)
            .expect("scan");
        let seen = recorder.counts.lock().expect("lock").clone();
        assert!(!seen.is_empty(), "a tree with files reports at least once");
        assert!(seen
            .iter()
            .all(|(done, all)| *done <= total && *all == total));
        let mut kept = 0;
        for (done, _) in &seen {
            kept = kept.max(*done);
        }
        assert_eq!(kept, total, "threads {threads:?}: {seen:?}");
    }
}
