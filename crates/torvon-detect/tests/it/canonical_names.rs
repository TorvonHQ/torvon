//! One algorithm is one asset, however each language writes it, and the written name stays.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::LazyLock;

use torvon_cbom::{CbomContent, Primitive};
use torvon_detect::{Detector, ScanOptions, TreeSitterDetector};
use torvon_vfs::WalkLimits;

use crate::support;

static DETECTOR: LazyLock<TreeSitterDetector> = LazyLock::new(support::detector);

fn scanned(files: &[(&str, &str)]) -> CbomContent {
    let root = tempfile::tempdir().expect("temporary tree");
    for (file, source) in files {
        std::fs::write(root.path().join(file), source).expect("write source");
    }
    let tree = support::open(root.path(), WalkLimits::default());
    let found = DETECTOR.scan(&tree, &ScanOptions::default());
    torvon_cbom::normalize(&found.expect("the scan runs").content)
}

/// The names of the assets with `primitive`, with the number of places of each.
fn assets(content: &CbomContent, primitive: Primitive) -> Vec<(String, usize)> {
    content
        .assets
        .iter()
        .filter(|asset| asset.primitive == primitive)
        .map(|asset| (asset.algorithm.clone(), asset.locations.len()))
        .collect()
}

fn written(content: &CbomContent) -> Vec<Option<String>> {
    let mut names: Vec<_> = content
        .findings
        .iter()
        .map(|finding| finding.name_as_written.clone())
        .collect();
    names.sort();
    names
}

const JAVA_SHA1: &str = "import java.security.MessageDigest;\nclass A { void f() throws Exception {\nMessageDigest.getInstance(\"SHA-1\");\nMessageDigest.getInstance(\"SHA1\");\n} }\n";
const JS_SHA1: &str = "const crypto = require(\"crypto\");\ncrypto.createHash(\"sha1\");\n";
const CS_SHA1: &str =
    "using System.Security.Cryptography;\nclass B { void F() { var h = SHA1.Create(); } }\n";

#[test]
fn one_hash_written_three_ways_is_one_asset() {
    let files = [("A.java", JAVA_SHA1), ("a.js", JS_SHA1), ("B.cs", CS_SHA1)];
    let content = scanned(&files);
    assert_eq!(
        assets(&content, Primitive::Hash),
        [("SHA-1".to_string(), 4)]
    );
    let some = |name: &str| Some(name.to_string());
    assert_eq!(
        written(&content),
        [None, some("SHA1"), some("SHA1"), some("sha1")]
    );
    let reversed = [("B.cs", CS_SHA1), ("a.js", JS_SHA1), ("A.java", JAVA_SHA1)];
    assert_eq!(scanned(&reversed), content);
}

fn java(calls: &str) -> CbomContent {
    let source = format!(
        "import java.security.MessageDigest;\nimport java.security.Signature;\nclass A {{ void f() throws Exception {{\n{calls}\n}} }}\n"
    );
    scanned(&[("A.java", &source)])
}

#[test]
fn names_that_look_alike_stay_apart() {
    let calls = ["SHA-256", "SHA3-256", "SHA-512", "SHA-512/256"]
        .map(|name| format!("MessageDigest.getInstance(\"{name}\");"));
    assert_eq!(assets(&java(&calls.join("\n")), Primitive::Hash).len(), 4);
}

#[test]
fn one_signature_written_several_ways_is_one_asset() {
    let calls =
        ["SHA1withRSA", "SHA1WithRSA"].map(|name| format!("Signature.getInstance(\"{name}\");"));
    let found = assets(&java(&calls.join("\n")), Primitive::Signature);
    assert_eq!(found, [("SHA1withRSA".to_string(), 2)]);
}

#[test]
fn an_unlisted_name_keeps_its_spelling() {
    let content = java("MessageDigest.getInstance(\"SHA-1\");");
    assert_eq!(written(&content), [None]);
    let sha = java("MessageDigest.getInstance(\"SHA\");");
    assert_eq!(written(&sha), [Some("SHA".to_string())]);
}
