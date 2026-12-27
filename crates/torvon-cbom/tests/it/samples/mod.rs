//! Sample assets and findings shared by the contract tests.
#![allow(clippy::expect_used)] // test helpers fail loudly when a sample is malformed
#![allow(dead_code)] // each test file uses a different part of the samples

use torvon_cbom::{
    AssetKind, BuildStamp, CbomContent, Context, CryptoAsset, Finding, Location, Pqc, Primitive,
    Severity, Status, Track,
};

/// A stamp that makes output reproducible.
pub fn fixed_stamp() -> BuildStamp {
    BuildStamp::fixed(1, "0.0.0").expect("valid instant")
}

fn asset(
    kind: AssetKind,
    algorithm: &str,
    primitive: Primitive,
    key_size: Option<u32>,
    places: &[(&str, Option<u32>)],
) -> CryptoAsset {
    let locations = places
        .iter()
        .map(|(file, line)| Location::new(*file, *line))
        .collect();
    CryptoAsset::new(kind, algorithm, primitive, key_size, locations).expect("valid sample asset")
}

fn finding(asset: usize, rule: &str, track: Track, file: &str, line: Option<u32>) -> Finding {
    Finding {
        name_as_written: None,
        asset,
        rule_id: rule.to_string(),
        track: Some(track),
        severity: Severity::High,
        status: Some(match track {
            Track::A => Status::CollectableToday,
            Track::B => Status::LongLivedForgeable,
        }),
        language: "java".to_string(),
        place: Location::new(file, line).into(),
        recommendation: "Plan a migration to a post-quantum algorithm.".to_string(),
        context: Context::Main,
        pqc: Pqc::NotFlagged,
        family: None,
    }
}

/// Assets of every kind and findings of both tracks, one without a line.
pub fn sample_content() -> CbomContent {
    CbomContent {
        assets: vec![
            asset(
                AssetKind::Algorithm,
                "RSA",
                Primitive::Pke,
                Some(2048),
                &[("src/A.java", Some(12)), ("src/B.java", Some(30))],
            ),
            asset(
                AssetKind::Algorithm,
                "ECDSA",
                Primitive::Signature,
                None,
                &[("cmd/main.go", Some(7))],
            ),
            asset(
                AssetKind::Certificate,
                "X.509",
                Primitive::Unknown,
                Some(2048),
                &[("certs/server.pem", None)],
            ),
            asset(
                AssetKind::Key,
                "RSA",
                Primitive::Unknown,
                Some(1024),
                &[("keys/id_rsa", None)],
            ),
        ],
        findings: vec![
            finding(0, "JAVA-RSA-KEX", Track::A, "src/A.java", Some(12)),
            finding(0, "JAVA-RSA-SIG", Track::B, "src/B.java", Some(30)),
            finding(1, "GO-ECDSA", Track::B, "cmd/main.go", Some(7)),
            finding(2, "CERT-RSA", Track::B, "certs/server.pem", None),
            finding(3, "KEY-RSA-WEAK", Track::B, "keys/id_rsa", None),
        ],
        libraries: Vec::new(),
        coverage: None,
    }
}

/// The same content with assets and findings in another order.
pub fn shuffled(content: &CbomContent) -> CbomContent {
    let count = content.assets.len();
    let assets = content.assets.iter().rev().cloned().collect();
    let findings = content
        .findings
        .iter()
        .rev()
        .map(|finding| Finding {
            name_as_written: None,
            asset: count - 1 - finding.asset,
            ..finding.clone()
        })
        .collect();
    CbomContent {
        assets,
        findings,
        libraries: Vec::new(),
        coverage: content.coverage.clone(),
    }
}
