//! Third-party libraries (R2): each call gives one finding of its library rule, with the
//! algorithm, family, track, status and primitive the call decides, and only in a file that
//! imports the library.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::OnceLock;

use torvon_cbom::Family;
use torvon_detect::{Limits, RawFinding, TreeSitterDetector};
use torvon_rules::{builtin_rules, Status, Track};

/// The rule families of this story; other rules (key length, recognized uses) may also fire
/// on these calls and are not checked here.
const LIBRARY_RULES: [&str; 11] = [
    "forge-",
    "elliptic-",
    "noble-curves-",
    "nacl-",
    "sodium-",
    "node-rsa-",
    "jsrsasign-",
    "openpgp-",
    "ssh2-",
    "selfsigned-",
    "key-pair-generator-",
];

const A: Option<Track> = Some(Track::A);
const B: Option<Track> = Some(Track::B);
const COLLECTABLE: Option<Status> = Some(Status::Collectable);
const RSA: Option<Family> = Some(Family::Rsa);
const EC: Option<Family> = Some(Family::EllipticCurve);
const DSA: Option<Family> = Some(Family::Dsa);

/// Track, status and primitive of one finding.
type Kind = (Option<Track>, Option<Status>, &'static str);
const KEY: Kind = (None, None, "unknown");
const SIGN: Kind = (B, None, "signature");
const AGREE: Kind = (A, COLLECTABLE, "key-agree");
const PKE: Kind = (A, COLLECTABLE, "pke");
const KEM: Kind = (A, None, "kem");

/// Rule, algorithm, family, track, status and primitive of one finding.
type Expected = (
    String,
    String,
    Option<Family>,
    Option<Track>,
    Option<Status>,
    &'static str,
);

fn shared() -> &'static TreeSitterDetector {
    static DETECTOR: OnceLock<TreeSitterDetector> = OnceLock::new();
    DETECTOR.get_or_init(|| {
        let set = builtin_rules().expect("the catalogue loads");
        TreeSitterDetector::new(&set).expect("the rules compile")
    })
}

/// Every finding in `source`, as a `.ts` file.
fn findings(source: &str) -> Vec<RawFinding> {
    shared()
        .analyze_bytes("a.ts", source.as_bytes(), &Limits::default())
        .expect("analyzed")
        .findings
}

/// The findings of this story's rules in `source`, sorted.
fn said(source: &str) -> Vec<Expected> {
    let mut said: Vec<Expected> = findings(source)
        .iter()
        .filter(|f| LIBRARY_RULES.iter().any(|p| f.rule.id.starts_with(p)))
        .map(|f| {
            let primitive = f.primitive.map_or("-", |p| p.as_str());
            (
                f.rule.id.clone(),
                f.algorithm.clone(),
                f.family,
                f.track,
                f.status,
                primitive,
            )
        })
        .collect();
    said.sort();
    said
}

fn expected(rule: &str, algorithm: &str, family: Option<Family>, kind: Kind) -> Expected {
    let (track, status, primitive) = kind;
    (
        format!("{rule}-ts"),
        algorithm.to_string(),
        family,
        track,
        status,
        primitive,
    )
}

const FORGE: &str = "import forge from \"node-forge\";\n";

#[test]
fn node_forge_keys_signatures_and_encryption() {
    let keys = said(&format!(
        "{FORGE}const keys = forge.pki.rsa.generateKeyPair({{ bits: 2048 }});\n"
    ));
    assert_eq!(keys, [expected("forge-rsa-key-size", "RSA", RSA, KEY)]);
    let sized = findings(&format!(
        "{FORGE}forge.pki.rsa.generateKeyPair({{ bits: 2048 }});\n"
    ));
    assert!(sized
        .iter()
        .any(|f| f.rule.id == "forge-rsa-key-size-ts" && f.key_size == Some(2048)));
    let sig = expected("forge-rsa-signature", "RSA", RSA, SIGN);
    assert_eq!(
        said(&format!("{FORGE}const s = privateKey.sign(md);\n")),
        std::slice::from_ref(&sig)
    );
    assert_eq!(said(&format!("{FORGE}cert.sign(privateKey, md);\n")), [sig]);
    assert_eq!(
        said(&format!(
            "{FORGE}const c = publicKey.encrypt(data, \"RSA-OAEP\");\n"
        )),
        [expected("forge-rsa-encryption", "RSA", RSA, PKE)]
    );
    assert_eq!(
        said(&format!(
            "{FORGE}const k = forge.pki.ed25519.generateKeyPair();\n"
        )),
        [expected("forge-ed25519", "Ed25519", EC, SIGN)]
    );
}

