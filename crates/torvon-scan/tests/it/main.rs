//! Integration tests of `torvon-scan`, linked as one binary.

#![allow(clippy::expect_used)] // integration tests fail loudly

mod fault;
mod help;
mod no_certificate_material;
mod progress_choice;
mod report_golden;
mod report_support;
mod rules_list;
mod scan_config;
mod scan_config_redaction;
mod scan_csharp;
mod scan_endpoint_args;
mod scan_endpoint_cli;
mod scan_exit;
mod scan_flags;
mod scan_formats;
mod scan_formats_agreement;
mod scan_formats_guarantees;
mod scan_formats_speed;
mod scan_javascript;
mod scan_manifests;
mod scan_manifests_incomplete;
mod scan_output;
mod scan_pqc_line;
mod scan_progress;
mod scan_progress_speed;
mod scan_target;
mod scan_terraform;
mod scan_text;
mod scan_typescript;
mod scan_verbose;
mod streams;
mod successful_stdout;
mod torvon_command;
mod tty_progress;
mod usage_errors;
mod validate;
mod version;
