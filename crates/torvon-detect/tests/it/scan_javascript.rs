//! JavaScript end to end: the same call gives the same finding in `.ts` and in `.js`, and a
//! mixed tree is split cleanly by `--lang`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use support::{scan, scan_with, tree};
use torvon_cbom::{CbomContent, Context};
use torvon_detect::ScanOptions;
use torvon_rules::Language;

/// Rule id without its language suffix, severity, context and what the asset is (kind,
/// algorithm, primitive, key size, not where it is): what must not depend on the language of
/// the file.
fn shape(content: &CbomContent) -> Vec<String> {
    let mut shapes: Vec<String> = content
        .findings
        .iter()
        .map(|finding| {
            let id = finding.rule_id.as_str();
            let stem = id.rsplit_once('-').map_or(id, |(stem, _)| stem);
            let asset = &content.assets[finding.asset];
            format!(
                "{stem} {:?} {:?} {:?} {} {:?} {:?}",
                finding.severity,
                finding.context,
                asset.kind,
                asset.algorithm,
                asset.primitive,
                asset.key_size
            )
        })
        .collect();
    shapes.sort();
    shapes
}

#[test]
fn the_javascript_tree_gives_one_finding_per_use_and_tags_the_test_file() {
    let outcome = scan(&tree("js-mixed"));
    let mut seen: Vec<(String, String, Context)> = outcome
        .content
        .findings
        .iter()
        .map(|f| (f.rule_id.clone(), f.place.path().to_string(), f.context))
        .collect();
    seen.sort();
    let expected = [
        ("digest-weak-js", "src/hash.cjs", Context::Main),
        ("digest-weak-js", "src/view.jsx", Context::Main),
        (
            "hardcoded-key-length-js",
            "src/__tests__/rsa.test.js",
            Context::Test,
        ),
        ("hardcoded-key-length-js", "src/rsa.mjs", Context::Main),
        ("hardcoded-protocol-choice-js", "src/tls.js", Context::Main),
        ("hardcoded-protocol-choice-js", "src/tls.js", Context::Main),
        ("jwt-asymmetric-algorithm-js", "src/token.js", Context::Main),
        (
            "key-pair-generator-quantum-vulnerable-js",
            "src/__tests__/rsa.test.js",
            Context::Test,
        ),
        (
            "key-pair-generator-quantum-vulnerable-js",
            "src/rsa.mjs",
            Context::Main,
        ),
        ("legacy-tls-js", "src/tls.js", Context::Main),
        ("tls-recognized-js", "src/tls.js", Context::Main),
        ("tls-recognized-js", "src/tls.js", Context::Main),
    ];
    let expected: Vec<(String, String, Context)> = expected
        .iter()
        .map(|(rule, file, context)| ((*rule).to_string(), (*file).to_string(), *context))
        .collect();
    assert_eq!(seen, expected);
    assert!(outcome.content.findings.iter().all(|f| f.language == "js"));
    assert_eq!(outcome.summary.files_analyzed, 6);
}

#[test]
fn the_same_calls_give_the_same_findings_in_typescript_and_javascript() {
    let ts = scan(&tree("ts-mixed"));
    let js = scan(&tree("js-mixed"));
    assert_eq!(shape(&ts.content), shape(&js.content));
}

#[test]
fn the_javascript_language_filter_gives_the_same_findings_as_the_default_run() {
    let default = scan(&tree("js-mixed"));
    let only = ScanOptions {
        languages: vec![Language::Js],
        ..ScanOptions::default()
    };
    let filtered = scan_with(&tree("js-mixed"), &only);
    assert_eq!(default.content.findings, filtered.content.findings);
    let others = ScanOptions {
        languages: vec![Language::Java, Language::Ts],
        ..ScanOptions::default()
    };
    let none = scan_with(&tree("js-mixed"), &others);
    assert!(none.content.findings.is_empty());
    assert_eq!(none.summary.files_analyzed, 0);
}

#[test]
fn each_language_filter_gives_that_languages_findings_of_the_mixed_tree() {
    let all = scan(&tree("mixed-java-ts-js"));
    assert_eq!(
        all.summary.files_analyzed, 3,
        "the Go file has no rules yet"
    );
    for (language, name) in [
        (Language::Java, "java"),
        (Language::Ts, "ts"),
        (Language::Js, "js"),
    ] {
        let options = ScanOptions {
            languages: vec![language],
            ..ScanOptions::default()
        };
        let only = scan_with(&tree("mixed-java-ts-js"), &options);
        let key = |f: &torvon_cbom::Finding| {
            (
                f.rule_id.clone(),
                f.place.path().to_string(),
                f.place.line(),
            )
        };
        let expected: Vec<_> = all
            .content
            .findings
            .iter()
            .filter(|f| f.language == name)
            .map(key)
            .collect();
        assert!(!expected.is_empty(), "{name}: the tree has a finding");
        let found: Vec<_> = only.content.findings.iter().map(key).collect();
        assert_eq!(found, expected, "{name}");
        assert_eq!(only.summary.files_analyzed, 1, "{name}");
    }
}
