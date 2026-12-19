//! The extended rule fields load intact.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use toml_samples::{changed, file_of, load, EXTENDED_RULE, SECRET_RULE, VARIANT_RULE};
use torvon_cbom::{AssetKind, Primitive};
use torvon_rules::{
    load_rules, AntiPattern, ContextWords, Language, Pattern, RuleSet, SearchScope, Severity,
    Status, Track,
};

#[test]
fn a_rule_with_every_extended_field_loads_intact() {
    let set = load(&file_of(&[EXTENDED_RULE.to_string()])).expect("valid");
    let rule = &set.rules()[0];
    assert_eq!(rule.asset, AssetKind::Algorithm);
    assert_eq!(rule.primitive, Some(Primitive::Pke));
    assert_eq!(rule.search, SearchScope::Code);
    assert!(!rule.redact);
    let by_size = rule.severity_by_key_size.as_ref().expect("key size rule");
    assert_eq!((by_size.below, by_size.severity), (2048, Severity::High));
    assert!(rule.files.matches("src/main/KeyMaker.java"));
    assert!(!rule.files.matches("src/main/key_maker.go"));
    assert!(matches!(rule.pattern, Pattern::Query { .. }));
    assert_eq!(
        rule.pattern.context(),
        &ContextWords {
            any: vec![
                "KeyPairGenerator".to_string(),
                "RSAKeyGenParameterSpec".to_string()
            ],
            all: vec!["java.security".to_string()],
        }
    );
}

#[test]
fn a_secret_rule_loads_with_redaction_and_a_wide_search() {
    let set = load(&file_of(&[SECRET_RULE.to_string()])).expect("valid");
    let rule = &set.rules()[0];
    assert!(rule.redact);
    assert_eq!(rule.search, SearchScope::Everywhere);
    assert_eq!(rule.asset, AssetKind::Key);
    assert_eq!(rule.primitive, None);
    assert_eq!(rule.anti_pattern, Some(AntiPattern::HardcodedPrivateKey));
}

#[test]
fn the_scope_defaults_to_the_language_and_search_to_code() {
    let text = changed(EXTENDED_RULE, "files = [\"*.java\"]\n", "");
    let set = load(&text).expect("valid");
    let rule = &set.rules()[0];
    assert!(rule.files.matches("A.java"));
    assert!(!rule.files.matches("A.go"));
    let text = changed(EXTENDED_RULE, "search = \"code\"\n", "");
    assert_eq!(
        load(&text).expect("valid").rules()[0].search,
        SearchScope::Code
    );
}

#[test]
fn a_scope_can_name_an_exact_file_name() {
    let text = changed(
        EXTENDED_RULE,
        "files = [\"*.java\"]",
        "files = [\"Keys.java\"]",
    );
    let set = load(&text).expect("valid");
    let rule = &set.rules()[0];
    assert!(rule.files.matches("src/Keys.java"));
    assert!(!rule.files.matches("src/Other.java"));
}

#[test]
fn track_a_with_collectable_and_track_b_with_a_forgeable_status_load() {
    let a = changed(
        EXTENDED_RULE,
        "track = \"B\"\nstatus = \"forgeable-long-lived\"",
        "track = \"A\"\nstatus = \"collectable\"",
    );
    assert!(load(&a).is_ok());
    let b = changed(
        EXTENDED_RULE,
        "status = \"forgeable-long-lived\"",
        "status = \"forgeable-ephemeral\"",
    );
    assert!(load(&b).is_ok());
}

#[test]
fn a_track_without_a_status_loads() {
    let text = changed(EXTENDED_RULE, "status = \"forgeable-long-lived\"\n", "");
    assert!(load(&text).is_ok());
}

#[test]
fn a_go_rule_in_a_go_file_loads_and_each_language_names_its_file() {
    let go = EXTENDED_RULE
        .replace("language = \"java\"", "language = \"go\"")
        .replace("java/", "go/")
        .replace("positive-01.java", "positive-01.go")
        .replace("negative-01.java", "negative-01.go")
        .replace("files = [\"*.java\"]", "files = [\"*.go\"]")
        .replace("hardcoded-key-length-java", "hardcoded-key-length-go");
    let text = file_of(&[go]);
    let loaded = load_rules(&[("go.toml", text.as_bytes())]).expect("valid");
    assert_eq!(loaded.rules()[0].language, Language::Go);
}

