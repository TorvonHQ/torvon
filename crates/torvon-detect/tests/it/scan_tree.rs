//! Scanning small trees end to end: what is found, how it is tagged, and what the policy says.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use support::{scan, scan_with, stamp, tree};
use tempfile::TempDir;
use torvon_cbom::{to_cbom_json, validate_cbom, AssetKind, Context, Verdict};
use torvon_detect::ScanOptions;
use torvon_rules::{Language, Severity};

#[test]
fn the_mixed_tree_gives_one_finding_per_use_and_tags_the_test_file() {
    let outcome = scan(&tree("java-mixed"));
    let findings = &outcome.content.findings;
    assert_eq!(findings.len(), 6, "{findings:#?}");
    let mut seen: Vec<(String, String, Context)> = findings
        .iter()
        .map(|f| (f.rule_id.clone(), f.place.path().to_string(), f.context))
        .collect();
    seen.sort();
    let expected = [
        (
            "hardcoded-key-length-java",
            "src/main/java/app/Keys.java",
            Context::Main,
        ),
        (
            "hardcoded-key-length-java",
            "src/test/java/app/KeysTest.java",
            Context::Test,
        ),
        (
            "hardcoded-private-key-java",
            "src/main/java/app/Secrets.java",
            Context::Main,
        ),
        (
            "hardcoded-protocol-choice-java",
            "src/main/java/app/Client.java",
            Context::Main,
        ),
        (
            "key-pair-generator-java",
            "src/main/java/app/Keys.java",
            Context::Main,
        ),
        (
            "tls-recognized-java",
            "src/main/java/app/Client.java",
            Context::Main,
        ),
    ];
    assert_eq!(seen.len(), expected.len());
    for (found, (rule, file, context)) in seen.iter().zip(expected) {
        assert_eq!(found, &(rule.to_string(), file.to_string(), context));
    }
}

#[test]
fn findings_carry_severity_language_line_and_key_size_but_no_track() {
    let outcome = scan(&tree("java-mixed"));
    let keys = outcome
        .content
        .findings
        .iter()
        .find(|f| f.rule_id == "hardcoded-key-length-java" && f.place.path().ends_with("Keys.java"))
        .expect("the key length finding");
    assert_eq!(keys.severity.as_str(), "high");
    assert_eq!(keys.language, "java");
    assert_eq!(keys.place.line(), Some(8));
    assert!(keys.track.is_none() && keys.status.is_none());
    let asset = &outcome.content.assets[keys.asset];
    assert_eq!(asset.key_size, Some(1024));
    let protocol = outcome
        .content
        .assets
        .iter()
        .find(|a| a.kind == AssetKind::Protocol)
        .expect("a protocol asset");
    assert_eq!(protocol.algorithm, "TLSv1.2");
}

#[test]
fn the_summary_counts_files_findings_and_the_non_source_file() {
    let summary = scan(&tree("java-mixed")).summary;
    assert_eq!(summary.files_analyzed, 4);
    assert_eq!(summary.not_source, 1);
    assert_eq!(summary.findings_of(Severity::Critical), 2);
    assert_eq!(summary.findings_of(Severity::High), 3);
    assert_eq!(summary.findings_of(Severity::Medium), 0);
    assert_eq!(summary.findings_of(Severity::Info), 1);
    assert_eq!(summary.findings_total(), 6);
}

#[test]
fn the_mixed_tree_cbom_validates_and_records_the_coverage() {
    let outcome = scan(&tree("java-mixed"));
    let text = to_cbom_json(&outcome.content, &stamp()).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    assert!(text.contains("\"torvon:files-analyzed\""));
    assert!(text.contains("\"java,csharp,ts,js,terraform\""));
    assert!(text.contains("\"torvon:not-measured:0\""));
}

#[test]
fn the_marker_names_only_the_selected_languages() {
    let only = ScanOptions {
        languages: vec![Language::Csharp, Language::Go],
        ..ScanOptions::default()
    };
    let coverage = scan_with(&tree("dotnet-mixed"), &only)
        .content
        .coverage
        .expect("coverage");
    assert_eq!(coverage.searched_languages, ["csharp"]);
}

#[test]
fn a_clean_tree_has_no_findings_and_passes_every_gate() {
    let summary = scan(&tree("clean")).summary;
    assert_eq!(summary.findings_total(), 0);
    for severity in Severity::ALL {
        assert!(!summary.gate(Some(*severity), false));
    }
}

#[test]
fn one_high_finding_fails_at_high_and_passes_at_critical() {
    let summary = scan(&tree("one-high")).summary;
    assert_eq!(summary.findings_of(Severity::High), 1);
    assert_eq!(summary.findings_total(), 1);
    assert!(summary.gate(Some(Severity::High), false));
    assert!(!summary.gate(Some(Severity::Critical), false));
    assert!(!summary.gate(None, false));
}

