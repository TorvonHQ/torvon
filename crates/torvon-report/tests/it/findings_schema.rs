//! The findings schema against the real output and against the values the code can write.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::path::Path;

use serde_json::Value;
use torvon_cbom::{
    AssetKind, Context, Family, IncompleteReason, Mode, PackageType, Pqc, Relation, Severity,
    Status, Track,
};
use torvon_detect::ScanSummary;
use torvon_report::{FindingsJsonReporter, Reporter};
use torvon_rules::Language;

use crate::report_fixture::{build, content, empty_rules, seed};
use crate::schema_check::{closing_keywords, id_of, published_errors, strict_errors, unlisted};

const SCHEMA: &str = include_str!("../../schemas/findings-v1.schema.json");
const ADDRESS: &str = "https://docs.torvon.io/schemas/findings/v1.json";

fn sample() -> Value {
    let items = [seed("JAVA-RSA", Severity::High, "java", "src/A.java", 7)];
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let text = FindingsJsonReporter.render(&report).expect("renders");
    serde_json::from_str(&text).expect("JSON")
}

#[test]
fn every_findings_golden_file_passes_the_schema() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/golden");
    let mut checked = 0;
    for entry in std::fs::read_dir(folder).expect("golden folder") {
        let path = entry.expect("entry").path();
        let name = path.to_string_lossy().into_owned();
        if !name.ends_with(".findings.json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("golden file");
        let document: Value = serde_json::from_str(&text).expect("JSON");
        let none = Vec::<String>::new();
        assert_eq!(published_errors(SCHEMA, &document), none, "{name}");
        assert_eq!(strict_errors(SCHEMA, &document), none, "{name}");
        assert_eq!(document["$schema"], ADDRESS, "{name}");
        checked += 1;
    }
    assert!(checked > 0, "no findings golden file");
}

#[test]
fn the_report_names_the_address_the_schema_has_as_id() {
    assert_eq!(sample()["$schema"], ADDRESS);
    assert_eq!(id_of(SCHEMA), ADDRESS);
}

#[test]
fn the_published_schema_accepts_an_unknown_field_and_value_and_the_strict_one_does_not() {
    let mut field = sample();
    field["findings"][0]["added"] = Value::Bool(true);
    let mut value = sample();
    value["findings"][0]["severity"] = Value::from("severe");
    for document in [field, value] {
        assert_eq!(published_errors(SCHEMA, &document), Vec::<String>::new());
        assert!(!strict_errors(SCHEMA, &document).is_empty());
    }
}

#[test]
fn the_published_schema_closes_nothing() {
    assert_eq!(closing_keywords(SCHEMA), Vec::<String>::new());
}

/// Each list of the schema and every value the code can write there.
fn written_values() -> Vec<(&'static str, Vec<&'static str>)> {
    macro_rules! all {
        ($name:ty) => {
            <$name>::ALL.iter().map(|value| value.as_str()).collect()
        };
    }
    vec![
        ("/$defs/severity", all!(Severity)),
        ("/$defs/context", all!(Context)),
        ("/$defs/finding/properties/asset", all!(AssetKind)),
        ("/$defs/finding/properties/mode", all!(Mode)),
        ("/$defs/finding/properties/pqc", all!(Pqc)),
        ("/$defs/finding/properties/family", all!(Family)),
        ("/$defs/finding/properties/track", all!(Track)),
        ("/$defs/finding/properties/status", all!(Status)),
        ("/$defs/library/properties/package_type", all!(PackageType)),
        ("/$defs/library/properties/relation", all!(Relation)),
        (
            "/properties/coverage/properties/incomplete/items/properties/reason",
            all!(IncompleteReason),
        ),
        (
            "/properties/coverage/properties/languages/items/properties/language",
            all!(Language),
        ),
        (
            "/properties/coverage/properties/no_post_quantum_detection/items",
            all!(Language),
        ),
    ]
}

#[test]
fn every_value_the_code_can_write_is_listed() {
    for (pointer, values) in written_values() {
        assert_eq!(
            unlisted(SCHEMA, pointer, values),
            Vec::<String>::new(),
            "{pointer}"
        );
    }
}
