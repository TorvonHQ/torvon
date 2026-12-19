//! The terminator properties of the key exchange component (FR-015, FR-016).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use scripted::{fixture, scan, Scripted};
use torvon_cbom::{to_cbom_json, BuildStamp};
use torvon_endpoint::{
    builtin_groups, builtin_taxonomy, to_cbom, ProbeResult, Terminator, TerminatorKind,
};

fn text_of(result: ProbeResult) -> String {
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let content = to_cbom(&[result], &table, &taxonomy).expect("content");
    let stamp = BuildStamp::fixed(1, "0.0.0").expect("a stamp");
    to_cbom_json(&content, &stamp).expect("serialize")
}

fn has(text: &str, name: &str, value: &str) -> bool {
    text.contains(&format!("{{\"name\":\"{name}\",\"value\":\"{value}\"}}"))
}

#[test]
fn a_recognized_cdn_says_the_origin_was_not_measured() {
    let mut result = scan(&Scripted::new(fixture("hybrid")));
    result.terminator = Terminator::Recognized {
        provider: "Vercel".to_string(),
        kind: TerminatorKind::Cdn,
        evidence: vec!["vercel-san".to_string()],
    };
    let text = text_of(result);
    assert!(has(&text, "torvon:terminator", "Vercel"));
    assert!(has(&text, "torvon:terminator-kind", "cdn"));
    assert!(has(&text, "torvon:terminator-evidence:0", "vercel-san"));
    assert!(has(&text, "torvon:origin-not-measured", "true"));
}

#[test]
fn an_unrecognized_one_is_unknown_and_claims_nothing() {
    let text = text_of(scan(&Scripted::new(fixture("hybrid"))));
    assert!(has(&text, "torvon:terminator", "unknown"));
    assert!(!text.contains("torvon:terminator-kind"));
    assert!(!text.contains("torvon:origin-not-measured"));
}
