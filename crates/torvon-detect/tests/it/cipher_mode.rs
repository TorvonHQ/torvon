//! The primitive and the mode of a cipher follow the name the source writes.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::LazyLock;

use torvon_cbom::{Mode, Primitive};
use torvon_detect::{Detector, ScanOptions, TreeSitterDetector};
use torvon_vfs::WalkLimits;

use crate::support;

/// Compiling the catalogue is slow in a debug build, so one detector serves every case.
static DETECTOR: LazyLock<TreeSitterDetector> = LazyLock::new(support::detector);

/// The primitives and modes the findings of `source` carry, through the whole assembly.
fn scanned(file: &str, source: &str) -> Vec<(String, Primitive, Option<Mode>)> {
    let root = tempfile::tempdir().expect("temporary tree");
    std::fs::write(root.path().join(file), source).expect("write source");
    let tree = support::open(root.path(), WalkLimits::default());
    let scanned = DETECTOR.scan(&tree, &ScanOptions::default());
    let content = scanned.expect("the scan runs").content;
    let mut found: Vec<_> = content
        .assets
        .into_iter()
        .map(|a| (a.algorithm, a.primitive, a.mode))
        .collect();
    found.sort();
    found.dedup();
    found
}

fn one(file: &str, source: &str, name: &str) -> (Primitive, Option<Mode>) {
    let found = scanned(file, source);
    let asset = found
        .iter()
        .find(|(algorithm, ..)| algorithm.eq_ignore_ascii_case(name));
    assert!(asset.is_some(), "{name} in {found:?}");
    let (_, primitive, mode) = asset.expect("checked above");
    (*primitive, *mode)
}

fn java(name: &str) -> (Primitive, Option<Mode>) {
    let source = format!(
        "import javax.crypto.Cipher;\nclass A {{ void f() throws Exception {{ Cipher.getInstance(\"{name}\"); }} }}\n"
    );
    one("A.java", &source, name)
}

use Mode::{Cbc, Ccm, Cfb, Ecb, Gcm, Other};
use Primitive::{Ae, BlockCipher, Hash, Kdf, Mac, Pke, StreamCipher};

#[test]
fn java_names_give_their_primitive_and_mode() {
    let cases = [
        ("RC4", StreamCipher, None),
        ("PBEWithSHA1AndRC4_40", StreamCipher, None),
        ("PBEWithSHA1AndRC4_128", StreamCipher, None),
        ("ChaCha20", StreamCipher, None),
        ("Salsa20", StreamCipher, None),
        ("XSalsa20", StreamCipher, None),
        ("ChaCha20-Poly1305", Ae, None),
        ("AES/GCM/NoPadding", Ae, Some(Gcm)),
        ("AES/CCM/NoPadding", Ae, Some(Ccm)),
        ("AES/OCB/NoPadding", Ae, Some(Other)),
        ("AES/EAX/NoPadding", Ae, Some(Other)),
        ("AES/CBC/PKCS5Padding", BlockCipher, Some(Cbc)),
        ("AES/ECB/PKCS5Padding", BlockCipher, Some(Ecb)),
        ("AES/CFB8/NoPadding", BlockCipher, Some(Cfb)),
        ("AES/XTS/NoPadding", BlockCipher, Some(Other)),
        ("AES", BlockCipher, None),
        ("RSA/ECB/OAEPPadding", Pke, None),
    ];
    for (name, primitive, mode) in cases {
        assert_eq!(java(name), (primitive, mode), "{name}");
    }
}

#[test]
fn csharp_authenticated_classes_are_ae() {
    for (class, name, mode) in [
        ("AesGcm", "AES-GCM", Some(Gcm)),
        ("AesCcm", "AES-CCM", Some(Ccm)),
        ("ChaCha20Poly1305", "ChaCha20-Poly1305", None),
    ] {
        let source = format!(
            "using System.Security.Cryptography;\nclass A {{ void F(byte[] k) {{ var c = new {class}(k); }} }}\n"
        );
        assert_eq!(one("A.cs", &source, name), (Ae, mode), "{class}");
    }
}

#[test]
fn script_and_web_crypto_names_give_their_primitive_and_mode() {
    for file in ["a.js", "a.ts"] {
        let cipher = |name: &str| {
            let source = format!(
                "const crypto = require(\"crypto\");\ncrypto.createCipheriv(\"{name}\", k, iv);\n"
            );
            one(file, &source, name)
        };
        assert_eq!(cipher("aes-256-gcm"), (Ae, Some(Gcm)));
        assert_eq!(cipher("aes-128-cbc"), (BlockCipher, Some(Cbc)));
        assert_eq!(cipher("chacha20-poly1305"), (Ae, None));
        assert_eq!(cipher("chacha20"), (StreamCipher, None));
        assert_eq!(cipher("rc4-40"), (StreamCipher, None));
        for (name, primitive, mode) in [
            ("AES-GCM", Ae, Some(Gcm)),
            ("AES-CBC", BlockCipher, Some(Cbc)),
            ("AES-CTR", BlockCipher, Some(Mode::Ctr)),
            ("SHA-384", Hash, None),
            ("HMAC", Mac, None),
            ("PBKDF2", Kdf, None),
            ("HKDF", Kdf, None),
        ] {
            let source = format!(
                "crypto.subtle.importKey(\"raw\", k, {{ name: \"{name}\" }}, false, []);\n"
            );
            assert_eq!(one(file, &source, name), (primitive, mode), "{name}");
        }
    }
}

/// The primitive of the asset whose finding names `class` as written.
fn primitive_of(source: &str, class: &str) -> Primitive {
    let root = tempfile::tempdir().expect("temporary tree");
    std::fs::write(root.path().join("A.java"), source).expect("write source");
    let tree = support::open(root.path(), WalkLimits::default());
    let found = DETECTOR.scan(&tree, &ScanOptions::default());
    let content = found.expect("the scan runs").content;
    let finding = content
        .findings
        .iter()
        .find(|f| f.name_as_written.as_deref().unwrap_or_default() == class)
        .or_else(|| content.findings.first())
        .expect("a finding");
    content.assets[finding.asset].primitive
}

#[test]
fn bouncy_castle_classes_give_their_primitive() {
    let classes = [
        ("RC4Engine", StreamCipher),
        ("ChaChaEngine", StreamCipher),
        ("ChaCha7539Engine", StreamCipher),
        ("XChaCha20Engine", StreamCipher),
        ("Salsa20Engine", StreamCipher),
        ("XSalsa20Engine", StreamCipher),
        ("GCMBlockCipher", Ae),
        ("CCMBlockCipher", Ae),
        ("EAXBlockCipher", Ae),
        ("OCBBlockCipher", Ae),
        ("GCMSIVBlockCipher", Ae),
        ("ChaCha20Poly1305", Ae),
        ("XChaCha20Poly1305", Ae),
        ("AESEngine", BlockCipher),
    ];
    for (class, primitive) in classes {
        let source = format!(
            "import org.bouncycastle.crypto.engines.{class};\nclass A {{ void f() {{ new {class}(); }} }}\n"
        );
        assert_eq!(primitive_of(&source, class), primitive, "{class}");
    }
}
