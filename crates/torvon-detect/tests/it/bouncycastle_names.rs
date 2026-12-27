//! A Bouncy Castle class is named after its algorithm and the class stays on the finding.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::LazyLock;

use torvon_cbom::{CbomContent, Family, Mode, Pqc, Primitive, Severity};
use torvon_detect::{Detector, ScanOptions, TreeSitterDetector};
use torvon_vfs::WalkLimits;

use crate::support;

static DETECTOR: LazyLock<TreeSitterDetector> = LazyLock::new(support::detector);

fn scanned(body: &str) -> CbomContent {
    let root = tempfile::tempdir().expect("temporary tree");
    let source = format!(
        "import org.bouncycastle.crypto.*;\nimport javax.crypto.Cipher;\nclass A {{ void f(Digest digest) throws Exception {{\n{body}\n}} }}\n"
    );
    std::fs::write(root.path().join("A.java"), source).expect("write source");
    let tree = support::open(root.path(), WalkLimits::default());
    let found = DETECTOR.scan(&tree, &ScanOptions::default());
    torvon_cbom::normalize(&found.expect("the scan runs").content)
}

/// Name, primitive, mode and written name of the asset of each finding, sorted.
type Row = (String, Primitive, Option<Mode>, Option<String>);

fn rows(body: &str) -> Vec<Row> {
    let content = scanned(body);
    let mut rows: Vec<Row> = content
        .findings
        .iter()
        .map(|finding| {
            let asset = &content.assets[finding.asset];
            (
                asset.algorithm.clone(),
                asset.primitive,
                asset.mode,
                finding.name_as_written.clone(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn row(name: &str, primitive: Primitive, mode: Option<Mode>, written: &str) -> Row {
    let written = (!written.is_empty()).then(|| written.to_string());
    (name.to_string(), primitive, mode, written)
}

use Primitive::{Ae, BlockCipher, Hash, Signature};

#[test]
fn an_engine_and_the_jca_name_are_one_asset() {
    let content = scanned("new AESEngine();\nCipher.getInstance(\"AES\");");
    assert_eq!(content.assets.len(), 1);
    assert_eq!(content.assets[0].algorithm, "AES");
    assert_eq!(content.assets[0].primitive, BlockCipher);
}

#[test]
fn a_class_is_named_after_what_it_proves() {
    let cases = [
        ("new SHA1Digest();", row("SHA-1", Hash, None, "SHA1Digest")),
        (
            "new SHA1InterleaveDigest();",
            row("SHA-1-Interleave", Hash, None, "SHA1InterleaveDigest"),
        ),
        (
            "new TnepresEngine();",
            row("Tnepres", BlockCipher, None, "TnepresEngine"),
        ),
        (
            "new SICBlockCipher(null);",
            row("CTR", BlockCipher, Some(Mode::Ctr), "SICBlockCipher"),
        ),
        (
            "new GCMSIVBlockCipher();",
            row("GCM-SIV", Ae, Some(Mode::Other), "GCMSIVBlockCipher"),
        ),
        (
            "new PaddedBufferedBlockCipher(null);",
            row(
                "unspecified",
                BlockCipher,
                None,
                "PaddedBufferedBlockCipher",
            ),
        ),
    ];
    for (body, expected) in cases {
        assert_eq!(rows(body), [expected], "{body}");
    }
}

#[test]
fn a_mode_wrapper_is_its_mode_and_the_cipher_is_its_own_asset() {
    assert_eq!(
        rows("new GCMBlockCipher(new AESEngine());"),
        [
            row("AES", BlockCipher, None, "AESEngine"),
            row("GCM", Ae, Some(Mode::Gcm), "GCMBlockCipher"),
        ]
    );
}

#[test]
fn a_wrapper_of_several_signers_names_none() {
    let found = rows("new DSADigestSigner(new ECDSASigner(), digest);");
    assert_eq!(
        found,
        [
            row("ECDSA", Signature, None, "ECDSASigner"),
            row("unspecified", Signature, None, "DSADigestSigner"),
        ]
    );
}

#[test]
fn classification_does_not_change_with_the_name() {
    let content = scanned("new RSAEngine();\nnew PSSSigner(null, null, 0);");
    let mut names: Vec<_> = content
        .assets
        .iter()
        .map(|a| a.algorithm.as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["PSS", "RSA"]);
    let rsa = content
        .findings
        .iter()
        .find(|f| content.assets[f.asset].algorithm == "RSA")
        .expect("the RSA finding");
    assert_eq!(rsa.pqc, Pqc::Vulnerable);
    assert_eq!(rsa.family, Some(Family::Rsa));
    assert_eq!(rsa.severity, Severity::High);
}
