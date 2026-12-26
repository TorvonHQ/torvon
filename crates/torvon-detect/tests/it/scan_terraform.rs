//! The built-in Terraform rules: one row per case of the specification (FR-006, FR-007, FR-009,
//! FR-010).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;

use tempfile::TempDir;
use torvon_detect::{severity_of, Detector, Limits, RawFinding, ScanOptions};
use torvon_vfs::WalkLimits;

use crate::support::{detector, open};

const DEFAULT: &str = "The value may be a default: the argument is not set.";

fn findings(source: &str) -> Vec<RawFinding> {
    detector()
        .analyze_bytes("main.tf", source.as_bytes(), &Limits::default())
        .expect("a .tf file")
        .findings
}

/// `rule algorithm size severity pqc track status`, `-` for what a finding does not have.
fn row(finding: &RawFinding) -> String {
    let size = finding.key_size.map_or("-".to_string(), |s| s.to_string());
    format!(
        "{} {} {size} {} {} {} {}",
        finding.rule.id.trim_end_matches("-terraform"),
        finding.algorithm,
        severity_of(finding).as_str(),
        finding.rule.pqc.as_str(),
        finding.track.map_or("-", |t| t.as_str()),
        finding.status.map_or("-", |s| s.as_str()),
    )
}

/// The rows of a resource of `kind` with these argument lines.
fn rows(kind: &str, arguments: &str) -> Vec<String> {
    let source = format!("resource \"{kind}\" \"a\" {{\n{arguments}\n}}\n");
    findings(&source).iter().map(row).collect()
}

fn kms(arguments: &str) -> Vec<String> {
    rows("aws_kms_key", arguments)
}

fn spec(value: &str, usage: &str) -> Vec<String> {
    kms(&format!(
        "customer_master_key_spec = \"{value}\"\nkey_usage = \"{usage}\""
    ))
}

#[test]
fn kms_asymmetric_keys_take_their_track_from_the_usage() {
    let id = "kms-asymmetric-key";
    for (value, usage, rest) in [
        ("RSA_2048", "SIGN_VERIFY", "RSA 2048 high vulnerable B -"),
        (
            "RSA_3072",
            "ENCRYPT_DECRYPT",
            "RSA 3072 high vulnerable A collectable",
        ),
        (
            "ECC_NIST_P256",
            "SIGN_VERIFY",
            "ECDSA 256 high vulnerable B -",
        ),
        (
            "ECC_NIST_P384",
            "KEY_AGREEMENT",
            "ECDH 384 high vulnerable A collectable",
        ),
        (
            "ECC_SECG_P256K1",
            "SIGN_VERIFY",
            "ECDSA 256 high vulnerable B -",
        ),
        (
            "ECC_NIST_EDWARDS25519",
            "SIGN_VERIFY",
            "Ed25519 - high vulnerable B -",
        ),
        (
            "SM2",
            "ENCRYPT_DECRYPT",
            "SM2 - high vulnerable A collectable",
        ),
        ("RSA_2048", "SOMETHING_NEW", "RSA 2048 high vulnerable - -"),
    ] {
        assert_eq!(
            spec(value, usage),
            [format!("{id} {rest}")],
            "{value} {usage}"
        );
    }
}

#[test]
fn a_kms_key_with_no_usage_takes_the_default_where_aws_accepts_it() {
    let id = "kms-asymmetric-key";
    for (value, rest) in [
        ("RSA_4096", "RSA 4096 high vulnerable A collectable"),
        ("SM2", "SM2 - high vulnerable A collectable"),
        ("ECC_NIST_P521", "EC 521 high vulnerable - -"),
    ] {
        let found = kms(&format!("customer_master_key_spec = \"{value}\""));
        assert_eq!(found, [format!("{id} {rest}")], "{value}");
    }
    let unresolved = kms("customer_master_key_spec = \"RSA_2048\"\nkey_usage = var.u");
    assert_eq!(unresolved, [format!("{id} RSA 2048 high vulnerable - -")]);
}

#[test]
fn post_quantum_keys_are_informational() {
    let id = "kms-post-quantum-key";
    let dsa = spec("ML_DSA_65", "SIGN_VERIFY");
    assert_eq!(dsa, [format!("{id} ML-DSA-65 - info post-quantum B -")]);
    let kem = spec("ML_KEM_768", "ENCAPSULATE_DECAPSULATE");
    assert_eq!(kem, [format!("{id} ML-KEM-768 - info post-quantum A -")]);
    let external = rows("aws_kms_external_key", "key_spec = \"ML_DSA_87\"");
    assert_eq!(
        external,
        [format!("{id} ML-DSA-87 - info post-quantum B -")]
    );
}

