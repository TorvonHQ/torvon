//! From raw findings to the CBOM contract.
//!
//! Boundary: analyzed files in, `CbomContent` out. No engine, no threads.

mod cbom_assembly;
mod library_assembly;
mod rule_values;

pub use cbom_assembly::assemble;
pub use rule_values::severity as contract_severity;
