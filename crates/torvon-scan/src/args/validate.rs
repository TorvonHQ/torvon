//! Arguments of `torvon validate`.

use clap::Args;
use std::path::PathBuf;

/// Options of `validate`.
#[derive(Debug, Clone, Args)]
pub struct ValidateArgs {
    /// CBOM JSON file to validate ('-' reads stdin).
    #[arg(value_name = "FILE")]
    pub file: PathBuf,
}