#[test]
fn symmetric_and_mac_keys_and_a_key_with_no_spec_give_nothing() {
    assert!(kms("").is_empty());
    assert!(kms("customer_master_key_spec = \"SYMMETRIC_DEFAULT\"").is_empty());
    assert!(spec("HMAC_256", "GENERATE_VERIFY_MAC").is_empty());
}

#[test]
fn certificates_and_private_authorities_are_reported_by_algorithm() {
    let acm = |arguments| rows("aws_acm_certificate", arguments);
    assert_eq!(
        acm("key_algorithm = \"EC_prime256v1\""),
        ["certificate-key EC 256 medium vulnerable B -"]
    );
    assert_eq!(
        acm("domain_name = \"a.example\""),
        ["certificate-key RSA 2048 medium vulnerable B -"]
    );
    assert!(acm("certificate_body = file(\"c\")").is_empty());
    let pca = |value: &str| {
        rows(
            "aws_acmpca_certificate_authority",
            &format!("certificate_authority_configuration {{\n key_algorithm = \"{value}\"\n}}"),
        )
    };
    assert_eq!(
        pca("RSA_4096"),
        ["private-ca-key RSA 4096 high vulnerable B forgeable-long-lived"]
    );
    assert_eq!(
        pca("SM2"),
        ["private-ca-key SM2 - high vulnerable B forgeable-long-lived"]
    );
    assert_eq!(
        pca("ML_DSA_44"),
        ["private-ca-post-quantum-key ML-DSA-44 - info post-quantum B -"]
    );
}

#[test]
fn tls_private_keys_take_their_size_from_the_sibling_or_its_default() {
    let key = |arguments| rows("tls_private_key", arguments);
    let id = "tls-private-key";
    for (arguments, rest) in [
        (
            "algorithm = \"RSA\"\nrsa_bits = 4096",
            "RSA 4096 high vulnerable - -",
        ),
        ("algorithm = \"RSA\"", "RSA 2048 high vulnerable - -"),
        (
            "algorithm = \"RSA\"\nrsa_bits = var.b",
            "RSA - high vulnerable - -",
        ),
        (
            "algorithm = \"ECDSA\"\necdsa_curve = \"P384\"",
            "ECDSA 384 high vulnerable - -",
        ),
        ("algorithm = \"ECDSA\"", "ECDSA 224 high vulnerable - -"),
        ("algorithm = \"ED25519\"", "Ed25519 - high vulnerable B -"),
    ] {
        assert_eq!(key(arguments), [format!("{id} {rest}")], "{arguments}");
    }
}

#[test]
fn lines_and_notes_say_where_a_value_came_from() {
    let written = findings(
        "resource \"aws_kms_key\" \"a\" {\n\n customer_master_key_spec = \"RSA_2048\"\n key_usage = \"SIGN_VERIFY\"\n}\n",
    );
    let usage =
        findings("resource \"aws_kms_key\" \"a\" {\n customer_master_key_spec = \"RSA_2048\"\n}\n");
    assert_eq!(usage[0].note.as_deref(), Some(DEFAULT));
    assert_eq!((written[0].line, written[0].note.as_deref()), (3, None));
    let acm = findings("\nresource \"aws_acm_certificate\" \"a\" {\n domain_name = \"a\"\n}\n");
    assert_eq!((acm[0].line, acm[0].note.as_deref()), (2, Some(DEFAULT)));
    let tls = findings("resource \"tls_private_key\" \"a\" {\n algorithm = \"RSA\"\n}\n");
    assert_eq!((tls[0].line, tls[0].note.as_deref()), (2, Some(DEFAULT)));
}

#[test]
fn a_value_that_cannot_be_determined_names_the_resource_and_argument() {
    for value in ["var.spec", "\"RSA_${var.n}\"", "\"RSA_2048_FUTURE\""] {
        let source =
            format!("resource \"aws_kms_key\" \"a\" {{\n customer_master_key_spec = {value}\n}}\n");
        let found = findings(&source);
        assert_eq!(
            found.iter().map(row).collect::<Vec<_>>(),
            ["unresolved-value unspecified - info not-flagged - -"],
            "{value}"
        );
        assert_eq!(found[0].line, 2);
        assert_eq!(
            found[0].note.as_deref(),
            Some("(aws_kms_key customer_master_key_spec)")
        );
    }
}

