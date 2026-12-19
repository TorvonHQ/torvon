//! Reproducible output: same content, same bytes, whatever the input order.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::samples;

use samples::{fixed_stamp, sample_content, shuffled};
use serde_json::Value;
use torvon_cbom::{to_cbom_json, BuildStamp};

fn serialize(content: &torvon_cbom::CbomContent, stamp: &BuildStamp) -> String {
    to_cbom_json(content, stamp).expect("serialize")
}

fn without_serial(text: &str) -> Value {
    let mut document: Value = serde_json::from_str(text).expect("JSON");
    document
        .as_object_mut()
        .expect("object")
        .remove("serialNumber");
    document
}

#[test]
fn two_runs_give_byte_identical_output() {
    let content = sample_content();
    assert_eq!(
        serialize(&content, &fixed_stamp()),
        serialize(&content, &fixed_stamp())
    );
}

#[test]
fn input_order_does_not_change_the_bytes() {
    let content = sample_content();
    assert_eq!(
        serialize(&content, &fixed_stamp()),
        serialize(&shuffled(&content), &fixed_stamp())
    );
}

#[test]
fn the_serial_is_derived_from_the_content() {
    let content = sample_content();
    let mut changed = content.clone();
    changed.findings[0].rule_id = "OTHER-RULE".to_string();
    let first = serialize(&content, &fixed_stamp());
    let second = serialize(&changed, &fixed_stamp());
    let serial = |text: &str| {
        let document: Value = serde_json::from_str(text).expect("JSON");
        document["serialNumber"]
            .as_str()
            .expect("serial")
            .to_string()
    };
    assert_ne!(serial(&first), serial(&second));
    assert_eq!(serial(&first), serial(&serialize(&content, &fixed_stamp())));
}

#[test]
fn the_timestamp_is_the_source_date_epoch() {
    let stamp = BuildStamp::from_source_date_epoch("1", "0.0.0").expect("valid epoch");
    let text = serialize(&sample_content(), &stamp);
    let document: Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(document["metadata"]["timestamp"], "1970-01-01T00:00:01Z");
}

#[test]
fn a_random_stamp_changes_the_serial_and_nothing_else() {
    let content = sample_content();
    let first = serialize(
        &content,
        &BuildStamp::random(1, [1; 16], "0.0.0").expect("valid"),
    );
    let second = serialize(
        &content,
        &BuildStamp::random(1, [2; 16], "0.0.0").expect("valid"),
    );
    assert_ne!(first, second);
    assert_eq!(without_serial(&first), without_serial(&second));
}

#[test]
fn the_output_ends_with_one_newline_and_is_compact() {
    let text = serialize(&sample_content(), &fixed_stamp());
    assert!(text.ends_with("}\n"));
    assert_eq!(text.matches('\n').count(), 1);
}