#[test]
fn a_rule_for_a_certificate_or_protocol_needs_no_primitive() {
    let text = changed(
        EXTENDED_RULE,
        "asset = \"algorithm\"\nprimitive = \"pke\"",
        "asset = \"protocol\"",
    );
    let set = load(&text).expect("valid");
    assert_eq!(set.rules()[0].asset, AssetKind::Protocol);
    assert_eq!(set.rules()[0].primitive, None);
}

#[test]
fn an_algorithm_filter_loads_on_a_query_rule() {
    let text = changed(
        EXTENDED_RULE,
        "algorithm = \"RSA\"\n",
        "algorithm = \"RSA\"\nalgorithm_match = '''^(RSA|EC)$'''\n",
    );
    let set = load(&text).expect("valid");
    assert_eq!(
        set.rules()[0].algorithm_match.as_deref(),
        Some("^(RSA|EC)$")
    );
}

#[test]
fn a_query_rule_may_leave_the_algorithm_to_a_capture() {
    // A size band needs a static algorithm, so this rule has no band.
    let no_band = changed(
        EXTENDED_RULE,
        "[rule.severity_by_key_size]
below = 2048
severity = \"high\"

",
        "",
    );
    let text = changed(
        &no_band_rule(&no_band),
        "algorithm = \"RSA\"
",
        "",
    );
    let set = load(&text).expect("a query may bind @algorithm in its text");
    assert_eq!(set.rules()[0].algorithm, None);
}

/// The rule text inside a one-rule file.
fn no_band_rule(file: &str) -> String {
    file.strip_prefix(
        "schema = 1

",
    )
    .expect("file_of starts with the schema line")
    .to_string()
}

#[test]
fn per_algorithm_entries_load_in_file_order() {
    let set = load(&file_of(&[VARIANT_RULE.to_string()])).expect("valid");
    let variants = &set.rules()[0].by_algorithm;
    assert_eq!(variants.len(), 2);
    assert_eq!(variants[0].pattern, "rsa-pss");
    assert_eq!(variants[0].track, Some(Track::B));
    assert_eq!(variants[0].status, None);
    assert_eq!(variants[0].primitive, Some(Primitive::Signature));
    assert_eq!(variants[1].pattern, "x25519");
    assert_eq!(variants[1].track, Some(Track::A));
    assert_eq!(variants[1].status, Some(Status::Collectable));
    assert_eq!(variants[1].primitive, Some(Primitive::KeyAgree));
}

#[test]
fn a_rule_without_per_algorithm_entries_or_imports_has_empty_lists() {
    let set = load(&file_of(&[EXTENDED_RULE.to_string()])).expect("valid");
    assert!(set.rules()[0].by_algorithm.is_empty());
    assert!(set.rules()[0].imports.is_empty());
}

#[test]
fn imports_load_on_typescript_and_javascript_rules() {
    let imports =
        "context_any = [\"generateKeyPair\"]\nimports = [\"node-forge\", \"@noble/curves\"]";
    let ts = changed(VARIANT_RULE, "context_any = [\"generateKeyPair\"]", imports);
    let set = load(&ts).expect("valid on ts");
    assert_eq!(set.rules()[0].imports, ["node-forge", "@noble/curves"]);
    let js = VARIANT_RULE
        .replace("language = \"ts\"", "language = \"js\"")
        .replace("key-sample-ts", "key-sample-js")
        .replace(
            "ts/key-sample-js/positive-01.ts",
            "js/key-sample-js/positive-01.js",
        )
        .replace(
            "ts/key-sample-js/negative-01.ts",
            "js/key-sample-js/negative-01.js",
        );
    let set = load(&changed(
        &js,
        "context_any = [\"generateKeyPair\"]",
        imports,
    ))
    .expect("valid on js");
    assert_eq!(set.rules()[0].language, Language::Js);
    assert_eq!(set.rules()[0].imports.len(), 2);
}

#[test]
fn a_post_quantum_rule_may_set_a_track_per_algorithm() {
    let rule = VARIANT_RULE
        .replace(
            "pqc = \"vulnerable\"\nfamily = \"rsa\"\n",
            "pqc = \"post-quantum\"\n",
        )
        .replace("status = \"collectable\"\n", "");
    let set = load(&file_of(&[rule])).expect("a track is allowed on post-quantum");
    assert_eq!(set.rules()[0].by_algorithm[1].track, Some(Track::A));
}
