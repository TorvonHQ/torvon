//! Runs the embedded `CycloneDX` 1.6 schema and turns each error into a `Violation`.
//!
//! The validator's own message quotes the offending value, so it is dropped: the
//! text comes from the error kind alone (`message.rs`).

use super::message::{self, safe_pointer};
use super::schema_registry::bom_validator;
use super::verdict::Violation;
use jsonschema::error::ValidationErrorKind as Kind;
use serde_json::Value;

/// Most schema errors turned into violations for one document. The validator itself reports
/// every error; this bounds the extra strings built here, so a hostile document cannot make
/// that cost grow with its size.
const MAX_ERRORS_KEPT: usize = 10_000;

/// Schema violations of `document` (at most `MAX_ERRORS_KEPT`), sorted by pointer, without duplicates.
pub fn check(document: &Value) -> Vec<Violation> {
    let Some(validator) = bom_validator() else {
        return vec![Violation::new("", "embedded schema could not be compiled")];
    };
    let mut violations: Vec<Violation> = validator
        .iter_errors(document)
        .take(MAX_ERRORS_KEPT)
        .map(|error| {
            Violation::new(
                safe_pointer(error.instance_path().as_str()),
                text_for(error.kind()),
            )
        })
        .collect();
    violations.sort_by(|a, b| a.pointer.cmp(&b.pointer));
    violations.dedup();
    violations
}

/// The fixed message for a kind of error. Only names that come from the schema are added.
fn text_for(kind: &Kind) -> String {
    match kind {
        Kind::Required { property } => match property.as_str() {
            Some(name) => format!("{}: {name}", message::MISSING_PROPERTY),
            None => message::MISSING_PROPERTY.to_string(),
        },
        Kind::Type { .. } => message::WRONG_TYPE.to_string(),
        Kind::Enum { .. } | Kind::Constant { .. } => message::NOT_ALLOWED_VALUE.to_string(),
        Kind::AdditionalProperties { .. } | Kind::UnevaluatedProperties { .. } => {
            message::UNEXPECTED_PROPERTY.to_string()
        }
        Kind::Pattern { .. } | Kind::Format { .. } => message::PATTERN_MISMATCH.to_string(),
        Kind::Minimum { .. }
        | Kind::Maximum { .. }
        | Kind::ExclusiveMinimum { .. }
        | Kind::ExclusiveMaximum { .. }
        | Kind::MultipleOf { .. }
        | Kind::MinLength { .. }
        | Kind::MaxLength { .. }
        | Kind::MinItems { .. }
        | Kind::MaxItems { .. }
        | Kind::MinProperties { .. }
        | Kind::MaxProperties { .. } => message::OUT_OF_RANGE.to_string(),
        _ => message::RULE_BROKEN.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::check;
    use serde_json::json;

    fn valid() -> serde_json::Value {
        json!({"bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1})
    }

    #[test]
    fn a_minimal_document_has_no_violation() {
        assert!(check(&valid()).is_empty());
    }

    #[test]
    fn a_wrong_type_is_located_without_its_value() {
        let mut doc = valid();
        doc["version"] = json!("FAKE-SECRET-DO-NOT-USE");
        let found = check(&doc);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].pointer, "/version");
        assert!(!found[0].message.contains("FAKE"));
    }

    #[test]
    fn a_missing_required_property_names_it() {
        let found = check(&json!({"bomFormat": "CycloneDX", "version": 1}));
        assert!(found.iter().any(|v| v.message.ends_with("specVersion")));
    }

    #[test]
    fn an_unexpected_property_is_flagged_without_its_name() {
        let mut doc = valid();
        doc["FAKE-SECRET-DO-NOT-USE"] = json!(1);
        let found = check(&doc);
        assert!(found.iter().all(|v| !v.message.contains("FAKE")));
        assert!(!found.is_empty());
    }
}
