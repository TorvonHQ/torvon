//! Which language a path is, and the tree-sitter grammar for it.
//!
//! Boundary: names and grammars. No parsing of files, no rules.

mod config_names;
mod grammar;
mod source_language;

pub(crate) use config_names::patterns as config_name_patterns;
pub use grammar::{grammar, helper_patterns};
pub use source_language::{PathKind, SourceLanguage};
