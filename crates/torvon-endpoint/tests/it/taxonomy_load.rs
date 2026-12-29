//! The taxonomy: the rows of FR-010, their severities and what their texts may say.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::path::Path;

use torvon_cbom::Severity;
use torvon_endpoint::{builtin_taxonomy, parse_taxonomy, TaxonomyClass};

fn classes() -> Vec<TaxonomyClass> {
    builtin_taxonomy()
        .expect("the taxonomy loads")
        .classes()
        .to_vec()
}

#[test]
fn every_row_is_listed_most_severe_first_with_its_severity() {
    let found: Vec<(String, Severity)> =
        classes().into_iter().map(|c| (c.id, c.severity)).collect();
    let expected = [
        ("kx-rsa-key-transport", Severity::Critical),
        ("cert-weak-key", Severity::Critical),
        ("kx-classical-only", Severity::High),
        ("kx-mlkem-not-negotiated", Severity::High),
        ("kx-large-client-hello", Severity::High),
        ("cert-p256-issuer", Severity::High),
        ("cert-weak-signature", Severity::High),
        ("cert-expired", Severity::High),
        ("cert-name-mismatch", Severity::High),
        ("cert-bad-signature", Severity::High),
        ("kx-legacy-protocol", Severity::Medium),
        ("cert-classical-key", Severity::Medium),
        ("cert-p256-upper-ca", Severity::Medium),
        ("cert-untrusted-issuer", Severity::Medium),
        ("kx-hybrid-mlkem", Severity::Informational),
        ("kx-pure-mlkem", Severity::Informational),
        ("cert-post-quantum-key", Severity::Informational),
    ];
    assert_eq!(found, expected.map(|(id, s)| (id.to_string(), s)));
}

#[test]
fn every_fix_is_one_sentence_without_dates_products_or_claims() {
    const CLAIMS: [&str; 5] = ["deadline", "mandate", "required by", "regulation", "by 20"];
    const PRODUCTS: [&str; 6] = ["nginx", "apache", "cloudflare", "openssl", "iis", "envoy"];
    for class in classes() {
        let fix = class.fix.to_ascii_lowercase();
        assert!(fix.ends_with('.'), "{}", class.id);
        assert!(!fix.trim_end_matches('.').contains(". "), "{}", class.id);
        let words: Vec<&str> = fix.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        let is_year = |w: &&str| w.len() == 4 && w.starts_with("20") && w.parse::<u16>().is_ok();
        // 2048 is a key size, not a year.
        let is_year = |w: &&str| *w != "2048" && is_year(w);
        assert!(!words.iter().any(is_year), "{}", class.id);
        assert!(!words.contains(&"fine"), "{}", class.id);
        assert!(!PRODUCTS.iter().any(|p| words.contains(p)), "{}", class.id);
        let text = format!("{fix} {} {} {}", class.note, class.title, class.why);
        let text = text.to_ascii_lowercase();
        assert!(!CLAIMS.iter().any(|c| text.contains(c)), "{}", class.id);
    }
}

#[test]
fn the_rows_say_what_the_contract_asks_of_them() {
    let taxonomy = builtin_taxonomy().expect("the taxonomy loads");
    assert!(
        taxonomy.class("kx-deprecated-draft").is_none(),
        "the draft is never probed"
    );
    let pure = taxonomy.class("kx-pure-mlkem").expect("pure row");
    assert!(pure.note.is_empty());
    let classical = taxonomy.class("kx-classical-only").expect("classical row");
    assert!(classical.fix.contains("TLS 1.3") && classical.fix.contains("ML-KEM"));
}

#[test]
fn every_first_release_row_has_a_positive_and_a_negative_fixture() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/endpoint/probe");
    let fixtures: Vec<String> = std::fs::read_dir(folder)
        .expect("fixture folder")
        .map(|entry| std::fs::read_to_string(entry.expect("entry").path()).expect("fixture"))
        .collect();
    // The `cert-` classes have their fixtures in `corpus/endpoint/certificate/`.
    let key_exchange = |c: &&TaxonomyClass| c.id.starts_with("kx-");
    for class in classes().iter().filter(key_exchange) {
        let quoted = format!("\"{}\"", class.id);
        let has = |key: &str| {
            fixtures.iter().any(|text| {
                text.lines()
                    .any(|line| line.starts_with(key) && line.contains(&quoted))
            })
        };
        assert!(
            has("expect_class") || has("expect_also"),
            "{} positive",
            class.id
        );
        assert!(has("absent_classes"), "{} negative", class.id);
    }
}

#[test]
fn a_malformed_taxonomy_is_refused() {
    let row = |id: &str, severity: &str| {
        format!(
            "[[class]]\nid = \"{id}\"\nrow = \"r\"\nseverity = \"{severity}\"\nfix = \"f.\"\nnote = \"\"\n\
             title = \"t\"\nwhy = \"w.\"\n"
        )
    };
    assert!(parse_taxonomy(&row("a", "high")).is_ok());
    assert!(parse_taxonomy(&row("a", "urgent")).is_err());
    assert!(parse_taxonomy(&format!(
        "{}{}",
        row("a", "high"),
        row("a", "informational")
    ))
    .is_err());
    assert!(parse_taxonomy(&format!(
        "{}{}",
        row("a", "informational"),
        row("b", "high")
    ))
    .is_err());
}

#[test]
fn every_class_says_why_it_matters_and_links_over_https() {
    // These say something a client does today, so there is no document to point at.
    const UNSOURCED: [&str; 5] = [
        "cert-weak-key",
        "cert-expired",
        "cert-name-mismatch",
        "cert-bad-signature",
        "cert-untrusted-issuer",
    ];
    for class in classes() {
        assert!(!class.title.is_empty(), "{}", class.id);
        assert!(class.why.ends_with('.'), "{}", class.id);
        let unsourced = UNSOURCED.contains(&class.id.as_str());
        assert_eq!(class.references.is_empty(), unsourced, "{}", class.id);
        for reference in &class.references {
            assert!(!reference.label.is_empty(), "{}", class.id);
            assert!(reference.url.starts_with("https://"), "{}", class.id);
        }
    }
}
