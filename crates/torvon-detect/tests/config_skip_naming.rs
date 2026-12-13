//! The walker names a configuration file it skips, in any letter case, because the scan hands
//! it the same name table it classifies with.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;

use tempfile::TempDir;
use torvon_detect::skip_naming;
use torvon_vfs::{DirectorySource, ExcludeSet, FileSource, WalkLimits};

#[test]
fn too_large_configuration_files_are_named_and_decoys_are_only_counted() {
    let dir = TempDir::new().expect("temp dir");
    let big = [b'a'; 64];
    for name in [
        "Web.Release.config",
        "appsettings.Staging.json",
        "App.config",
        "web.config.bak",
        "package.json",
        "nuget.config",
    ] {
        fs::write(dir.path().join(name), big).expect("write");
    }
    let limits = WalkLimits {
        max_file_size: 16,
        ..WalkLimits::default()
    };
    let excludes = ExcludeSet::new(true, &[], None).expect("valid globs");
    let source =
        DirectorySource::open_naming(dir.path(), limits, &excludes, skip_naming()).expect("open");
    let named: Vec<String> = source
        .skipped_entries()
        .into_iter()
        .map(|entry| entry.path)
        .collect();
    assert_eq!(
        named,
        [
            "App.config",
            "Web.Release.config",
            "appsettings.Staging.json",
            // A dependency manifest, not a configuration decoy.
            "package.json"
        ]
    );
}
