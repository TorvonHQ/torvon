//! Integration tests of `torvon-detect`, linked as one binary.

#![allow(clippy::expect_used)] // integration tests fail loudly

mod algorithm_variant;
mod attribution;
mod catalogue_parity;
mod config_scope_names;
mod config_skip_naming;
mod determinism;
mod engine_csharp;
mod engine_java;
mod engine_ts;
mod golden;
mod hostile_terraform;
mod hostile_tree;
mod hostile_tree_config;
mod hostile_tree_csharp;
mod hostile_ts_rules;
mod import_gate;
mod language_counts;
mod library_rules_ts;
mod manifests_dotnet;
mod manifests_gradle;
mod manifests_hostile;
mod manifests_maven;
mod manifests_npm;
mod manifests_review;
mod one_finding_per_value;
mod oracle;
mod pqc;
mod prefilter;
mod queries_compile;
mod read_only_target;
mod redaction;
mod redaction_config;
mod redaction_csharp;
mod scan_javascript;
mod scan_profile;
mod scan_progress;
mod scan_speed;
mod scan_terraform;
mod scan_tree;
mod support;
mod terraform_provider;
mod ts_js_twins;
