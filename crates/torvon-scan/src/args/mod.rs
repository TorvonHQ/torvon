//! Command line definitions only: no behavior lives here.

pub mod choices;
pub mod rules_list;
pub mod scan_endpoint;
pub mod scan_repo;
pub mod validate;

use crate::help_text;
use clap::{Args, Parser, Subcommand};
use rules_list::RulesListArgs;
use scan_endpoint::ScanEndpointArgs;
use scan_repo::ScanRepoArgs;
use validate::ValidateArgs;

/// The `torvon` command line.
#[derive(Debug, Parser)]
#[command(
    name = "torvon",
    about = "Find quantum-vulnerable cryptography in source code and emit a CycloneDX 1.6 CBOM",
    after_help = help_text::ROOT_AFTER,
    subcommand_required = true,
    arg_required_else_help = true
)]
pub struct Cli {
    /// Options accepted by every command.
    #[command(flatten)]
    pub global: GlobalOptions,

    /// The command to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Options accepted by every command.
#[derive(Debug, Clone, Copy, Args)]
pub struct GlobalOptions {
    /// Disable ANSI colors (also honored: `NO_COLOR`, non-TTY output).
    #[arg(
        long,
        global = true,
        help_heading = "Global options",
        help = "Disable ANSI colors (also honored: NO_COLOR, non-TTY output)"
    )]
    pub no_color: bool,

    /// Print only the requested output and errors.
    #[arg(short, long, global = true, help_heading = "Global options")]
    pub quiet: bool,
}

/// Top-level commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Scan a source for cryptographic assets.
    #[command(
        about = "Scan a source for cryptographic assets",
        subcommand_required = true,
        arg_required_else_help = true
    )]
    Scan {
        /// What to scan.
        #[command(subcommand)]
        source: ScanSource,
    },
    /// Validate a CBOM file against the `CycloneDX` 1.6 schema.
    #[command(
        about = "Validate a CBOM file against the CycloneDX 1.6 schema",
        after_help = help_text::VALIDATE_AFTER
    )]
    Validate(ValidateArgs),
    /// Inspect the detection rules built into this binary.
    #[command(subcommand_required = true, arg_required_else_help = true)]
    Rules {
        /// What to do with the rules.
        #[command(subcommand)]
        action: RulesAction,
    },
    /// Inspect the languages the scan accepts.
    #[command(subcommand_required = true, arg_required_else_help = true)]
    Langs {
        /// What to do with the languages.
        #[command(subcommand)]
        action: LangsAction,
    },
}

/// Sources that `scan` can read.
#[derive(Debug, Subcommand)]
pub enum ScanSource {
    /// Scan a local repository checkout.
    #[command(after_help = help_text::SCAN_REPO_AFTER)]
    Repo(ScanRepoArgs),
    /// Check the key exchange and certificates of TLS endpoints.
    #[command(after_help = help_text::SCAN_ENDPOINT_AFTER)]
    Endpoint(ScanEndpointArgs),
}

/// Actions on the accepted languages.
#[derive(Debug, Subcommand)]
pub enum LangsAction {
    /// List the values `--lang` accepts, one per line.
    List,
}

/// Actions on the built-in rules.
#[derive(Debug, Subcommand)]
pub enum RulesAction {
    /// List built-in rules (a table on a terminal, TAB-separated lines when piped).
    List(RulesListArgs),
}
