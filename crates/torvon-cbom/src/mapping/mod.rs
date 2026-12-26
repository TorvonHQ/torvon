//! Converts the contract to a `CycloneDX` document and back.
//!
//! Boundary: pure conversion. No file access, no clock, no randomness (those enter
//! through `BuildStamp`). Checking a document against the schema is `validation/`, not this.

mod crypto_properties;
mod from_document;
mod library_component;
mod ordering;
mod property_list;
mod read_coverage;
mod read_finding;
mod read_library;
mod to_document;

pub use from_document::{contract_version_of, from_cbom_json, from_document, ReadError};
pub use ordering::normalize;
pub use to_document::to_cbom_json;