#[test]
fn an_empty_directory_analyzes_nothing_and_passes() {
    let dir = TempDir::new().expect("temp dir");
    let outcome = scan(dir.path());
    assert_eq!(outcome.summary.files_analyzed, 0);
    assert!(outcome.content.findings.is_empty());
    assert!(!outcome.summary.gate(Some(Severity::Info), true));
}

#[test]
fn a_language_filter_that_excludes_java_analyzes_no_java_file() {
    let options = ScanOptions {
        languages: vec![Language::Go],
        ..ScanOptions::default()
    };
    let outcome = scan_with(&tree("java-mixed"), &options);
    assert_eq!(outcome.summary.files_analyzed, 0);
    assert!(outcome.content.findings.is_empty());
    let unsupported = ScanOptions {
        languages: vec![Language::Python],
        ..ScanOptions::default()
    };
    assert_eq!(
        scan_with(&tree("java-mixed"), &unsupported)
            .summary
            .files_analyzed,
        0
    );
}

#[test]
fn only_the_csharp_language_reads_and_counts_configuration_files() {
    let csharp = ScanOptions {
        languages: vec![Language::Csharp],
        ..ScanOptions::default()
    };
    let with = scan_with(&tree("dotnet-config"), &csharp);
    assert_eq!(with.summary.config_files, 5);
    assert!(with
        .content
        .findings
        .iter()
        .any(|f| f.place.path().ends_with("web.config")));
    for other in [Language::Java, Language::Go, Language::Ts, Language::Js] {
        let options = ScanOptions {
            languages: vec![other],
            ..ScanOptions::default()
        };
        let outcome = scan_with(&tree("dotnet-config"), &options);
        assert_eq!(outcome.summary.config_files, 0, "{other:?}");
        assert_eq!(outcome.summary.config_parse_errors, 0, "{other:?}");
        assert_eq!(outcome.summary.files_analyzed, 0, "{other:?}");
        assert!(outcome.content.findings.is_empty(), "{other:?}");
    }
}

#[test]
fn declaration_files_are_counted_never_searched_and_follow_the_language_filter() {
    let dir = TempDir::new().expect("tempdir");
    let call = "export const k = crypto.generateKeyPairSync('rsa', { modulusLength: 1024 });
";
    for name in ["types.d.ts", "api.d.mts", "lib.d.cts"] {
        std::fs::write(dir.path().join(name), call).expect("write");
    }
    std::fs::write(dir.path().join("notes.md"), "text").expect("write");
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    assert_eq!(outcome.summary.declaration_files, 3);
    assert_eq!(outcome.summary.not_source, 1);
    assert_eq!(outcome.summary.files_analyzed, 0);
    assert!(outcome.content.findings.is_empty());
    assert!(!outcome.summary.gate(None, true));
    let java_only = ScanOptions {
        languages: vec![Language::Java],
        ..ScanOptions::default()
    };
    let outcome = scan_with(dir.path(), &java_only);
    assert_eq!(outcome.summary.declaration_files, 0);
    assert_eq!(outcome.summary.not_source, 4);
}

#[test]
fn the_typescript_tree_gives_one_finding_per_use_and_tags_the_test_file() {
    let outcome = scan(&tree("ts-mixed"));
    let mut seen: Vec<(String, String, Context)> = outcome
        .content
        .findings
        .iter()
        .map(|f| (f.rule_id.clone(), f.place.path().to_string(), f.context))
        .collect();
    seen.sort();
    let expected = [
        ("digest-weak-ts", "src/hash.ts", Context::Main),
        ("digest-weak-ts", "src/view.tsx", Context::Main),
        (
            "hardcoded-key-length-ts",
            "src/__tests__/rsa.test.ts",
            Context::Test,
        ),
        ("hardcoded-key-length-ts", "src/rsa.ts", Context::Main),
        ("hardcoded-protocol-choice-ts", "src/tls.ts", Context::Main),
        ("hardcoded-protocol-choice-ts", "src/tls.ts", Context::Main),
        ("jwt-asymmetric-algorithm-ts", "src/token.ts", Context::Main),
        (
            "key-pair-generator-quantum-vulnerable-ts",
            "src/__tests__/rsa.test.ts",
            Context::Test,
        ),
        (
            "key-pair-generator-quantum-vulnerable-ts",
            "src/rsa.ts",
            Context::Main,
        ),
        ("legacy-tls-ts", "src/tls.ts", Context::Main),
        ("tls-recognized-ts", "src/tls.ts", Context::Main),
        ("tls-recognized-ts", "src/tls.ts", Context::Main),
    ];
    let expected: Vec<(String, String, Context)> = expected
        .iter()
        .map(|(rule, file, context)| ((*rule).to_string(), (*file).to_string(), *context))
        .collect();
    assert_eq!(seen, expected);
    assert!(outcome.content.findings.iter().all(|f| f.language == "ts"));
    assert_eq!(outcome.summary.files_analyzed, 6);
    assert_eq!(outcome.summary.declaration_files, 1);
}

