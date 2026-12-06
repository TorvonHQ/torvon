//! `pqc` and `family` from the rule to the finding.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::path::Path;

use torvon_cbom::{Family, Pqc};
use torvon_detect::{Limits, TreeSitterDetector};
use torvon_rules::{builtin_rules, FamilyRule, RuleSet};
use torvon_vfs::read_file;

fn detector() -> TreeSitterDetector {
    let set = builtin_rules().expect("the catalogue loads");
    TreeSitterDetector::new(&set).expect("the rules compile")
}

fn families(name: &str, source: &str) -> Vec<(String, String, Option<Family>)> {
    let found = detector()
        .analyze_bytes(name, source.as_bytes(), &Limits::default())
        .expect("analyzed");
    found
        .findings
        .iter()
        .map(|f| (f.rule.id.clone(), f.algorithm.clone(), f.family))
        .collect()
}

#[test]
fn every_finding_of_a_vulnerable_rule_has_a_family_and_no_other_has() {
    let set = builtin_rules().expect("the catalogue loads");
    let detector = detector();
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus");
    for rule in set.rules().iter().filter(|rule| rule.grammar.is_none()) {
        let mut known = false;
        for path in &rule.positive {
            let bytes = read_file(&corpus.join(path), 1024 * 1024).expect("readable");
            let found = detector
                .analyze_bytes(path, &bytes, &Limits::default())
                .expect("analyzed");
            for finding in found.findings.iter().filter(|f| f.rule.id == rule.id) {
                assert_eq!(
                    finding.family.is_some(),
                    rule.pqc == Pqc::Vulnerable,
                    "{path}"
                );
                known |= finding.family != Some(Family::Unknown);
            }
        }
        // A table that names no family anywhere in its own corpus is probably misspelled.
        if matches!(rule.family, Some(FamilyRule::ByName(_))) {
            assert!(known, "{}", rule.id);
        }
    }
}

#[test]
fn the_family_follows_the_name_and_is_unknown_without_proof() {
    let java = r#"import javax.crypto.*; import java.security.*;
class A {
  void m() throws Exception {
    KeyPairGenerator.getInstance("EC");
    Signature.getInstance("SHA256withRSA");
    Cipher.getInstance("DHIES");
  }
}"#;
    let found = families("A.java", java);
    let family = |name: &str| {
        found
            .iter()
            .find(|(_, algorithm, _)| algorithm == name)
            .and_then(|(_, _, family)| *family)
    };
    assert_eq!(family("EC"), Some(Family::EllipticCurve));
    assert_eq!(family("SHA256withRSA"), Some(Family::Rsa));
    assert_eq!(family("DHIES"), Some(Family::Unknown));
}

#[test]
fn a_bare_hash_given_to_another_object_is_found_but_not_marked() {
    let source = r#"import crypto from "crypto";
checksum.verify("sha256", file);
checksum.verify("md5", file);
crypto.sign("sha256", data, key);
"#;
    let found = families("a.ts", source);
    let rules: Vec<_> = found
        .iter()
        .map(|(rule, _, f)| (rule.as_str(), *f))
        .collect();
    assert_eq!(
        rules,
        [
            ("signature-bare-hash-ts", None),
            ("signature-bare-weak-hash-ts", None),
            ("signature-quantum-vulnerable-ts", Some(Family::Unknown)),
        ]
    );
}

#[test]
fn the_long_java_signature_names_are_marked_with_their_family() {
    let names = [
        ("SHA512/224withRSA", Family::Rsa),
        ("SHA512/256withRSA", Family::Rsa),
        ("SHA1withECDSAinP1363Format", Family::EllipticCurve),
        ("SHA1withDSAinP1363Format", Family::Dsa),
        ("MD5andSHA1withRSA", Family::Rsa),
    ];
    for (name, family) in names {
        let source = format!(
            "import java.security.*; class A {{ void m() throws Exception {{              Signature.getInstance(\"{name}\"); }} }}"
        );
        let found = families("A.java", &source);
        assert!(
            found
                .iter()
                .any(|(rule, _, f)| rule.starts_with("signature-") && *f == Some(family)),
            "{name}: {found:?}"
        );
    }
}

#[test]
fn a_csharp_signature_with_sha1_is_counted_once() {
    let source = "class A { void M() { rsa.SignData(d, HashAlgorithmName.SHA1, p); } }";
    let found = families("A.cs", source);
    let marked = found.iter().filter(|(_, _, f)| f.is_some()).count();
    assert_eq!(marked, 1, "{found:?}");
}
