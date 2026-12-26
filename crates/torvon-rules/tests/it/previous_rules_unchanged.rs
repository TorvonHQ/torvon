//! Every rule of the files shipped before the `grammar` field was added loads with the same
//! fields. The snapshot holds one fingerprint per rule, taken with the loader as it
//! was before the field existed. `TORVON_BLESS=1` rewrites it; do that only for a deliberate
//! change to an old rule file, and review the diff by hand.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::Path;

use torvon_rules::{builtin_rules, RuleSet};

const SNAPSHOT: &str = "tests/snapshots/previous_rules.txt";

/// Fields added after the snapshot was taken, in the form they take when left at their default.
const ADDED_LATER: [&str; 6] = [
    "grammar: None,",
    "by_algorithm: [],",
    "imports: [],",
    "material: None,",
    "name: None,",
    "asset: None,",
];

/// The debug text without the `title` field, added later: one line when absent, three when set.
fn without_title(text: &str) -> impl Iterator<Item = &str> {
    let mut inside = false;
    text.lines().filter(move |line| {
        let line = line.trim();
        if inside {
            inside = line != "),";
            return false;
        }
        inside = line == "title: Some(";
        !inside && line != "title: None,"
    })
}

/// FNV-1a over the debug text of a rule, without the fields that did not exist then. An escaped
/// CRLF in a multi-line pattern counts as LF, so a rule file checked out with CRLF hashes like
/// its LF form.
fn fingerprint(text: &str) -> u64 {
    without_title(&text.replace("\\r\\n", "\\n"))
        .filter(|line| !ADDED_LATER.contains(&line.trim()))
        .flat_map(|line| line.bytes().chain(std::iter::once(b'\n')))
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

fn current() -> String {
    use std::fmt::Write;
    let set = builtin_rules().expect("the built-in rules are valid");
    let mut lines = String::new();
    for rule in set.rules().iter().filter(|rule| rule.grammar.is_none()) {
        let hash = fingerprint(&format!("{rule:#?}"));
        let _ = writeln!(lines, "{} {hash:016x}", rule.id);
    }
    lines
}

#[test]
fn the_rules_of_the_previous_slices_load_with_the_same_fields() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT);
    let now = current();
    if std::env::var_os("TORVON_BLESS").is_some() {
        fs::write(&path, &now).expect("write the snapshot");
    }
    let recorded = fs::read_to_string(&path)
        .expect("the snapshot exists")
        .replace("\r\n", "\n");
    assert_eq!(now, recorded);
}
