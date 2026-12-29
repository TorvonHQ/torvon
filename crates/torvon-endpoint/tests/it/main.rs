//! Integration tests of `torvon-endpoint`, linked as one binary.

#![allow(clippy::expect_used)] // integration tests fail loudly

mod certificate_findings;
mod certificate_info;
mod chain_path;
mod der;
mod groups_load;
mod not_measured;
mod p256_ca;
mod probe_plan;
mod public_trust;
mod sanitise;
mod scripted;
mod target_file;
mod target_parse;
mod target_sort;
mod taxonomy_classify;
mod taxonomy_load;
mod terminator;
mod to_cbom_cert;
mod to_cbom_kx;
mod to_cbom_terminator;
mod transport_failure;