#[test]
fn the_typescript_language_filter_gives_the_same_findings_as_the_default_run() {
    let default = scan(&tree("ts-mixed"));
    let only = ScanOptions {
        languages: vec![Language::Ts],
        ..ScanOptions::default()
    };
    let filtered = scan_with(&tree("ts-mixed"), &only);
    assert_eq!(default.content.findings, filtered.content.findings);
    let java = ScanOptions {
        languages: vec![Language::Java, Language::Js],
        ..ScanOptions::default()
    };
    let none = scan_with(&tree("ts-mixed"), &java);
    assert!(none.content.findings.is_empty());
    assert_eq!(none.summary.files_analyzed, 0);
}

/// One rule of each area of Node, Web Crypto, token and library cryptography in `ts-coverage`.
const TS_COVERAGE_AREAS: [&str; 57] = [
    "key-pair-generator-quantum-vulnerable-ts",
    "elliptic-curve-ts",
    "ecdh-key-agreement-ts",
    "dh-key-size-ts",
    "key-agreement-ts",
    "signature-weak-hash-ts",
    "signature-quantum-vulnerable-ts",
    "cipher-rsa-ts",
    "cipher-legacy-ts",
    "cipher-recognized-ts",
    "digest-weak-ts",
    "digest-recognized-ts",
    "mac-weak-ts",
    "mac-sha1-ts",
    "mac-recognized-ts",
    "webcrypto-key-quantum-vulnerable-ts",
    "webcrypto-digest-weak-ts",
    "webcrypto-recognized-ts",
    "tls-recognized-ts",
    "legacy-tls-ts",
    "jwt-asymmetric-algorithm-ts",
    "jwt-symmetric-recognized-ts",
    "jose-asymmetric-algorithm-ts",
    "forge-rsa-key-size-ts",
    "forge-digest-weak-ts",
    "forge-recognized-ts",
    "rsa-private-key-operation-ts",
    "jwe-key-management-ts",
    "key-pair-generator-post-quantum-ts",
    "kem-operation-ts",
    "noble-post-quantum-ts",
    "noble-post-quantum-hybrid-ts",
    "webcrypto-post-quantum-ts",
    "webcrypto-hybrid-ts",
    "forge-ed25519-ts",
    "forge-rsa-signature-ts",
    "forge-rsa-encryption-ts",
    "elliptic-key-ts",
    "elliptic-signature-ts",
    "elliptic-key-agreement-ts",
    "noble-curves-signature-ts",
    "noble-curves-key-agreement-ts",
    "noble-curves-key-generation-ts",
    "nacl-signature-ts",
    "nacl-key-agreement-ts",
    "sodium-signature-ts",
    "sodium-key-agreement-ts",
    "sodium-kem-hybrid-ts",
    "sodium-kem-post-quantum-ts",
    "node-rsa-key-ts",
    "node-rsa-signature-ts",
    "node-rsa-encryption-ts",
    "jsrsasign-key-ts",
    "jsrsasign-signature-ts",
    "openpgp-key-ts",
    "ssh2-key-ts",
    "selfsigned-certificate-ts",
];

#[test]
fn the_coverage_tree_finds_every_area_of_node_cryptography() {
    let outcome = scan(&tree("ts-coverage"));
    let mut rules: Vec<&str> = outcome
        .content
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    rules.sort_unstable();
    rules.dedup();
    for area in TS_COVERAGE_AREAS {
        assert!(rules.contains(&area), "{area} is missing: {rules:?}");
    }
    assert_eq!(outcome.summary.files_analyzed, 22);
}

