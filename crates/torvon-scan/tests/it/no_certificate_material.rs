//! No output of `scan endpoint`, the `-v` lines included, holds certificate or key bytes, or raw
//! server text (FR-014; FR-028 of spec 010).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::fmt::Write;

use torvon_command::torvon;
use torvon_net::test_server::{start, Identity, Options};

const WINDOW: usize = 24;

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

/// Fails if `output` holds any window of `der`, raw, in hexadecimal or in base64. Windows of
/// plain text are not compared raw: names are reported on purpose.
fn assert_holds_nothing_of(output: &[u8], der: &[u8]) {
    let text = String::from_utf8_lossy(output).to_ascii_lowercase();
    let exact = String::from_utf8_lossy(output);
    for window in der.windows(WINDOW) {
        assert!(!text.contains(&hex(window)), "hexadecimal bytes");
        assert!(!exact.contains(&base64(window)), "base64 bytes");
        if window.iter().any(|b| !b.is_ascii()) {
            assert!(!output.windows(WINDOW).any(|w| w == window), "raw bytes");
        }
    }
}

#[test]
fn no_format_holds_certificate_bytes_or_raw_server_text() {
    for identity in [
        Identity::SelfSigned,
        Identity::SignedByTestCa,
        Identity::MlDsaWhenOffered,
    ] {
        let server = start(Options {
            identity,
            ..Options::default()
        });
        let target = format!("localhost:{}", server.port);
        for format in ["cbom", "json", "text"] {
            let output = torvon()
                .args(["scan", "endpoint", &target, "--format", format, "-v"])
                .output()
                .expect("run torvon");
            let out = String::from_utf8(output.stdout.clone()).expect("UTF-8");
            assert!(
                out.contains("CN="),
                "{format}: the chain is reported: {out}"
            );
            if format == "cbom" {
                let verdict = torvon_cbom::validate_cbom(&output.stdout);
                assert_eq!(verdict, torvon_cbom::Verdict::Valid);
            }
            for bytes in [&output.stdout, &output.stderr] {
                assert!(!String::from_utf8_lossy(bytes).contains("-----BEGIN"));
                for der in &server.certificates {
                    assert_holds_nothing_of(bytes, der);
                }
            }
            assert!(
                !out.contains('\u{1b}') && !out.contains("\\u001b"),
                "{format}"
            );
        }
    }
}
