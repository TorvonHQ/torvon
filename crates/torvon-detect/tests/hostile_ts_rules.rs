//! The TypeScript rules over algorithm names stay bounded on hostile shapes: a call with very
//! many arguments, an object with very many pairs, an array with very many elements.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::time::{Duration, Instant};

use torvon_detect::{Limits, TreeSitterDetector};
use torvon_rules::builtin_rules;

const RULE: &str = "webcrypto-key-quantum-vulnerable-ts";
const JWE: &str = "jwe-key-management-ts";

fn detector() -> TreeSitterDetector {
    let set = builtin_rules().expect("the catalogue loads");
    TreeSitterDetector::new(&set).expect("the rules compile")
}

#[test]
fn many_string_arguments_give_one_finding_in_bounded_time() {
    let detector = detector();
    let arguments = vec!["\"RSA-OAEP\""; 20_000].join(", ");
    let source = format!("crypto.subtle.importKey(\"spki\", data, {arguments});\n");
    let started = Instant::now();
    let found = detector
        .analyze_bytes("a.ts", source.as_bytes(), &Limits::default())
        .expect("analyzed");
    assert!(started.elapsed() < Duration::from_secs(120));
    let hits = found.findings.iter().filter(|f| f.rule.id == RULE).count();
    assert_eq!(hits, 1, "only the algorithm position is read");
}

#[test]
fn many_name_and_size_pairs_end_in_bounded_time() {
    let detector = detector();
    let pairs = (0..300)
        .map(|n| format!("name: \"RSA-PSS\", modulusLength: {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!("crypto.subtle.generateKey({{ {pairs} }}, true, use);\n");
    let started = Instant::now();
    let found = detector
        .analyze_bytes("a.ts", source.as_bytes(), &Limits::default())
        .expect("analyzed");
    assert!(started.elapsed() < Duration::from_secs(120));
    assert!(found.findings.len() <= Limits::default().matches);
}

/// Analyzes `source` and checks it ends in bounded time; the findings of `rule`.
fn bounded(source: &str, rule: &str) -> usize {
    let started = Instant::now();
    let found = detector()
        .analyze_bytes("a.ts", source.as_bytes(), &Limits::default())
        .expect("analyzed");
    assert!(started.elapsed() < Duration::from_secs(120));
    assert!(found.findings.len() <= Limits::default().matches);
    found.findings.iter().filter(|f| f.rule.id == rule).count()
}

#[test]
fn many_jwe_header_pairs_end_in_bounded_time() {
    let pairs = vec!["alg: \"RSA-OAEP\""; 20_000].join(", ");
    let source =
        format!("import {{ CompactEncrypt }} from \"jose\";\nconst header = {{ {pairs} }};\n");
    assert!(bounded(&source, JWE) >= 1);
}

#[test]
fn a_long_key_management_list_ends_in_bounded_time() {
    let names = vec!["\"ECDH-ES\""; 20_000].join(", ");
    let source = format!(
        "import {{ jwtDecrypt }} from \"jose\";\njwtDecrypt(t, k, {{ keyManagementAlgorithms: [{names}] }});\n"
    );
    assert!(bounded(&source, JWE) >= 1);
}

#[test]
fn many_noble_calls_and_a_deep_chain_end_in_bounded_time() {
    let calls = "ml_kem768.keygen();\n".repeat(20_000);
    let chain = format!("ml_dsa65{};\n", ".keygen()".repeat(5_000));
    let source = format!(
        "import {{ ml_kem768, ml_dsa65 }} from \"@noble/post-quantum\";\nsecretKey.sign(msg);\n{calls}{chain}"
    );
    assert!(bounded(&source, "noble-post-quantum-ts") >= 1);
}

#[test]
fn a_receiver_that_is_not_a_noble_object_is_not_reported() {
    let source = "import { ml_kem768 } from \"@noble/post-quantum\";\nsecretKey.sign(msg);\nprivateKey.keygen();\n";
    assert_eq!(bounded(source, "noble-post-quantum-ts"), 0);
    assert_eq!(bounded(source, "noble-post-quantum-hybrid-ts"), 0);
}

#[test]
fn a_deep_member_chain_under_a_library_import_ends_in_bounded_time() {
    let chain = format!("keys{}.sign(md);\n", ".privateKey".repeat(5_000));
    let source = format!("import forge from \"node-forge\";\n{chain}privateKey.sign(md);\n");
    assert!(bounded(&source, "forge-rsa-signature-ts") >= 1);
}

#[test]
fn many_option_pairs_in_one_certificate_call_end_in_bounded_time() {
    let pairs = vec!["keyType: \"ec\""; 20_000].join(", ");
    let source = format!(
        "import selfsigned from \"selfsigned\";\nselfsigned.generate(attrs, {{ {pairs} }});\n"
    );
    assert!(bounded(&source, "selfsigned-certificate-ts") >= 1);
}

#[test]
fn many_signature_objects_end_in_bounded_time() {
    let calls = "new KJUR.crypto.Signature({ alg: \"SHA256withRSA\" });\n".repeat(20_000);
    let source = format!("import {{ KJUR }} from \"jsrsasign\";\n{calls}");
    assert!(bounded(&source, "jsrsasign-signature-ts") >= 1);
}
