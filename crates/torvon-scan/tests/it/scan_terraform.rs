//! `scan repo` on Terraform: nothing from a file reaches an output, and the outputs are stable.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fmt::Write;
use std::fs;

use tempfile::TempDir;

use crate::report_support::{scan, scan_to_dir, text, written, ALL_FILES, ALL_FORMATS};
use crate::torvon_command::torvon;

/// Present in every name, expression and literal the file makes up.
const MARKER: &str = "SECRETMARKERTERRAFORM";

/// A made-up key body: no real key, and no run of it is found elsewhere.
const KEY_BODY: &str = "TWFkZXVwUVo3eEsydk45cEw0bUI4d1IxdFk2Y0gzZEo1Zkcw";

const WINDOW: usize = 16;

fn tree() -> TempDir {
    let dir = TempDir::new().expect("temp dir");
    let file = format!(
        r#"variable "{MARKER}var" {{}}
resource "aws_kms_key" "{MARKER}label" {{
  customer_master_key_spec = var.{MARKER}var
}}
resource "aws_kms_key" "b" {{
  customer_master_key_spec = "{MARKER}literal"
}}
resource "aws_kms_key" "c" {{
  customer_master_key_spec = "x-${{var.{MARKER}interpolated}}"
}}
resource "aws_acm_certificate" "d" {{
  key_algorithm = upper("{MARKER}call")
}}
resource "tls_private_key" "e" {{
  algorithm = "RSA"
  rsa_bits  = var.{MARKER}bits
}}
resource "aws_lb_listener" "f" {{
  protocol   = "HTTPS"
}}
resource "aws_lb_listener" "g" {{
  protocol   = var.{MARKER}protocol
  ssl_policy = "ELBSecurityPolicy-{MARKER}"
}}
resource "aws_lb_listener" "h" {{
  protocol   = "TLS"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-2-Res-PQ-2025-09"
}}
locals {{
  key = <<EOF
-----BEGIN RSA PRIVATE KEY-----
{KEY_BODY}
-----END RSA PRIVATE KEY-----
EOF
}}
"#
    );
    fs::write(dir.path().join("main.tf"), file).expect("write");
    dir
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (chunks, _) = bytes.as_chunks::<3>();
    chunks
        .iter()
        .flat_map(|&[a, b, c]| {
            let n = u32::from_be_bytes([0, a, b, c]);
            [18, 12, 6, 0].map(|shift| char::from(ALPHABET[(n >> shift) as usize & 63]))
        })
        .collect()
}

/// Every format, stdout and stderr of one scan of the tree.
fn outputs(extra: &[&str]) -> Vec<(String, String)> {
    let dir = tree();
    let (out, output) = scan_to_dir(dir.path(), ALL_FORMATS, extra);
    assert_eq!(output.status.code(), Some(0));
    let mut found: Vec<(String, String)> = ALL_FILES
        .iter()
        .map(|name| ((*name).to_string(), written(&out, name)))
        .collect();
    for (name, bytes) in [("stdout", &output.stdout), ("stderr", &output.stderr)] {
        found.push((
            name.to_string(),
            String::from_utf8_lossy(bytes).into_owned(),
        ));
    }
    found
}

#[test]
fn no_name_expression_or_key_byte_reaches_any_output() {
    let found = outputs(&["--verbose", "--sarif-inventory"]);
    let json = &found[1].1;
    for rule in [
        "hardcoded-private-key-terraform",
        "unresolved-value-terraform",
        "tls-private-key-terraform",
        "tls-policy-classical-only-terraform",
        "tls-policy-hybrid-mlkem-terraform",
    ] {
        assert!(
            json.contains(rule),
            "{rule} fires, so the check means something"
        );
    }
    let windows: Vec<String> = KEY_BODY
        .as_bytes()
        .windows(WINDOW)
        .flat_map(|w| [String::from_utf8_lossy(w).into_owned(), hex(w), base64(w)])
        .collect();
    for (name, content) in &found {
        assert!(!content.contains(MARKER), "{name} holds source text");
        for window in &windows {
            assert!(!content.contains(window.as_str()), "{name} holds key bytes");
        }
    }
}

#[test]
fn two_runs_write_the_same_bytes() {
    let dir = tree();
    let (first, _) = scan_to_dir(dir.path(), ALL_FORMATS, &[]);
    let (second, _) = scan_to_dir(dir.path(), ALL_FORMATS, &[]);
    for name in ALL_FILES {
        assert_eq!(written(&first, name), written(&second, name), "{name}");
    }
}

#[test]
fn another_language_filter_reads_no_terraform_file() {
    let dir = tree();
    let (out, _) = scan_to_dir(dir.path(), "json", &["--lang", "java"]);
    assert!(!written(&out, "torvon.findings.json").contains("main.tf"));
}

#[test]
fn a_valid_file_passes_strict_and_its_cbom_validates() {
    let dir = tree();
    let out = TempDir::new().expect("temp dir");
    let target = out.path().join("report");
    let output = scan(&[text(dir.path()), "--strict", "--out", text(&target)]);
    assert_eq!(output.status.code(), Some(0));
    torvon()
        .args(["validate", text(&target.join("torvon.cbom.json"))])
        .assert()
        .success();
}
