//! The repository scan cannot reach network code (SC-006, FR-003).
//!
//! The dependency graph tests in `architecture.rs` keep the network crate out of every layer
//! below `torvon-scan`. This test covers the composing crate itself: only the endpoint command
//! and its arguments may name `torvon_net`, so the repository scan, `validate`, `rules` and
//! `langs` code paths never mention it.

use std::path::Path;
use std::{fs, io};

use torvon_arch_tests::reachability::{files_naming, SourceText};

/// The only files of `torvon-scan` that may name the network crate.
const ALLOWED: &[&str] = &["commands/scan_endpoint.rs"];

fn read_sources(dir: &Path, base: &Path, out: &mut Vec<SourceText>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            read_sources(&path, base, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let relative = path
                .strip_prefix(base)
                .map_err(io::Error::other)?
                .to_string_lossy()
                .replace('\\', "/");
            out.push(SourceText::new(&relative, &fs::read_to_string(&path)?));
        }
    }
    Ok(())
}

#[test]
fn only_the_endpoint_command_names_the_network_crate() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../torvon-scan/src");
    let mut files = Vec::new();
    read_sources(&src, &src, &mut files).expect("read torvon-scan sources");
    assert!(
        files.len() > 10,
        "too few sources found: the guard would check nothing"
    );
    let hits = files_naming(&files, "torvon_net", ALLOWED);
    assert!(
        hits.is_empty(),
        "these torvon-scan files name torvon_net but may not: {hits:?}"
    );
}
