//! A C# RSA signature is one asset that names its hash and its padding.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_cbom::Family;
use torvon_detect::{LanguageEngine, Limits, SourceLanguage};
use torvon_rules::{builtin_rules, Language, RuleSet, Severity};

/// Algorithm, family and severity of every finding of a C# method body.
type Row = (String, Option<Family>, Severity);

fn rows(body: &str) -> Vec<Row> {
    let set = builtin_rules().expect("the catalogue loads");
    let mut rules = set.for_languages(&[Language::Csharp]);
    rules.retain(|rule| rule.grammar.is_none());
    let engine = LanguageEngine::new(SourceLanguage::Csharp, &rules).expect("compiles");
    let source = format!(
        "using System.Security.Cryptography;\nclass A {{ void F(RSA rsa, ECDsa ec, byte[] d, RSASignaturePadding p) {{\n{body}\n}} }}\n"
    );
    let found = engine.analyze("A.cs", source.as_bytes(), &Limits::default());
    let mut rows: Vec<Row> = found
        .findings
        .into_iter()
        .map(|f| (f.algorithm, f.family, f.rule.severity))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn names(body: &str) -> Vec<String> {
    rows(body).into_iter().map(|(name, ..)| name).collect()
}

fn call(method: &str, hash: &str, padding: &str) -> String {
    format!("rsa.{method}(d, HashAlgorithmName.{hash}, {padding});")
}

#[test]
fn a_call_with_a_literal_padding_is_one_rsa_signature() {
    let cases = [
        ("SignData", "SHA1", "Pkcs1", "SHA1withRSA"),
        ("SignData", "SHA256", "Pkcs1", "SHA256withRSA"),
        ("SignData", "SHA1", "Pss", "SHA1withRSAandMGF1"),
        ("VerifyHash", "SHA384", "Pss", "SHA384withRSAandMGF1"),
        ("VerifyData", "MD5", "Pkcs1", "MD5withRSA"),
        ("SignHash", "SHA3_256", "Pkcs1", "SHA3-256withRSA"),
    ];
    for (method, hash, padding, name) in cases {
        let body = call(method, hash, &format!("RSASignaturePadding.{padding}"));
        let found = rows(&body);
        assert_eq!(
            found,
            [(name.to_string(), Some(Family::Rsa), Severity::High)],
            "{body}"
        );
    }
}

#[test]
fn a_qualified_padding_counts() {
    let body = call(
        "SignData",
        "SHA256",
        "System.Security.Cryptography.RSASignaturePadding.Pss",
    );
    assert_eq!(names(&body), ["SHA256withRSAandMGF1"]);
}

#[test]
fn without_a_literal_padding_rsa_is_not_inferred() {
    for body in [
        "ec.SignData(d, HashAlgorithmName.SHA256);",
        "rsa.SignData(d, HashAlgorithmName.SHA1, p);",
    ] {
        let found = rows(body);
        assert!(
            found
                .iter()
                .all(|(name, family, _)| !name.contains("RSA") && *family != Some(Family::Rsa)),
            "{body}: {found:?}"
        );
    }
}

#[test]
fn a_digest_used_elsewhere_is_still_reported() {
    let body = format!(
        "{}\nvar h = SHA1.Create();",
        call("SignData", "SHA1", "RSASignaturePadding.Pkcs1")
    );
    assert_eq!(names(&body), ["SHA1", "SHA1withRSA"]);
}

#[test]
fn a_hash_name_that_is_not_a_known_hash_never_reaches_the_asset() {
    for hash in [
        "SHA256FAKEDONOTUSEAAAAAAAAAAAAAAAAAAAAAAAA",
        "SHA256</*FAKE-DONOTUSE*/int>",
    ] {
        let body = call("SignData", hash, "RSASignaturePadding.Pkcs1");
        let found = names(&body);
        assert!(
            found
                .iter()
                .all(|name| !name.contains("DONOTUSE") && !name.contains("DO-NOT-USE")),
            "{found:?}"
        );
    }
}
