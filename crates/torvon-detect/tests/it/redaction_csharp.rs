//! No key, certificate or password byte of a C# file reaches any output. The file is
//! written at run time; its bodies are placeholders with a marker.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;

use support::{scan_with, stamp};
use tempfile::TempDir;
use torvon_cbom::{to_cbom_json, AssetKind};
use torvon_detect::ScanOptions;

const KEY_MARKER: &str = "SECRETMARKERINKEYBODY0a1b2c3d4e5f";
const CERT_MARKER: &str = "SECRETMARKERINCERTBODY6f5e4d3c2b1a";
const PASSWORD_MARKER: &str = "SECRETMARKERINPASSWORD9a8b7c6d5e4f";
const COMMENT_MARKER: &str = "SECRETMARKERINCOMMENT1f2e3d4c5b6a";

fn leaks(haystack: &str, marker: &str) -> bool {
    marker
        .as_bytes()
        .windows(16)
        .any(|slice| haystack.as_bytes().windows(16).any(|part| part == slice))
}

fn tree() -> TempDir {
    let dir = TempDir::new().expect("a temporary directory");
    let source = format!(
        "using System.Security.Cryptography.X509Certificates;\n\
         class Secrets {{\n\
         const string Plain = \"-----BEGIN PRIVATE KEY-----\\n{KEY_MARKER}AAAA\\n-----END PRIVATE KEY-----\";\n\
         const string Verbatim = @\"-----BEGIN RSA PRIVATE KEY-----\n{KEY_MARKER}BBBB\n-----END RSA PRIVATE KEY-----\";\n\
         const string Raw = \"\"\"\n-----BEGIN EC PRIVATE KEY-----\n{KEY_MARKER}CCCC\n-----END EC PRIVATE KEY-----\n\"\"\";\n\
         const string Cert = \"-----BEGIN CERTIFICATE-----\\n{CERT_MARKER}AAAA\\n-----END CERTIFICATE-----\";\n\
         // -----BEGIN PRIVATE KEY-----\n// {COMMENT_MARKER}AAAA\n\
         X509Certificate2 Load() => new X509Certificate2(\"server.pfx\", \"{PASSWORD_MARKER}\");\n\
         }}\n"
    );
    fs::write(dir.path().join("Secrets.cs"), source).expect("write");
    dir
}

#[test]
fn the_secrets_are_found_and_none_of_their_bytes_is_in_the_cbom() {
    let dir = tree();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    let count = |kind| {
        outcome
            .content
            .assets
            .iter()
            .filter(|asset| asset.kind == kind)
            .count()
    };
    assert!(count(AssetKind::Key) >= 1, "a private key header is found");
    assert!(
        count(AssetKind::Certificate) >= 1,
        "a certificate header is found"
    );
    assert!(
        outcome
            .content
            .findings
            .iter()
            .any(|f| f.rule_id == "certificate-password-literal-csharp"),
        "the certificate password is found"
    );
    let text = to_cbom_json(&outcome.content, &stamp()).expect("serialize");
    let summary = format!("{:?}", outcome.summary);
    for marker in [KEY_MARKER, CERT_MARKER, PASSWORD_MARKER, COMMENT_MARKER] {
        assert!(!leaks(&text, marker), "the CBOM leaks {marker}");
        assert!(!leaks(&summary, marker), "the summary leaks {marker}");
    }
}

#[test]
fn a_finding_of_a_secret_rule_names_the_kind_of_object_and_the_line_only() {
    let dir = tree();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    for finding in outcome.content.findings.iter().filter(|f| {
        f.rule_id.starts_with("hardcoded-private-key")
            || f.rule_id.starts_with("hardcoded-certificate")
    }) {
        let asset = &outcome.content.assets[finding.asset];
        assert_eq!(asset.key_size, None);
        assert!(matches!(
            asset.algorithm.as_str(),
            "private-key" | "certificate"
        ));
        assert!(finding.place.line().is_some());
    }
}
