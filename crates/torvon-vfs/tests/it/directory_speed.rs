//! Speed budget: 100,000 files enumerated in under one second, warm cache.
//!
//! Ignored by default because building the tree takes a while. Run in release:
//! `cargo test -p torvon-vfs --release --test it directory_speed:: -- --ignored --nocapture`
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::time::{Duration, Instant};

use tempfile::TempDir;
use torvon_vfs::{DirectorySource, ExcludeSet, FileSource, WalkLimits};

const FILES: usize = 100_000;
const FILES_PER_DIR: usize = 100;
const BUDGET: Duration = Duration::from_secs(1);

fn build_tree(dir: &TempDir) {
    for index in 0..FILES / FILES_PER_DIR {
        let folder = dir.path().join(format!("d{}/s{index}", index % 50));
        fs::create_dir_all(&folder).expect("make dirs");
        for file in 0..FILES_PER_DIR {
            fs::write(folder.join(format!("f{file}.txt")), b"x").expect("write file");
        }
    }
}

fn open(dir: &TempDir) -> DirectorySource {
    let excludes = ExcludeSet::new(true, &[], None).expect("valid");
    DirectorySource::open(dir.path(), WalkLimits::default(), &excludes).expect("open")
}

#[test]
#[ignore = "builds 100,000 files; run on demand in release"]
fn one_hundred_thousand_files_are_enumerated_within_the_budget() {
    let dir = TempDir::new().expect("temp dir");
    build_tree(&dir);
    let _warm = open(&dir);
    let start = Instant::now();
    let source = open(&dir);
    let elapsed = start.elapsed();
    println!("enumerated {} files in {elapsed:?}", source.files().len());
    assert_eq!(source.files().len(), FILES);
    assert!(elapsed < BUDGET, "took {elapsed:?}, budget is {BUDGET:?}");
}
