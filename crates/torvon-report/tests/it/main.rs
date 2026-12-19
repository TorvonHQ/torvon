//! Integration tests of `torvon-report`, linked as one binary.

#![allow(clippy::expect_used)] // integration tests fail loudly

mod endpoint_golden;
mod findings_json;
mod html;
mod libraries;
mod model;
mod page_structure;
mod pqc;
mod report_fixture;
mod sarif;
mod sarif_golden;
