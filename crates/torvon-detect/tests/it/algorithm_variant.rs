//! The track, status and primitive that the algorithm name decides, per call: Node and Web
//! Crypto (R1), JWE key management (R5) and post-quantum use (R3).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::OnceLock;

use torvon_cbom::{Family, Pqc};
use torvon_detect::{Limits, TreeSitterDetector};
use torvon_rules::{builtin_rules, Status, Track};

fn detector() -> TreeSitterDetector {
    let set = builtin_rules().expect("the catalogue loads");
    TreeSitterDetector::new(&set).expect("the rules compile")
}

/// What a finding says about one call: rule, algorithm, track, status and primitive.
type Said = (String, String, Option<Track>, Option<Status>, &'static str);

/// One detector for every case below: building one compiles the whole catalogue.
fn shared() -> &'static TreeSitterDetector {
    static DETECTOR: OnceLock<TreeSitterDetector> = OnceLock::new();
    DETECTOR.get_or_init(detector)
}

fn said(name: &str, source: &str) -> Vec<Said> {
    let found = shared()
        .analyze_bytes(name, source.as_bytes(), &Limits::default())
        .expect("analyzed");
    found
        .findings
        .iter()
        .map(|f| {
            let primitive = f.primitive.map_or("-", |p| p.as_str());
            (
                f.rule.id.clone(),
                f.algorithm.clone(),
                f.track,
                f.status,
                primitive,
            )
        })
        .collect()
}

fn values(
    rule: &str,
    algorithm: &str,
    track: Option<Track>,
    status: Option<Status>,
    primitive: &'static str,
) -> Said {
    (
        rule.to_string(),
        algorithm.to_string(),
        track,
        status,
        primitive,
    )
}

const A: Option<Track> = Some(Track::A);
const B: Option<Track> = Some(Track::B);
const COLLECTABLE: Option<Status> = Some(Status::Collectable);
const KEY_PAIR: &str = "key-pair-generator-quantum-vulnerable-ts";
const WEBCRYPTO: &str = "webcrypto-key-quantum-vulnerable-ts";

#[test]
fn a_node_key_type_decides_track_status_and_primitive() {
    let cases = [
        (
            "\"rsa-pss\", { modulusLength: 2048 }",
            "rsa-pss",
            B,
            None,
            "signature",
        ),
        ("\"ed25519\"", "ed25519", B, None, "signature"),
        (
            "\"dsa\", { modulusLength: 2048 }",
            "dsa",
            B,
            None,
            "signature",
        ),
        ("\"x25519\"", "x25519", A, COLLECTABLE, "key-agree"),
        (
            "\"dh\", { primeLength: 2048 }",
            "dh",
            A,
            COLLECTABLE,
            "key-agree",
        ),
        (
            "\"rsa\", { modulusLength: 2048 }",
            "rsa",
            None,
            None,
            "unknown",
        ),
        (
            "\"ec\", { namedCurve: \"sec\" }",
            "ec",
            None,
            None,
            "unknown",
        ),
    ];
    for (arguments, algorithm, track, status, primitive) in cases {
        let source = format!(
            "import {{ generateKeyPairSync }} from \"node:crypto\";\ngenerateKeyPairSync({arguments});\n"
        );
        let found = said("a.ts", &source);
        let expected = values(KEY_PAIR, algorithm, track, status, primitive);
        assert!(found.contains(&expected), "{arguments}: {found:?}");
    }
}

#[test]
fn create_ecdh_is_one_key_agreement() {
    let source =
        "import crypto from \"node:crypto\";\nconst ecdh = crypto.createECDH(\"secp256k1\");\n";
    let found = said("a.ts", source);
    let expected = values(
        "ecdh-key-agreement-ts",
        "secp256k1",
        A,
        COLLECTABLE,
        "key-agree",
    );
    assert_eq!(found, [expected]);
}

