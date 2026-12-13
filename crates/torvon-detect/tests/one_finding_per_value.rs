//! One finding per value a call names: a rule that matches one value twice reports it once,
//! each element of an array is its own finding, and two rules do not report one call.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::sync::OnceLock;

use torvon_detect::{Limits, TreeSitterDetector};
use torvon_rules::builtin_rules;

fn shared() -> &'static TreeSitterDetector {
    static DETECTOR: OnceLock<TreeSitterDetector> = OnceLock::new();
    DETECTOR.get_or_init(|| {
        let set = builtin_rules().expect("the catalogue loads");
        TreeSitterDetector::new(&set).expect("the rules compile")
    })
}

/// Rule and algorithm of every finding in `source`.
fn found(name: &str, source: &str) -> Vec<(String, String)> {
    shared()
        .analyze_bytes(name, source.as_bytes(), &Limits::default())
        .expect("analyzed")
        .findings
        .iter()
        .map(|f| (f.rule.id.clone(), f.algorithm.clone()))
        .collect()
}

/// The algorithms `rule` reported, sorted.
fn of_rule<'a>(found: &'a [(String, String)], rule: &str) -> Vec<&'a str> {
    let mut names: Vec<&str> = found
        .iter()
        .filter(|(id, _)| id == rule)
        .map(|(_, algorithm)| algorithm.as_str())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn each_algorithm_of_a_jwt_list_is_a_finding() {
    let source = "import jwt from \"jsonwebtoken\";\n\
                  jwt.verify(token, key, { algorithms: [\"RS256\", \"ES256\", \"PS384\"] });\n";
    let found = found("a.ts", source);
    assert_eq!(
        of_rule(&found, "jwt-asymmetric-algorithm-ts"),
        ["ES256", "PS384", "RS256"]
    );
}

#[test]
fn each_protocol_of_a_settings_list_is_a_finding() {
    let source = "{ \"Kestrel\": { \"Endpoints\": { \"Https\": {\n\
                  \"Url\": \"https://*:5001\", \"SslProtocols\": [ \"Tls\", \"Tls11\" ] } } } }\n";
    let found = found("appsettings.json", source);
    assert_eq!(
        of_rule(&found, "legacy-tls-config-csharp"),
        ["Tls", "Tls11"]
    );
}

#[test]
fn a_web_crypto_signature_by_name_is_one_finding() {
    for source in [
        "await crypto.subtle.sign(\"Ed25519\", key, data);\n",
        "await crypto.subtle.verify(\"Ed448\", key, signature, data);\n",
        "const { subtle } = globalThis.crypto;\nawait subtle.sign(\"ECDSA\", key, data);\n",
    ] {
        let found = found("a.ts", source);
        assert_eq!(found.len(), 1, "{source}: {found:?}");
        assert_eq!(
            found[0].0, "webcrypto-key-quantum-vulnerable-ts",
            "{source}"
        );
    }
}

#[test]
fn a_name_object_outside_web_crypto_is_not_a_finding() {
    let source = "const choices = [{ name: \"ECDSA\" }, { name: \"X25519\" }];\n\
                  export const css = \"text-subtle\";\n";
    assert!(of_rule(
        &found("a.ts", source),
        "webcrypto-key-quantum-vulnerable-ts"
    )
    .is_empty());
}
