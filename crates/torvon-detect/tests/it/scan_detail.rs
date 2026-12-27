//! What a scan keeps about its files beside the counts, for `--verbose`.

use crate::support;

use std::fs;

use support::scan;
use tempfile::TempDir;

fn write(root: &std::path::Path, name: &str, text: &str) {
    fs::write(root.join(name), text).expect("write");
}

#[test]
fn source_files_split_into_three_groups_that_add_up() {
    let tree = TempDir::new().expect("temp dir");
    write(tree.path(), "plain.ts", "export const a = 1;\n");
    write(
        tree.path(),
        "found.ts",
        "import { createHash } from 'crypto';\ncreateHash('md5');\n",
    );
    write(tree.path(), "broken.js", "const = ;\n");
    let outcome = scan(tree.path());
    let detail = &outcome.detail;
    assert_eq!(detail.with_findings, 1);
    assert_eq!(
        detail.without_candidates + detail.without_findings + detail.with_findings,
        outcome.summary.files_analyzed
    );
    assert!(detail.without_candidates >= 1);
    assert_eq!(detail.slowest.len(), 3);
    assert!(detail.slowest.windows(2).all(|p| p[0].1 >= p[1].1));
}

#[test]
fn partial_files_are_named_up_to_twenty() {
    let tree = TempDir::new().expect("temp dir");
    for number in 0..25 {
        let name = format!("b{number:02}.js");
        write(tree.path(), &name, "require('crypto'); const = ;\n");
    }
    let outcome = scan(tree.path());
    assert_eq!(outcome.summary.files_with_parse_errors, 25);
    assert_eq!(outcome.detail.partial.len(), 20);
    assert_eq!(outcome.detail.partial[0], "b00.js");
}

#[test]
fn unread_files_are_counted_by_extension_and_declarations_apart() {
    let tree = TempDir::new().expect("temp dir");
    for name in [
        "a.md",
        "b.md",
        "server.pem",
        ".env",
        "LICENSE",
        "types.d.ts",
    ] {
        write(tree.path(), name, "text\n");
    }
    let outcome = scan(tree.path());
    let unread: Vec<(&str, u32)> = outcome
        .detail
        .unread
        .iter()
        .map(|(name, count)| (name.as_str(), *count))
        .collect();
    assert_eq!(
        unread,
        [(".env", 1), (".md", 2), (".pem", 1), ("no extension", 1)]
    );
    assert_eq!(outcome.summary.declaration_files, 1);
}
