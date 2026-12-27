//! A proven key under 2048 bits of an RSA, DSA or DH key is critical; other sizes are not.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::LazyLock;

use torvon_cbom::Severity;
use torvon_detect::{Detector, ScanOptions, TreeSitterDetector};
use torvon_vfs::WalkLimits;

use crate::support;

static DETECTOR: LazyLock<TreeSitterDetector> = LazyLock::new(support::detector);

/// Line, severity and whether the text is the size band's, of each finding.
fn scanned(file: &str, source: &str) -> Vec<(u32, Severity, bool)> {
    let root = tempfile::tempdir().expect("temporary tree");
    std::fs::write(root.path().join(file), source).expect("write source");
    let tree = support::open(root.path(), WalkLimits::default());
    let found = DETECTOR.scan(&tree, &ScanOptions::default());
    let mut rows: Vec<_> = found
        .expect("the scan runs")
        .content
        .findings
        .iter()
        .map(|finding| {
            let line = finding.place.line().expect("a line");
            let weak = finding.recommendation.contains("weak today");
            (line, finding.severity, weak)
        })
        .collect();
    rows.sort();
    rows
}

use Severity::{Critical, High};

/// A generator on line 3 and its size on line 4.
fn java(parameters: &str, generator: &str, call: &str) -> Vec<(u32, Severity, bool)> {
    let source = format!(
        "import java.security.KeyPairGenerator;\nclass A {{ void f({parameters}) throws Exception {{\n{generator}\n{call}\n}} }}\n"
    );
    scanned("A.java", &source)
}

fn generated(algorithm: &str, bits: u32) -> Vec<(u32, Severity, bool)> {
    let generator = format!("KeyPairGenerator g = KeyPairGenerator.getInstance(\"{algorithm}\");");
    java("", &generator, &format!("g.initialize({bits});"))
}

#[test]
fn a_small_rsa_dsa_or_dh_key_is_critical_where_its_size_is_stated() {
    for (algorithm, bits) in [("RSA", 1024), ("RSA", 2047), ("DSA", 1024), ("DH", 1024)] {
        assert_eq!(
            generated(algorithm, bits),
            [(3, High, false), (4, Critical, true)],
            "{algorithm} {bits}"
        );
    }
}

#[test]
fn a_large_key_an_elliptic_curve_and_a_symmetric_key_are_not() {
    for (algorithm, bits) in [("RSA", 2048), ("RSA", 3072), ("EC", 256)] {
        assert_eq!(
            generated(algorithm, bits),
            [(3, High, false), (4, High, false)],
            "{algorithm} {bits}"
        );
    }
    let aes = java(
        "",
        "javax.crypto.KeyGenerator k = javax.crypto.KeyGenerator.getInstance(\"AES\");",
        "k.init(128);",
    );
    assert!(aes.iter().all(|row| row.1 != Critical), "{aes:?}");
}

#[test]
fn a_size_that_is_not_joined_keeps_its_severity() {
    let found = java("KeyPairGenerator g", "", "g.initialize(1024);");
    assert_eq!(found, [(4, High, false)]);
}

#[test]
fn a_size_in_one_call_is_critical_once() {
    let found = scanned(
        "a.js",
        "const crypto = require(\"crypto\");\ncrypto.generateKeyPairSync(\"rsa\", { modulusLength: 1024 });\n",
    );
    assert_eq!(found, [(2, Critical, true), (2, High, false)]);
}

#[test]
fn a_small_key_terraform_generates_is_critical_and_a_curve_is_not() {
    let resource = |arguments: &str| {
        let source = format!("resource \"tls_private_key\" \"a\" {{\n{arguments}\n}}\n");
        scanned("main.tf", &source)
    };
    let small = resource("algorithm = \"RSA\"\nrsa_bits = 1024");
    assert!(
        small.iter().any(|row| row.1 == Critical && row.2),
        "{small:?}"
    );
    for arguments in ["algorithm = \"RSA\"", "algorithm = \"ECDSA\""] {
        let found = resource(arguments);
        assert!(found.iter().all(|row| row.1 == High), "{found:?}");
    }
}
