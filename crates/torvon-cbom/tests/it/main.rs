//! Integration tests of `torvon-cbom`, linked as one binary.

#![allow(clippy::expect_used, clippy::unwrap_used)] // integration tests fail loudly

mod contract_shape;
mod endpoint_place;
mod library_components;
mod mapping_shape;
mod pqc_mapping;
mod reproducible;
mod round_trip;
mod samples;
mod validate_fixtures;