#[test]
fn node_forge_rules_need_the_import_and_skip_foreign_receivers() {
    let web = format!(
        "{FORGE}const s = crypto.subtle.sign({{ name: \"ECDSA\" }}, key, data);\n\
         const c = window.crypto.subtle.encrypt({{ name: \"RSA-OAEP\" }}, key, data);\n"
    );
    assert!(said(&web).is_empty());
    let mixed = "import jwt from \"jsonwebtoken\";\nimport forge from \"node-forge\";\n\
                 const t = jwt.sign(payload, secret);\n";
    assert!(said(mixed).is_empty());
    assert!(said("const s = privateKey.sign(md);\nconst c = publicKey.encrypt(d);\n").is_empty());
    let symmetric =
        format!("{FORGE}const c = forge.aes.encrypt(data);\nconst d = cipher.decrypt(x);\n");
    assert!(said(&symmetric).is_empty());
}

#[test]
fn elliptic_keys_signatures_and_key_agreement() {
    let import = "import { ec as EC, eddsa as EdDSA } from \"elliptic\";\n";
    assert_eq!(
        said(&format!("{import}const ec = new EC(\"secp256k1\");\n")),
        [expected("elliptic-key", "secp256k1", EC, KEY)]
    );
    assert_eq!(
        said(&format!("{import}const ed = new EdDSA(\"ed25519\");\n")),
        [expected("elliptic-key", "ed25519", EC, SIGN)]
    );
    assert_eq!(
        said(&format!("{import}const sig = key.sign(hash);\n")),
        [expected("elliptic-signature", "EC", EC, SIGN)]
    );
    assert_eq!(
        said(&format!(
            "{import}const shared = mine.derive(theirs.getPublic());\n"
        )),
        [expected("elliptic-key-agreement", "ECDH", EC, AGREE)]
    );
    assert!(said(&format!("{import}const child = root.derive(0);\n")).is_empty());
    assert!(said("const sig = key.sign(hash);\nconst ec = new EC(\"secp256k1\");\n").is_empty());
}

/// The findings of `call` in a file that imports `name` from `@noble/curves/<path>`.
fn noble(name: &str, path: &str, call: &str) -> Vec<Expected> {
    said(&format!(
        "import {{ {name} }} from \"@noble/curves/{path}\";\nconst r = {call};\n"
    ))
}

#[test]
fn noble_curves_signatures_and_key_agreement_take_the_curve_object() {
    let sign = |curve| expected("noble-curves-signature", curve, EC, SIGN);
    let secp = noble("secp256k1", "secp256k1.js", "secp256k1.sign(msg, sk)");
    assert_eq!(secp, [sign("secp256k1")]);
    let nist = noble("p256", "nist.js", "p256.verify(sig, msg, pk)");
    assert_eq!(nist, [sign("p256")]);
    let ed = noble("ed25519", "ed25519.js", "ed25519.sign(msg, sk)");
    assert_eq!(ed, [sign("ed25519")]);
    let x = noble("x25519", "ed25519.js", "x25519.getSharedSecret(sk, pk)");
    assert_eq!(
        x,
        [expected("noble-curves-key-agreement", "x25519", EC, AGREE)]
    );
    assert!(said("const p256 = makeLocal();\nconst s = p256.sign(msg, sk);\n").is_empty());
}

#[test]
fn noble_curves_key_generation_takes_its_track_from_the_curve() {
    let made = |curve, kind| expected("noble-curves-key-generation", curve, EC, kind);
    let ed = noble("ed25519", "ed25519.js", "ed25519.keygen()");
    assert_eq!(ed, [made("ed25519", SIGN)]);
    let x = noble("x25519", "ed25519.js", "x25519.utils.randomSecretKey()");
    assert_eq!(x, [made("x25519", AGREE)]);
    let secp = noble(
        "secp256k1",
        "secp256k1",
        "secp256k1.utils.randomPrivateKey()",
    );
    assert_eq!(secp, [made("secp256k1", KEY)]);
}

#[test]
fn tweetnacl_signatures_and_key_agreement() {
    let import = "import nacl from \"tweetnacl\";\n";
    let sign = expected("nacl-signature", "Ed25519", EC, SIGN);
    let agree = expected("nacl-key-agreement", "X25519", EC, AGREE);
    assert_eq!(
        said(&format!(
            "{import}const s = nacl.sign.keyPair();\nconst b = nacl.box.keyPair();\n"
        )),
        [agree.clone(), sign.clone()]
    );
    assert_eq!(
        said(&format!("{import}const d = nacl.sign.detached(m, sk);\n")),
        [sign]
    );
    assert_eq!(
        said(&format!("{import}const k = nacl.scalarMult(a, b);\n")),
        [agree]
    );
    assert!(said(&format!("{import}const c = nacl.secretbox(m, n, k);\n")).is_empty());
}