/// What `dotnet-mixed` holds, sorted: rule, file, context.
const CSHARP_MIXED_FINDINGS: [(&str, &str, Context); 15] = [
    ("digest-recognized-csharp", "src/Hash.cs", Context::Main),
    ("digest-weak-csharp", "src/Hash.cs", Context::Main),
    ("digest-weak-csharp", "src/Hash.cs", Context::Main),
    ("digest-weak-csharp", "src/Program.cs", Context::Main),
    ("hardcoded-key-length-csharp", "src/Keys.cs", Context::Main),
    ("hardcoded-key-length-csharp", "src/Keys.cs", Context::Main),
    (
        "hardcoded-key-length-csharp",
        "tests/KeysTests.cs",
        Context::Test,
    ),
    (
        "hardcoded-protocol-choice-csharp",
        "src/Tls.cs",
        Context::Main,
    ),
    (
        "jwt-asymmetric-algorithm-csharp",
        "src/Token.cs",
        Context::Main,
    ),
    (
        "key-generator-quantum-vulnerable-csharp",
        "src/Keys.cs",
        Context::Main,
    ),
    (
        "key-generator-quantum-vulnerable-csharp",
        "src/Keys.cs",
        Context::Main,
    ),
    (
        "key-generator-quantum-vulnerable-csharp",
        "src/Program.cs",
        Context::Main,
    ),
    (
        "key-generator-quantum-vulnerable-csharp",
        "tests/KeysTests.cs",
        Context::Test,
    ),
    ("legacy-tls-csharp", "src/Tls.cs", Context::Main),
    (
        "signature-weak-hash-csharp",
        "src/Program.cs",
        Context::Main,
    ),
];

#[test]
fn the_csharp_tree_gives_one_finding_per_use_and_tags_the_test_file() {
    let outcome = scan(&tree("dotnet-mixed"));
    let mut seen: Vec<(String, String, Context)> = outcome
        .content
        .findings
        .iter()
        .map(|f| (f.rule_id.clone(), f.place.path().to_string(), f.context))
        .collect();
    seen.sort();
    let expected = CSHARP_MIXED_FINDINGS;
    let expected: Vec<(String, String, Context)> = expected
        .iter()
        .map(|(rule, file, context)| ((*rule).to_string(), (*file).to_string(), *context))
        .collect();
    assert_eq!(seen, expected);
    assert!(outcome
        .content
        .findings
        .iter()
        .all(|f| f.language == "csharp"));
    assert_eq!(outcome.summary.files_analyzed, 6);
    assert_eq!(outcome.summary.not_source, 2);
}

#[test]
fn the_csharp_language_filter_gives_the_same_findings_as_the_default_run() {
    let default = scan(&tree("dotnet-mixed"));
    let only = ScanOptions {
        languages: vec![Language::Csharp],
        ..ScanOptions::default()
    };
    let filtered = scan_with(&tree("dotnet-mixed"), &only);
    assert_eq!(default.content.findings, filtered.content.findings);
    let other = ScanOptions {
        languages: vec![Language::Java, Language::Ts],
        ..ScanOptions::default()
    };
    let none = scan_with(&tree("dotnet-mixed"), &other);
    assert!(none.content.findings.is_empty());
    assert_eq!(none.summary.files_analyzed, 0);
}

#[test]
fn the_csharp_coverage_tree_finds_every_rule_and_rates_quantum_vulnerable_uses_high() {
    let outcome = scan(&tree("dotnet-coverage"));
    let found: Vec<&str> = outcome
        .content
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    let set = torvon_rules::builtin_rules().expect("the catalogue loads");
    let mut missing = Vec::new();
    for rule in torvon_rules::RuleSet::rules(&set) {
        // Configuration rules are exercised by the `dotnet-config` tree, not by this code tree.
        if rule.language == Language::Csharp
            && rule.grammar.is_none()
            && !found.contains(&rule.id.as_str())
        {
            missing.push(rule.id.clone());
        }
    }
    assert!(
        missing.is_empty(),
        "no finding on dotnet-coverage: {missing:?}"
    );
    for finding in &outcome.content.findings {
        if finding
            .rule_id
            .starts_with("key-generator-quantum-vulnerable")
            || finding.rule_id.starts_with("elliptic-curve")
            || finding.rule_id.starts_with("signature-quantum-vulnerable")
            || finding.rule_id.starts_with("cipher-rsa")
            || finding.rule_id.starts_with("jwt-asymmetric")
        {
            assert_eq!(
                finding.severity,
                torvon_cbom::Severity::High,
                "{}",
                finding.rule_id
            );
        }
    }
    assert_eq!(outcome.summary.files_analyzed, 12);
}

#[test]
fn each_language_filter_gives_that_languages_findings_of_the_mixed_tree() {
    let all = scan(&tree("mixed-java-ts-csharp"));
    assert_eq!(
        all.summary.files_analyzed, 3,
        "the Go file has no rules yet"
    );
    for (language, name) in [
        (Language::Java, "java"),
        (Language::Ts, "ts"),
        (Language::Csharp, "csharp"),
    ] {
        let options = ScanOptions {
            languages: vec![language],
            ..ScanOptions::default()
        };
        let only = scan_with(&tree("mixed-java-ts-csharp"), &options);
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