#[test]
fn an_ecdsa_key_keeps_its_curve_as_a_second_finding() {
    let source = "await crypto.subtle.generateKey({ name: \"ECDSA\", namedCurve: \"P-256\" }, true, [\"sign\"]);\n";
    let found = said("a.ts", source);
    assert!(
        found.contains(&values(WEBCRYPTO, "ECDSA", B, None, "signature")),
        "{found:?}"
    );
    let curve = values("elliptic-curve-ts", "P-256", None, None, "unknown");
    assert!(found.contains(&curve), "{found:?}");
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn a_web_crypto_name_decides_track_status_and_primitive() {
    let cases = [
        ("generateKey({ name: \"RSA-OAEP\", modulusLength: 2048, publicExponent: e, hash: \"SHA-256\" }, true, use)", "RSA-OAEP", A, COLLECTABLE, "pke"),
        ("importKey(\"spki\", data, { name: \"RSA-OAEP\", hash: \"SHA-256\" }, true, use)", "RSA-OAEP", A, COLLECTABLE, "pke"),
        ("encrypt({ name: \"RSA-OAEP\" }, key, data)", "RSA-OAEP", A, COLLECTABLE, "pke"),
        ("generateKey({ name: \"RSASSA-PKCS1-v1_5\", modulusLength: 2048, publicExponent: e, hash: \"SHA-256\" }, true, use)", "RSASSA-PKCS1-v1_5", B, None, "signature"),
        ("sign({ name: \"RSA-PSS\", saltLength: 32 }, key, data)", "RSA-PSS", B, None, "signature"),
        ("generateKey({ name: \"ECDH\", namedCurve: curve }, true, use)", "ECDH", A, COLLECTABLE, "key-agree"),
        ("generateKey({ name: \"Ed25519\" }, true, use)", "Ed25519", B, None, "signature"),
        ("generateKey({ name: \"X25519\" }, true, use)", "X25519", A, COLLECTABLE, "key-agree"),
        ("generateKey({ name: \"Ed448\" }, true, use)", "Ed448", B, None, "signature"),
        ("generateKey({ name: \"X448\" }, true, use)", "X448", A, COLLECTABLE, "key-agree"),
        ("sign({ name: \"ECDSA\", hash: \"SHA-256\" }, key, data)", "ECDSA", B, None, "signature"),
        ("deriveBits({ name: \"ECDH\", public: pub }, key, 256)", "ECDH", A, COLLECTABLE, "key-agree"),
        ("deriveBits({ name: \"ECDH\", public }, key, 256)", "ECDH", A, COLLECTABLE, "key-agree"),
        ("generateKey(\"Ed25519\", true, use)", "Ed25519", B, None, "signature"),
        ("importKey(\"raw\", data, \"X25519\", true, use)", "X25519", A, COLLECTABLE, "key-agree"),
    ];
    for (call, algorithm, track, status, primitive) in cases {
        let source = format!("await crypto.subtle.{call};\n");
        let found = said("a.ts", &source);
        let expected = values(WEBCRYPTO, algorithm, track, status, primitive);
        let same: Vec<_> = found.iter().filter(|f| f.0 == WEBCRYPTO).collect();
        assert_eq!(same, [&expected], "{call}");
    }
}

#[test]
fn an_algorithm_object_in_a_constant_is_found_once() {
    let source = "const HASH = \"SHA-256\";\n\
                  const params = { name: \"ECDH\", public: peer };\n\
                  const oaep = { name: \"RSA-OAEP\", hash: HASH };\n\
                  await crypto.subtle.deriveBits(params, key, 256);\n";
    let found = said("a.ts", source);
    let webcrypto: Vec<_> = found.iter().filter(|f| f.0 == WEBCRYPTO).collect();
    assert_eq!(
        webcrypto,
        [
            &values(WEBCRYPTO, "ECDH", A, COLLECTABLE, "key-agree"),
            &values(WEBCRYPTO, "RSA-OAEP", A, COLLECTABLE, "pke"),
        ]
    );
}

#[test]
fn every_subtle_object_gives_the_same_finding() {
    let call = "generateKey({ name: \"ECDSA\", namedCurve: \"P-384\" }, true, use);\n";
    for receiver in [
        "crypto.subtle",
        "globalThis.crypto.subtle",
        "window.crypto.subtle",
        "self.crypto.subtle",
        "webcrypto.subtle",
    ] {
        let source =
            format!("import {{ webcrypto }} from \"node:crypto\";\nawait {receiver}.{call}");
        let found = said("a.ts", &source);
        let expected = values(WEBCRYPTO, "ECDSA", B, None, "signature");
        assert!(found.contains(&expected), "{receiver}: {found:?}");
    }
}

#[test]
fn rsa_encryption_is_collectable_and_a_private_key_operation_is_not() {
    let source = "import crypto from \"node:crypto\";\n\
                  crypto.publicEncrypt(key, data);\n\
                  crypto.privateEncrypt(key, data);\n";
    let found = said("a.ts", source);
    assert_eq!(
        found,
        [
            values("cipher-rsa-ts", "RSA", A, COLLECTABLE, "pke"),
            values("rsa-private-key-operation-ts", "RSA", A, None, "pke"),
        ]
    );
}

#[test]
fn a_web_crypto_key_with_its_size_is_found_once_with_the_size() {
    let source = "await crypto.subtle.generateKey({ name: \"RSA-PSS\", modulusLength: 3072, hash: \"SHA-256\" }, true, use);\n\
                  await crypto.subtle.generateKey({ modulusLength: 4096, name: \"RSA-OAEP\" }, true, use);\n";
    let found = shared()
        .analyze_bytes("a.ts", source.as_bytes(), &Limits::default())
        .expect("analyzed");
    let sizes: Vec<_> = found
        .findings
        .iter()
        .filter(|f| f.rule.id == WEBCRYPTO)
        .map(|f| (f.algorithm.as_str(), f.key_size))
        .collect();
    assert_eq!(sizes, [("RSA-PSS", Some(3072)), ("RSA-OAEP", Some(4096))]);
}

const JWE: &str = "jwe-key-management-ts";

/// Algorithm and family of every JWE finding in `source`, with the values `said` gives.
fn jwe(source: &str) -> Vec<(Said, Option<Family>)> {
    let found = shared()
        .analyze_bytes("a.ts", source.as_bytes(), &Limits::default())
        .expect("analyzed");
    let said = said("a.ts", source);
    found
        .findings
        .iter()
        .zip(said)
        .filter(|(f, _)| f.rule.id == JWE)
        .map(|(f, said)| (said, f.family))
        .collect()
}

#[test]
fn a_jwe_key_management_name_is_collectable_key_establishment() {
    let rsa = |name: &str| (values(JWE, name, A, COLLECTABLE, "pke"), Some(Family::Rsa));
    let ecdh = |name: &str| {
        (
            values(JWE, name, A, COLLECTABLE, "key-agree"),
            Some(Family::EllipticCurve),
        )
    };
    let cases = [
        ("import { CompactEncrypt } from \"jose\";\nnew CompactEncrypt(data).setProtectedHeader({ alg: \"RSA-OAEP-256\", enc: \"A256GCM\" });\n", rsa("RSA-OAEP-256")),
        ("import { EncryptJWT } from \"jose\";\nnew EncryptJWT({}).setProtectedHeader({ alg: \"ECDH-ES+A256KW\", enc: \"A256GCM\" });\n", ecdh("ECDH-ES+A256KW")),
        ("import * as jose from \"jose\";\nconst header = { alg: \"RSA1_5\", enc: \"A128CBC-HS256\" };\n", rsa("RSA1_5")),
        ("import { jwtDecrypt } from \"jose\";\nawait jwtDecrypt(token, key, { keyManagementAlgorithms: [\"RSA-OAEP\"] });\n", rsa("RSA-OAEP")),
        ("import { importSPKI } from \"jose\";\nconst key = await importSPKI(spki, \"ECDH-ES\");\n", ecdh("ECDH-ES")),
        ("import { generateKeyPair } from \"jose\";\nconst pair = await generateKeyPair(\"RSA-OAEP-256\");\n", rsa("RSA-OAEP-256")),
        ("const jose = require(\"node-jose\");\njose.JWE.createEncrypt({ fields: { alg: \"RSA-OAEP\" } }, key);\n", rsa("RSA-OAEP")),
    ];
    for (source, expected) in cases {
        assert_eq!(jwe(source), [expected], "{source}");
    }
}

#[test]
fn symmetric_jwe_names_and_signatures_are_not_key_management_findings() {
    let source = "import { CompactEncrypt, SignJWT } from \"jose\";\n\
                  new CompactEncrypt(data).setProtectedHeader({ alg: \"dir\", enc: \"A256GCM\" });\n\
                  new CompactEncrypt(data).setProtectedHeader({ alg: \"A256KW\", enc: \"A128GCM\" });\n\
                  new CompactEncrypt(data).setProtectedHeader({ alg: \"A256GCMKW\", enc: \"A192GCM\" });\n\
                  new CompactEncrypt(data).setProtectedHeader({ alg: \"PBES2-HS256+A128KW\", enc: \"A128CBC-HS256\" });\n\
                  new SignJWT({}).setProtectedHeader({ alg: \"RS256\" });\n";
    assert!(jwe(source).is_empty());
    let rules: Vec<String> = said("a.ts", source)
        .into_iter()
        .map(|said| said.0)
        .collect();
    assert!(
        rules
            .iter()
            .all(|rule| rule.starts_with("jose-") || rule.starts_with("jwt-")),
        "{rules:?}"
    );
    assert!(!rules.is_empty(), "the RS256 signature is still reported");
}

/// Rule, algorithm, pqc mark, track and primitive of every finding in `source`.
fn marked(name: &str, source: &str) -> Vec<(String, String, Pqc, Option<Track>, &'static str)> {
    let found = shared()
        .analyze_bytes(name, source.as_bytes(), &Limits::default())
        .expect("analyzed");
    found
        .findings
        .iter()
        .map(|f| {
            let primitive = f.primitive.map_or("-", |p| p.as_str());
            (
                f.rule.id.clone(),
                f.algorithm.clone(),
                f.rule.pqc,
                f.track,
                primitive,
            )
        })
        .collect()
}

fn mark(
    rule: &str,
    algorithm: &str,
    pqc: Pqc,
    track: Option<Track>,
    primitive: &'static str,
) -> (String, String, Pqc, Option<Track>, &'static str) {
    (
        rule.to_string(),
        algorithm.to_string(),
        pqc,
        track,
        primitive,
    )
}

#[test]
fn a_node_post_quantum_key_type_is_one_post_quantum_finding() {
    let rule = "key-pair-generator-post-quantum-ts";
    let cases = [
        ("ml-kem-768", A, "kem"),
        ("ml-dsa-65", B, "signature"),
        ("slh-dsa-sha2-128s", B, "signature"),
        ("slh-dsa-shake-256f", B, "signature"),
    ];
    for (name, track, primitive) in cases {
        let source = format!(
            "import {{ generateKeyPairSync }} from \"node:crypto\";\nexport const pair = generateKeyPairSync(\"{name}\");\n"
        );
        assert_eq!(
            marked("a.ts", &source),
            [mark(rule, name, Pqc::PostQuantum, track, primitive)],
            "{name}"
        );
    }
}

#[test]
fn a_node_encapsulation_is_an_unmarked_kem_use() {
    let rule = "kem-operation-ts";
    for source in [
        "import crypto from \"node:crypto\";\nconst { sharedKey } = crypto.encapsulate(publicKey);\n",
        "import { encapsulate, decapsulate } from \"node:crypto\";\nconst out = encapsulate(publicKey);\nconst key = decapsulate(privateKey, out.ciphertext);\n",
    ] {
        let found = marked("a.ts", source);
        assert!(!found.is_empty(), "{source}");
        for finding in found {
            assert_eq!(finding, mark(rule, "unspecified", Pqc::NotFlagged, None, "kem"), "{source}");
        }
    }
}

#[test]
fn a_web_crypto_post_quantum_or_hybrid_name_is_marked() {
    let cases = [
        (
            "generateKey({ name: \"ML-KEM-768\" }, true, use)",
            "webcrypto-post-quantum-ts",
            "ML-KEM-768",
            Pqc::PostQuantum,
            A,
            "kem",
        ),
        (
            "encapsulateBits({ name: \"ML-KEM-768\" }, key)",
            "webcrypto-post-quantum-ts",
            "ML-KEM-768",
            Pqc::PostQuantum,
            A,
            "kem",
        ),
        (
            "encapsulateKey(\"ML-KEM-1024\", key, \"AES-GCM\", true, use)",
            "webcrypto-post-quantum-ts",
            "ML-KEM-1024",
            Pqc::PostQuantum,
            A,
            "kem",
        ),
        (
            "generateKey({ name: \"ML-DSA-65\" }, true, use)",
            "webcrypto-post-quantum-ts",
            "ML-DSA-65",
            Pqc::PostQuantum,
            B,
            "signature",
        ),
        (
            "generateKey({ name: \"MLKEM768-X25519\" }, true, use)",
            "webcrypto-hybrid-ts",
            "MLKEM768-X25519",
            Pqc::Hybrid,
            A,
            "kem",
        ),
    ];
    for (call, rule, algorithm, pqc, track, primitive) in cases {
        let source = format!("await crypto.subtle.{call};\n");
        assert_eq!(
            marked("a.ts", &source),
            [mark(rule, algorithm, pqc, track, primitive)],
            "{call}"
        );
    }
}

#[test]
fn a_noble_post_quantum_object_is_marked_when_imported() {
    let cases = [
        ("import { ml_kem768 } from \"@noble/post-quantum/ml-kem.js\";\nconst keys = ml_kem768.keygen();\n", "noble-post-quantum-ts", "ml_kem768", Pqc::PostQuantum, A, "kem"),
        ("import { ml_dsa65 } from \"@noble/post-quantum/ml-dsa.js\";\nconst sig = ml_dsa65.sign(msg, secretKey);\n", "noble-post-quantum-ts", "ml_dsa65", Pqc::PostQuantum, B, "signature"),
        ("import { slh_dsa_sha2_128f } from \"@noble/post-quantum/slh-dsa.js\";\nconst sig = slh_dsa_sha2_128f.sign(msg, secretKey);\n", "noble-post-quantum-ts", "slh_dsa_sha2_128f", Pqc::PostQuantum, B, "signature"),
        ("import { ml_kem768_x25519 } from \"@noble/post-quantum/hybrid.js\";\nconst out = ml_kem768_x25519.encapsulate(pk);\n", "noble-post-quantum-hybrid-ts", "ml_kem768_x25519", Pqc::Hybrid, A, "kem"),
    ];
    for (source, rule, algorithm, pqc, track, primitive) in cases {
        assert_eq!(
            marked("a.ts", source),
            [mark(rule, algorithm, pqc, track, primitive)],
            "{source}"
        );
    }
    let unimported =
        "const keys = ml_kem768.keygen();\nconst sig = ml_dsa65.sign(msg, secretKey);\n";
    assert!(marked("a.ts", unimported).is_empty());
}

#[test]
fn hybrid_kem_only_changes_the_curve_in_the_same_object() {
    let source = r#"
const kem = "ml-kem-" + "768";
const curve = "P-256";
const a = { namedCurve: curve, kemPqKeyType: kem }; const b = { namedCurve: curve };
const c = { name: "MLKEM1024-P384", namedCurve: "P-384", label: "ECDSA" };
const d = { "namedCurve": "X25519", name: "MLKEM768-X25519" };
"#;
    for lang in ["js", "ts"] {
        let rule = format!("elliptic-curve-{lang}");
        let hybrid = |curve| mark(&rule, curve, Pqc::Hybrid, A, "kem");
        assert_eq!(
            marked(&format!("a.{lang}"), source),
            [
                mark(&rule, "P-256", Pqc::Vulnerable, None, "unknown"),
                hybrid("P-256"),
                hybrid("P-384"),
                hybrid("X25519"),
            ]
        );
    }
}

#[test]
fn hybrid_kem_requires_a_resolved_and_matching_sibling() {
    for source in [
        r#"const a = { namedCurve: "P-256", nested: { kem: "ml-kem-768" } };"#,
        r#"const a = { namedCurve: "P-256" }; const b = { kem: "ml-kem-768" };"#,
        r#"const a = { namedCurve: "P-256", name: "MLKEM1024-P384" };"#,
        r#"const a = { namedCurve: "P-256", kem: "ml-kem-768-extra" };"#,
        r#"const a = { namedCurve: "P-256", name: "ML-DSA-44" };"#,
        r#"const a = { namedCurve: "P-256", kem: "ml-kem-768", name: "ECDSA" };"#,
        r#"const a = { namedCurve: "P-256", label: "ml-kem-768" };"#,
        r#"let k = "ml-kem-768"; k = other; const a = { namedCurve: "P-256", kem: k };"#,
    ] {
        for lang in ["js", "ts"] {
            let rule = format!("elliptic-curve-{lang}");
            assert_eq!(
                marked(&format!("a.{lang}"), source),
                [mark(&rule, "P-256", Pqc::Vulnerable, None, "unknown")],
                "{source}"
            );
        }
    }
}
