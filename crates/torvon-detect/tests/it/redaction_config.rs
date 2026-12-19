//! No password or key byte of a configuration file reaches any output. The
//! files are written at run time; their secrets are markers.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;

use support::{scan_with, stamp};
use tempfile::TempDir;
use torvon_cbom::to_cbom_json;
use torvon_detect::ScanOptions;

const PASSWORD_ONE: &str = "SECRETMARKERPASSWORDONE5a6b7c8d9e0f";
const PASSWORD_TWO: &str = "SECRETMARKERPASSWORDTWO1f2e3d4c5b6a";
const KEY_ONE: &str = "A1B2C3D4E5F60718293A4B5C6D7E8F90A1B2C3D4E5F60718293A4B5C6D7E8F90";
const KEY_TWO: &str = "0F1E2D3C4B5A69788796A5B4C3D2E1F00F1E2D3C4B5A69788796A5B4C3D2E1F0";
const MARKERS: [&str; 4] = [PASSWORD_ONE, PASSWORD_TWO, KEY_ONE, KEY_TWO];

fn leaks(haystack: &str, marker: &str) -> bool {
    marker
        .as_bytes()
        .windows(16)
        .any(|slice| haystack.as_bytes().windows(16).any(|part| part == slice))
}

fn tree() -> TempDir {
    let dir = TempDir::new().expect("a temporary directory");
    let settings = format!(
        "{{\n  \"Kestrel\": {{\n    \"Endpoints\": {{\n      \"Https\": {{\n        \"Url\": \"https://*:5001\",\n        \"Certificate\": {{\n          \"Path\": \"site.pfx\",\n          \"Password\": \"{PASSWORD_ONE}\"\n        }}\n      }}\n    }},\n    \"Certificates\": {{ \"Default\": {{ \"Path\": \"d.pfx\", \"Password\": \"{PASSWORD_TWO}\" }} }}\n  }}\n}}\n"
    );
    fs::write(dir.path().join("appsettings.json"), settings).expect("write");
    let web = format!(
        "<configuration>\n  <system.web>\n    <machineKey validationKey=\"{KEY_ONE}\" decryptionKey='{KEY_TWO}' validation=\"SHA1\" />\n  </system.web>\n</configuration>\n"
    );
    fs::write(dir.path().join("web.config"), web).expect("write");
    dir
}

#[test]
fn the_secrets_are_found_and_none_of_their_bytes_is_in_any_output() {
    let dir = tree();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    for rule in [
        "certificate-password-config-csharp",
        "machine-key-literal-config-csharp",
    ] {
        let found = outcome
            .content
            .findings
            .iter()
            .filter(|f| f.rule_id == rule)
            .count();
        assert!(found >= 1, "{rule} finds the planted secret");
    }
    let text = to_cbom_json(&outcome.content, &stamp()).expect("serialize");
    let summary = format!("{:?}", outcome.summary);
    for marker in MARKERS {
        assert!(!leaks(&text, marker), "the CBOM leaks {marker}");
        assert!(!leaks(&summary, marker), "the summary leaks {marker}");
    }
}

#[test]
fn a_finding_of_a_configuration_secret_names_the_kind_of_object_and_the_line_only() {
    let dir = tree();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    for finding in outcome.content.findings.iter().filter(|f| {
        f.rule_id == "certificate-password-config-csharp"
            || f.rule_id == "machine-key-literal-config-csharp"
    }) {
        let asset = &outcome.content.assets[finding.asset];
        assert_eq!(asset.key_size, None);
        assert!(matches!(
            asset.algorithm.as_str(),
            "certificate-password" | "machine-key"
        ));
        assert!(finding.place.line().is_some());
    }
}

#[test]
fn a_placeholder_and_an_empty_value_are_not_findings() {
    let dir = TempDir::new().expect("a temporary directory");
    let settings = "{ \"Kestrel\": { \"Certificates\": { \"Default\": { \"Path\": \"d.pfx\", \"Password\": \"$CREDENTIAL_PLACEHOLDER$\" } } } }\n";
    fs::write(dir.path().join("appsettings.json"), settings).expect("write");
    let web = "<configuration><system.web><machineKey validationKey=\"AutoGenerate,IsolateApps\" decryptionKey=\"\" /></system.web></configuration>\n";
    fs::write(dir.path().join("web.config"), web).expect("write");
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    for finding in &outcome.content.findings {
        assert!(
            finding.rule_id != "certificate-password-config-csharp"
                && finding.rule_id != "machine-key-literal-config-csharp",
            "{}",
            finding.rule_id
        );
    }
}
