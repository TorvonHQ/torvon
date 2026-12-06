//! Validation of a CBOM document: bytes in, a `Verdict` out.
//!
//! Boundary: no file access, no printing, no network. Reading the input and showing
//! the verdict belong to `torvon-vfs` and `torvon-scan`.

mod coverage_check;
mod finding_group_check;
mod input_text;
mod message;
mod property_value;
mod schema_check;
mod schema_registry;
mod spec_version_check;
mod torvon_property_check;
mod verdict;

pub use verdict::{InputProblem, Verdict, Violation, MAX_VIOLATIONS};

/// Largest CBOM the validator is asked to read, in bytes (32 MiB).
pub const MAX_CBOM_BYTES: usize = 32 * 1024 * 1024;

/// Checks a CBOM document against `CycloneDX` 1.6 and the `torvon:` property rules.
///
/// Violations of the version, the schema and the `torvon:` rules are collected
/// together and listed in document order.
pub fn validate_cbom(bytes: &[u8]) -> Verdict {
    let document = match input_text::parse_json(bytes) {
        Ok(document) => document,
        Err(problem) => return Verdict::Unreadable(problem),
    };
    let mut violations: Vec<Violation> = spec_version_check::check(&document).into_iter().collect();
    violations.extend(schema_check::check(&document));
    violations.extend(torvon_property_check::check(&document));
    violations.sort_by(|a, b| a.pointer.cmp(&b.pointer));
    Verdict::from_violations(violations)
}