#[test]
fn libsodium_groups_by_function_name() {
    let import = "import sodium from \"libsodium-wrappers\";\nawait sodium.ready;\n";
    let cases = [
        (
            "sodium.crypto_sign_keypair()",
            expected("sodium-signature", "Ed25519", EC, SIGN),
        ),
        (
            "sodium.crypto_box_seal(m, pk)",
            expected("sodium-key-agreement", "X25519", EC, AGREE),
        ),
        (
            "sodium.crypto_scalarmult(sk, pk)",
            expected("sodium-key-agreement", "X25519", EC, AGREE),
        ),
        (
            "sodium.crypto_kx_client_session_keys(a, b, c)",
            expected("sodium-key-agreement", "X25519", EC, AGREE),
        ),
        (
            "sodium.crypto_kem_keypair()",
            expected("sodium-kem-hybrid", "X-Wing", None, KEM),
        ),
        (
            "sodium.crypto_kem_mlkem768_keypair()",
            expected("sodium-kem-post-quantum", "ML-KEM-768", None, KEM),
        ),
    ];
    for (call, wanted) in cases {
        assert_eq!(
            said(&format!("{import}const r = {call};\n")),
            [wanted],
            "{call}"
        );
    }
    for call in [
        "sodium.crypto_secretbox_easy(m, n, k)",
        "sodium.crypto_scalarmult_ed25519(n, p)",
    ] {
        assert!(
            said(&format!("{import}const r = {call};\n")).is_empty(),
            "{call}"
        );
    }
}

/// Asserts the findings of each `(code, expected)` pair after `import`.
fn check(import: &str, cases: &[(&str, Vec<Expected>)]) {
    for (code, wanted) in cases {
        assert_eq!(&said(&format!("{import}{code}\n")), wanted, "{code}");
    }
}

#[test]
fn node_rsa_keys_signatures_and_encryption() {
    check(
        "import NodeRSA from \"node-rsa\";\n",
        &[
            (
                "const key = new NodeRSA({ b: 2048 });",
                vec![expected("node-rsa-key", "RSA", RSA, KEY)],
            ),
            (
                "const s = key.sign(data);",
                vec![expected("node-rsa-signature", "RSA", RSA, SIGN)],
            ),
            (
                "const c = key.encrypt(data);",
                vec![expected("node-rsa-encryption", "RSA", RSA, PKE)],
            ),
            ("const c = key.encryptPrivate(data);", vec![]),
            ("const chat = new Conversation();", vec![]),
        ],
    );
}

#[test]
fn jsrsasign_key_pairs_and_signatures() {
    let signature = |alg, family| expected("jsrsasign-signature", alg, family, SIGN);
    check(
        "import { KEYUTIL, KJUR } from \"jsrsasign\";\n",
        &[
            (
                "const kp = KEYUTIL.generateKeypair(\"RSA\", 2048);",
                vec![expected("jsrsasign-key", "RSA", RSA, KEY)],
            ),
            (
                "const s = new KJUR.crypto.Signature({ alg: \"SHA256withECDSA\" });",
                vec![signature("SHA256withECDSA", EC)],
            ),
            (
                "const s = new KJUR.crypto.Signature({ alg: \"SHA1withDSA\" });",
                vec![signature("SHA1withDSA", DSA)],
            ),
        ],
    );
}

#[test]
fn openpgp_keys_need_a_written_type() {
    check(
        "import * as openpgp from \"openpgp\";\n",
        &[
            (
                "const k = await openpgp.generateKey({ type: \"rsa\", rsaBits: 4096, userIDs });",
                vec![expected("openpgp-key", "rsa", RSA, KEY)],
            ),
            ("const k = await openpgp.generateKey({ userIDs });", vec![]),
        ],
    );
}

#[test]
fn ssh2_ecdsa_keys_have_their_own_rule() {
    check(
        "import { utils } from \"ssh2\";\n",
        &[(
            "const k = utils.generateKeyPairSync(\"ecdsa\", { bits: 256 });",
            vec![expected("ssh2-key", "ecdsa", EC, KEY)],
        )],
    );
}

#[test]
fn selfsigned_takes_the_written_key_type_or_rsa() {
    let certificate = |alg, family| expected("selfsigned-certificate", alg, family, SIGN);
    check(
        "import selfsigned from \"selfsigned\";\n",
        &[
            (
                "const pems = await selfsigned.generate(attrs, { keySize: 2048 });",
                vec![certificate("RSA", RSA)],
            ),
            (
                "const pems = selfsigned.generate(null, { keyType: \"ec\", curve: \"P-256\" });",
                vec![certificate("ec", EC)],
            ),
            (
                "const pems = selfsigned.generate(null, { keyType: kind });",
                vec![],
            ),
            ("const id = generator.generate();", vec![]),
        ],
    );
}

#[test]
fn ssh2_rsa_and_ed25519_stay_with_the_node_key_pair_rule() {
    let import = "import { utils } from \"ssh2\";\n";
    assert_eq!(
        said(&format!(
            "{import}const k = utils.generateKeyPairSync(\"rsa\", {{ bits: 2048 }});\n"
        )),
        [expected(
            "key-pair-generator-quantum-vulnerable",
            "rsa",
            RSA,
            KEY
        )]
    );
    assert_eq!(
        said(&format!(
            "{import}const k = utils.generateKeyPairSync(\"ed25519\");\n"
        )),
        [expected(
            "key-pair-generator-quantum-vulnerable",
            "ed25519",
            EC,
            SIGN
        )]
    );
}