#[test]
fn the_threads_do_not_change_the_findings_and_tests_are_marked() {
    let dir = TempDir::new().expect("temp dir");
    fs::create_dir(dir.path().join("tests")).expect("make dir");
    for n in 0..20 {
        let source = format!(
            "resource \"aws_kms_key\" \"k{n}\" {{\n customer_master_key_spec = \"RSA_2048\"\n}}\n"
        );
        fs::write(dir.path().join(format!("f{n:02}.tf")), &source).expect("write");
        fs::write(dir.path().join(format!("tests/f{n:02}.tofu")), &source).expect("write");
    }
    let with = |threads| {
        let options = ScanOptions {
            threads: Some(threads),
            ..ScanOptions::default()
        };
        let source = open(dir.path(), WalkLimits::default());
        detector().scan(&source, &options).expect("the scan runs")
    };
    let (one, eight) = (with(1), with(8));
    assert_eq!(one.content, eight.content);
    assert_eq!(one.content.findings.len(), 40);
    let in_tests = one
        .content
        .findings
        .iter()
        .filter(|f| f.context == torvon_cbom::Context::Test)
        .count();
    assert_eq!(in_tests, 20);
}

/// The rows of a listener with these argument lines.
fn listener(arguments: &str) -> Vec<String> {
    rows("aws_lb_listener", arguments)
}

fn https(policy: &str) -> Vec<String> {
    listener(&format!(
        "protocol = \"HTTPS\"\nssl_policy = \"ELBSecurityPolicy-{policy}\""
    ))
}

fn policy_row(rule: &str, policy: &str, rest: &str) -> String {
    format!("tls-policy-{rule} ELBSecurityPolicy-{policy} - {rest}")
}

#[test]
fn a_listener_policy_gives_one_finding_for_each_class_it_has() {
    let classical = "high vulnerable A collectable";
    let name = "TLS13-1-2-2021-06";
    assert_eq!(https(name), [policy_row("classical-only", name, classical)]);
    let name = "TLS13-1-2-Res-PQ-2025-09";
    let hybrid = policy_row("hybrid-mlkem", name, "info hybrid A -");
    assert_eq!(https(name), [hybrid]);
    let name = "TLS13-1-3-CNSA2-INTEROP1-FIPS-PQ-2026-07";
    let pure = policy_row("pure-mlkem", name, "info post-quantum A -");
    assert_eq!(https(name), [pure]);
    let name = "FS-2018-06";
    assert_eq!(
        https(name),
        [
            policy_row("classical-only", name, classical),
            policy_row("legacy-protocol", name, "medium not-flagged - -"),
        ]
    );
}

#[test]
fn the_default_policy_gives_three_findings_on_the_block_line() {
    let source = "\nresource \"aws_alb_listener\" \"a\" {\n protocol = \"TLS\"\n}\n";
    let found = findings(source);
    let rules: Vec<_> = found.iter().map(|f| f.rule.id.as_str()).collect();
    assert_eq!(
        rules,
        [
            "tls-policy-classical-only-terraform",
            "tls-policy-legacy-protocol-terraform",
            "tls-policy-rsa-key-transport-terraform",
        ]
    );
    for finding in &found {
        assert_eq!(finding.line, 2);
        assert_eq!(finding.note.as_deref(), Some(DEFAULT));
        assert_eq!(finding.algorithm, "ELBSecurityPolicy-2016-08");
    }
}

#[test]
fn a_listener_without_tls_gives_no_policy_finding() {
    for protocol in ["HTTP", "TCP", "UDP", "TCP_UDP", "QUIC", "TCP_QUIC"] {
        let arguments =
            format!("protocol = \"{protocol}\"\nssl_policy = \"ELBSecurityPolicy-2016-08\"");
        assert!(listener(&arguments).is_empty(), "{protocol}");
    }
    assert!(listener("ssl_policy = \"ELBSecurityPolicy-2016-08\"").is_empty());
    assert!(listener("").is_empty());
}

#[test]
fn an_unknown_policy_or_protocol_is_never_taken_as_safe() {
    let unresolved = "unresolved-value unspecified - info not-flagged - -";
    assert_eq!(https("TLS13-9-9-2099-01"), [unresolved]);
    assert_eq!(listener("protocol = var.p"), [unresolved]);
    assert_eq!(
        listener("protocol = \"HTTPS\"\nssl_policy = var.s"),
        [unresolved]
    );
    let written =
        listener("protocol = var.p\nssl_policy = \"ELBSecurityPolicy-TLS13-1-2-2021-06\"");
    assert_eq!(written.len(), 1);
    assert!(written[0].starts_with("tls-policy-classical-only"));
}

