//! A serialized CBOM validates with the same validator and reads back equal.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::samples;

use samples::{fixed_stamp, sample_content, shuffled};
use torvon_cbom::{from_cbom_json, normalize, to_cbom_json, validate_cbom, CbomContent, Verdict};

#[test]
fn the_sample_cbom_validates_against_cyclonedx_1_6() {
    let text = to_cbom_json(&sample_content(), &fixed_stamp()).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
}

#[test]
fn an_empty_cbom_validates() {
    let text = to_cbom_json(&CbomContent::default(), &fixed_stamp()).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
}

#[test]
fn reading_back_gives_the_same_assets_and_findings() {
    let original = sample_content();
    let text = to_cbom_json(&original, &fixed_stamp()).expect("serialize");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(normalize(&read), normalize(&original));
}

#[test]
fn input_order_does_not_change_what_is_read_back() {
    let original = sample_content();
    let text = to_cbom_json(&shuffled(&original), &fixed_stamp()).expect("serialize");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(normalize(&read), normalize(&original));
}

#[test]
fn a_finding_that_points_nowhere_is_refused() {
    let mut content = sample_content();
    content.findings[0].asset = 99;
    assert!(to_cbom_json(&content, &fixed_stamp()).is_err());
}

#[test]
fn text_that_is_not_json_is_refused_without_quoting_it() {
    let error = from_cbom_json("FAKE-SECRET-DO-NOT-USE").expect_err("not JSON");
    assert!(!error.to_string().contains("FAKE"));
}
