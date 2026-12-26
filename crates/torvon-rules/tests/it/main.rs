//! Integration tests of `torvon-rules`, linked as one binary.

#![allow(clippy::expect_used, clippy::unwrap_used)] // integration tests fail loudly

mod bouncycastle_names;
mod catalogue;
mod loader_config_grammar;
mod loader_declaration;
mod loader_extended_invalid;
mod loader_extended_valid;
mod loader_hostile;
mod loader_invalid;
mod loader_library;
mod loader_names;
mod loader_pqc;
mod loader_valid;
mod previous_rules_unchanged;
mod toml_samples;