#[test]
fn every_listener_finding_recommends_measuring_the_endpoint() {
    for arguments in [
        "protocol = \"HTTPS\"",
        "protocol = \"HTTPS\"\nssl_policy = \"ELBSecurityPolicy-TLS13-1-2-Res-PQ-2025-09\"",
        "protocol = var.p",
        "protocol = \"HTTPS\"\nssl_policy = var.s",
    ] {
        let source = format!("resource \"aws_lb_listener\" \"a\" {{\n{arguments}\n}}\n");
        for finding in findings(&source) {
            let note = finding.note.as_deref().unwrap_or_default();
            let text = format!("{} {note}", finding.rule.recommendation);
            assert!(text.contains("torvon scan endpoint"), "{arguments}: {text}");
            if finding.rule.id == "unresolved-value-terraform" {
                assert!(text.ends_with("(aws_lb_listener ssl_policy)"), "{text}");
            }
        }
    }
}

#[test]
fn a_private_key_in_a_variables_file_is_reported_and_nothing_else() {
    let body = "A".repeat(64);
    for source in [
        format!("key = <<PEM\n-----BEGIN RSA PRIVATE KEY-----\n{body}\n-----END RSA PRIVATE KEY-----\nPEM\n"),
        format!("\nkey = \"-----BEGIN PRIVATE KEY-----\\n{body}\\n-----END PRIVATE KEY-----\\n\"\n"),
    ] {
        let found = detector()
            .analyze_bytes("prod.tfvars", source.as_bytes(), &Limits::default())
            .expect("a .tfvars file")
            .findings;
        assert_eq!(
            found.iter().map(row).collect::<Vec<_>>(),
            ["hardcoded-private-key private-key - critical not-flagged - -"],
            "{source}"
        );
        assert_eq!(found[0].line, 2);
    }
    let quiet = "spec = \"RSA_2048\"\nprotocol = \"HTTPS\"\n";
    let found = detector()
        .analyze_bytes("prod.tfvars", quiet.as_bytes(), &Limits::default())
        .expect("a .tfvars file");
    assert!(found.findings.is_empty());
}

const FIXED: &str = "Another argument of the resource fixes this value.";

/// The findings of a distribution whose `viewer_certificate` holds these lines.
fn viewer(arguments: &str) -> Vec<RawFinding> {
    findings(&format!(
        "resource \"aws_cloudfront_distribution\" \"a\" {{\n viewer_certificate {{\n{arguments}\n }}\n}}\n"
    ))
}

/// The rules that fired, without their common prefix and suffix, and the policy.
fn classes(found: &[RawFinding]) -> Vec<String> {
    found
        .iter()
        .map(|f| {
            let id = f.rule.id.trim_start_matches("tls-policy-");
            format!("{} {}", id.trim_end_matches("-terraform"), f.algorithm)
        })
        .collect()
}

fn of(classes: &[&str], policy: &str) -> Vec<String> {
    classes.iter().map(|c| format!("{c} {policy}")).collect()
}

const ALL_OLD: [&str; 3] = ["hybrid-mlkem", "legacy-protocol", "rsa-key-transport"];

#[test]
fn a_cloudfront_viewer_policy_gives_one_finding_for_each_class_it_has() {
    for (policy, expected) in [
        ("TLSv1", &ALL_OLD[..]),
        ("SSLv3", &ALL_OLD[..]),
        ("TLSv1.1_2016", &ALL_OLD[..]),
        ("TLSv1.2_2018", &["hybrid-mlkem", "rsa-key-transport"][..]),
        ("TLSv1.2_2021", &["hybrid-mlkem"][..]),
        ("TLSv1.3_2025", &["hybrid-mlkem"][..]),
    ] {
        let found = viewer(&format!("minimum_protocol_version = \"{policy}\""));
        assert_eq!(classes(&found), of(expected, policy), "{policy}");
    }
}

