//! The matching engine: the rules of a language compiled once, run over one file at a time.
//!
//! Boundary: bytes of one file in, findings out. No filesystem, no threads, no CBOM. The text
//! of a file never leaves this folder except through `text_guard`.

mod bounded_parse;
mod comment_mask;
mod engine_error;
mod family_resolver;
mod file_matcher;
mod finding_record;
mod found;
mod hybrid_kem;
mod import_gate;
mod language_engine;
mod limits;
mod line_index;
mod literal_kinds;
mod match_capture;
mod query_rule;
mod query_run;
mod query_text;
mod rule_context;
mod site_dedup;
mod terraform;
mod text_guard;
mod value_resolver;
mod variant_resolver;
mod whole_name;

pub use bounded_parse::parse_within;
pub use engine_error::EngineError;
pub use found::{severity_of, FileAnalysis, RawFinding};
pub use language_engine::LanguageEngine;
pub use limits::{FileClock, Limits, DEFAULT_FILE_MATCHES, DEFAULT_FILE_TIME};
