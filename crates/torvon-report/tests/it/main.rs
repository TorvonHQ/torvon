//! Integration tests of `torvon-report`, linked as one binary.

#![allow(clippy::expect_used)] // integration tests fail loudly

mod endpoint_fixture;
mod endpoint_golden;
mod endpoint_html;
mod endpoint_overview;
mod endpoint_schema;
mod endpoint_text;
mod findings_json;
mod findings_schema;
mod html;
mod libraries;
mod model;
mod page_structure;
mod pqc;
mod repo_text;
mod report_fixture;
mod sarif;
mod sarif_golden;
mod schema_check;