#[test]
fn an_absent_or_fixed_cloudfront_policy_is_tls_v1_and_says_why() {
    let absent = viewer("acm_certificate_arn = \"a\"");
    assert_eq!(classes(&absent), of(&ALL_OLD, "TLSv1"));
    assert_eq!(absent[0].note.as_deref(), Some(DEFAULT));
    for written in ["", "minimum_protocol_version = \"TLSv1.2_2021\""] {
        let fixed = viewer(&format!("cloudfront_default_certificate = true\n{written}"));
        assert_eq!(classes(&fixed), of(&ALL_OLD, "TLSv1"), "{written}");
        assert_eq!(fixed[0].note.as_deref(), Some(FIXED));
        assert_eq!(fixed[0].line, 1);
    }
    let unresolved = viewer(
        "cloudfront_default_certificate = var.d\nminimum_protocol_version = \"TLSv1.2_2021\"",
    );
    assert_eq!(classes(&unresolved), of(&["hybrid-mlkem"], "TLSv1.2_2021"));
}

#[test]
fn an_unknown_or_dynamic_cloudfront_policy_is_never_taken_as_safe() {
    let unresolved = ["unresolved-value unspecified - info not-flagged - -"];
    let unknown = viewer("minimum_protocol_version = \"TLSv9\"");
    assert_eq!(unknown.iter().map(row).collect::<Vec<_>>(), unresolved);
    let dynamic = findings(
        "resource \"aws_cloudfront_distribution\" \"a\" {\n dynamic \"viewer_certificate\" {\n  for_each = var.c\n  content {}\n }\n}\n",
    );
    assert_eq!(dynamic.iter().map(row).collect::<Vec<_>>(), unresolved);
    let note = dynamic[0].note.as_deref().unwrap_or_default();
    assert!(note.ends_with("(aws_cloudfront_distribution minimum_protocol_version)"));
}

/// No finding says an argument is not set.
fn no_default(found: &[RawFinding]) -> bool {
    found.iter().all(|f| f.note.as_deref() != Some(DEFAULT))
}

#[test]
fn a_syntax_error_never_puts_a_default_in_place_of_a_written_value() {
    let listener = findings(
        "resource \"aws_lb_listener\" \"a\" {\n protocol = \"HTTPS\"\n certificate_arn =\n ssl_policy = \"ELBSecurityPolicy-TLS13-1-2-Res-PQ-2025-09\"\n}\n",
    );
    assert!(
        !listener.is_empty() && no_default(&listener),
        "{listener:?}"
    );
    let key = findings(
        "resource \"aws_kms_key\" \"a\" {\n description =\n customer_master_key_spec = \"RSA_2048\"\n}\n",
    );
    assert!(!key.is_empty(), "a broken key is never silent");
}

#[test]
fn the_protocol_of_a_listener_is_read_in_any_letter_case() {
    for protocol in ["https", "Tls"] {
        let found = listener(&format!("protocol = \"{protocol}\""));
        assert_eq!(found.len(), 3, "{protocol}");
    }
    assert!(listener("protocol = \"http\"").is_empty());
}

#[test]
fn an_override_file_gets_no_default() {
    let at = |name: &str, body: &str| {
        let source = format!("resource \"aws_lb_listener\" \"a\" {{\n{body}\n}}\n");
        detector()
            .analyze_bytes(name, source.as_bytes(), &Limits::default())
            .expect("a .tf file")
            .findings
    };
    for name in ["override.tf", "infra/site_override.tf"] {
        assert!(at(name, "protocol = \"HTTPS\"").is_empty(), "{name}");
        let written = at(name, "ssl_policy = \"ELBSecurityPolicy-2016-08\"");
        assert_eq!(written.len(), 3, "{name}");
    }
}

#[test]
fn labels_written_without_quotes_are_read() {
    let key = findings("resource aws_kms_key a {\n customer_master_key_spec = \"RSA_2048\"\n}\n");
    assert_eq!(key.len(), 1);
    let dynamic = findings(
        "resource \"aws_cloudfront_distribution\" \"a\" {\n dynamic viewer_certificate {\n  content {}\n }\n}\n",
    );
    assert_eq!(dynamic.len(), 1);
    assert_eq!(dynamic[0].rule.id, "unresolved-value-terraform");
}

#[test]
fn a_policy_of_the_other_kind_of_resource_is_unresolved() {
    let unresolved = "unresolved-value unspecified - info not-flagged - -";
    let on_listener = listener("protocol = \"HTTPS\"\nssl_policy = \"TLSv1.2_2021\"");
    assert_eq!(on_listener, [unresolved]);
    let on_viewer = viewer("minimum_protocol_version = \"ELBSecurityPolicy-TLS13-1-2-2021-06\"");
    assert_eq!(on_viewer.iter().map(row).collect::<Vec<_>>(), [unresolved]);
}
