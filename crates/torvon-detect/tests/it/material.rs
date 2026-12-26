//! A class that holds parameters or key material is not an algorithm, and no value of it is
//! ever written.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::LazyLock;

use torvon_cbom::{to_cbom_json, AssetKind, CbomContent, Family, MaterialType, Pqc, Severity};
use torvon_detect::{Detector, ScanOptions, TreeSitterDetector};
use torvon_vfs::WalkLimits;

use crate::support;

static DETECTOR: LazyLock<TreeSitterDetector> = LazyLock::new(support::detector);

fn scanned(file: &str, source: &str) -> CbomContent {
    let root = tempfile::tempdir().expect("temporary tree");
    std::fs::write(root.path().join(file), source).expect("write source");
    let tree = support::open(root.path(), WalkLimits::default());
    let found = DETECTOR.scan(&tree, &ScanOptions::default());
    found.expect("the scan runs").content
}

fn java(body: &str) -> CbomContent {
    let source = format!(
        "import javax.crypto.spec.*;\nimport java.security.spec.*;\nimport org.bouncycastle.crypto.params.KeyParameter;\nclass A {{ void f(byte[] iv, char[] pw, java.math.BigInteger n) throws Exception {{\n{body}\n}} }}\n"
    );
    scanned("A.java", &source)
}

/// Kind, name, material type and written name of the only finding.
type One = (AssetKind, String, Option<MaterialType>, Option<String>);

fn one(content: &CbomContent) -> One {
    let finding = &content.findings[0];
    assert_eq!(content.findings.len(), 1, "{:?}", content.assets);
    let asset = &content.assets[finding.asset];
    (
        asset.kind,
        asset.algorithm.clone(),
        asset.material_type,
        finding.name_as_written.clone(),
    )
}

use MaterialType::{InitializationVector, Nonce, Other, Password, SecretKey};

#[test]
fn every_parameter_and_key_class_is_material_named_by_what_it_holds() {
    let cases = [
        (
            "IvParameterSpec",
            "initialization-vector",
            InitializationVector,
        ),
        (
            "GCMParameterSpec",
            "initialization-vector",
            InitializationVector,
        ),
        ("ChaCha20ParameterSpec", "nonce", Nonce),
        ("PBEKeySpec", "password", Password),
        ("KeyParameter", "secret-key", SecretKey),
        ("PSSParameterSpec", "pss-parameters", Other),
        ("OAEPParameterSpec", "oaep-parameters", Other),
        ("MGF1ParameterSpec", "mgf1-parameters", Other),
        ("PBEParameterSpec", "pbe-parameters", Other),
        ("RC2ParameterSpec", "rc2-parameters", Other),
        ("RC5ParameterSpec", "rc5-parameters", Other),
    ];
    for (class, name, kind) in cases {
        let found = one(&java(&format!("new {class}(iv);")));
        let expected = (
            AssetKind::Material,
            name.to_string(),
            Some(kind),
            Some(class.to_string()),
        );
        assert_eq!(found, expected, "{class}");
    }
}

#[test]
fn a_key_specification_is_its_algorithm() {
    for (class, name) in [
        ("DESKeySpec", "DES"),
        ("DESedeKeySpec", "3DES"),
        ("RSAPublicKeySpec", "RSA"),
        ("DSAPrivateKeySpec", "DSA"),
        ("DHPublicKeySpec", "DH"),
        ("ECPublicKeySpec", "EC"),
    ] {
        let found = one(&java(&format!("new {class}(n, n);")));
        let expected = (
            AssetKind::Algorithm,
            name.to_string(),
            None,
            Some(class.to_string()),
        );
        assert_eq!(found, expected, "{class}");
    }
    let content = java("new RSAPublicKeySpec(n, n);");
    assert_eq!(content.findings[0].pqc, Pqc::Vulnerable);
    assert_eq!(content.findings[0].family, Some(Family::Rsa));
}

#[test]
fn a_hardcoded_parameter_is_material_and_stays_high() {
    let cases = [
        java("new DHParameterSpec(n, n, 2048);"),
        scanned("a.js", "const crypto = require(\"crypto\");\ncrypto.generateKeyPairSync(\"x-vendor\", { publicExponent: 3 });\n"),
    ];
    for content in cases {
        let finding = content
            .findings
            .iter()
            .find(|f| f.rule_id.starts_with("hardcoded-algorithm-parameter"))
            .expect("a parameter finding");
        let asset = &content.assets[finding.asset];
        assert_eq!(asset.kind, AssetKind::Material);
        assert_eq!(asset.material_type, Some(Other));
        assert_eq!(asset.algorithm, "algorithm-parameter");
        assert_eq!(finding.severity, Severity::High);
    }
}

#[test]
fn no_value_of_a_password_or_an_iv_is_written() {
    let content = java(
        "new PBEKeySpec(\"FAKE-SECRET-DO-NOT-USE\".toCharArray());\nnew IvParameterSpec(\"FAKE-IV-DO-NOT-USE\".getBytes());",
    );
    let stamp = support::stamp();
    let text = to_cbom_json(&content, &stamp).expect("write");
    assert!(!text.contains("DO-NOT-USE"), "{text}");
}
