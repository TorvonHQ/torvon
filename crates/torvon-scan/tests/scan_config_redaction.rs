//! No password or key byte of a configuration file reaches any report format, stdout or stderr,
//! with or without `--verbose`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod report_support;
mod torvon_command;

use std::fs;

use report_support::{scan_to_dir, written, ALL_FILES, ALL_FORMATS};
use tempfile::TempDir;

const PASSWORD: &str = "SECRETMARKERCONFIGPASSWORD8d1e5a7c3b9f";
const KEY: &str = "C0FFEE11D00D22BEEF33CAFE44F00D55C0FFEE11D00D22BEEF33CAFE44F00D55";
const MARKERS: [&str; 2] = [PASSWORD, KEY];

/// True when any 16-byte slice of `marker` appears in `haystack`.
fn leaks(haystack: &[u8], marker: &str) -> bool {
    marker
        .as_bytes()
        .windows(16)
        .any(|slice| haystack.windows(16).any(|part| part == slice))
}

/// A tree whose only secrets are the markers: a certificate password in `appsettings.json` and
/// a `machineKey` key in a `Web.config` named as Visual Studio names it.
fn tree() -> TempDir {
    let dir = TempDir::new().expect("temp dir");
    let settings = format!(
        "{{ \"Kestrel\": {{ \"Certificates\": {{ \"Default\": {{ \"Path\": \"d.pfx\", \"Password\": \"{PASSWORD}\" }} }} }} }}\n"
    );
    fs::write(dir.path().join("appsettings.json"), settings).expect("write");
    let web = format!(
        "<configuration>\n  <system.web>\n    <machineKey validationKey=\"{KEY}\" validation=\"SHA1\" />\n  </system.web>\n</configuration>\n"
    );
    fs::write(dir.path().join("Web.config"), web).expect("write");
    dir
}

fn assert_nothing_leaks(extra: &[&str]) {
    let dir = tree();
    let (out, output) = scan_to_dir(dir.path(), ALL_FORMATS, extra);
    assert_eq!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("(config 2)"),
        "both files are read: {stderr}"
    );
    let mut outputs = vec![
        ("stdout".to_string(), output.stdout.clone()),
        ("stderr".to_string(), output.stderr.clone()),
    ];
    for name in ALL_FILES {
        outputs.push((name.to_string(), written(&out, name).into_bytes()));
    }
    for (name, content) in outputs {
        for marker in MARKERS {
            assert!(!leaks(&content, marker), "{name} {extra:?} leaks {marker}");
        }
    }
}

#[test]
fn no_configuration_secret_reaches_any_format_or_stream() {
    assert_nothing_leaks(&[]);
}

#[test]
fn no_configuration_secret_reaches_the_verbose_stage_lines() {
    assert_nothing_leaks(&["--verbose"]);
}

#[test]
fn the_secrets_are_found_so_the_check_is_not_vacuous() {
    let dir = tree();
    let (out, _) = scan_to_dir(dir.path(), ALL_FORMATS, &[]);
    let findings = written(&out, "torvon.findings.json");
    for rule in [
        "certificate-password-config-csharp",
        "machine-key-literal-config-csharp",
    ] {
        assert!(findings.contains(rule), "{rule} fires");
    }
}
