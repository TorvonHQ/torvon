//! Arguments of `torvon scan repo`.

use super::choices::{FailOn, Format, Lang, DEFAULT_FAIL_ON};
use clap::Args;
use std::path::PathBuf;

/// `--max-file-size` when not given.
pub const DEFAULT_MAX_FILE_SIZE: &str = "2MiB";
/// `--max-depth` when not given.
pub const DEFAULT_MAX_DEPTH: u32 = 32;
/// `--file-timeout` when not given.
pub const DEFAULT_FILE_TIMEOUT: &str = "5s";
/// `--max-matches` when not given.
pub const DEFAULT_MAX_MATCHES: u32 = 10_000;

/// Options of `scan repo`.
#[derive(Debug, Clone, Args)]
// Each bool is an independent command line flag.
#[allow(clippy::struct_excessive_bools)]
pub struct ScanRepoArgs {
    /// Directory to scan (a repository checkout).
    #[arg(value_name = "PATH")]
    pub path: PathBuf,

    /// Output format(s); repeat or comma-separate [default: text on a terminal, else cbom].
    #[arg(
        short,
        long,
        value_name = "FORMAT",
        value_delimiter = ',',
        env = "TORVON_FORMAT"
    )]
    pub format: Vec<Format>,

    /// Directory for output files (created if missing).
    #[arg(short, long, value_name = "DIR", env = "TORVON_OUT")]
    pub out: Option<PathBuf>,

    /// Exit 1 when a finding has at least this severity.
    #[arg(
        long,
        value_name = "LEVEL",
        env = "TORVON_FAIL_ON",
        default_value = DEFAULT_FAIL_ON
    )]
    pub fail_on: FailOn,

    /// Restrict the scan to these languages (default: all).
    #[arg(
        short,
        long,
        value_name = "LANGS",
        value_delimiter = ',',
        env = "TORVON_LANG"
    )]
    pub lang: Vec<Lang>,

    /// Skip paths matching this glob, in addition to the default excludes.
    #[arg(short = 'x', long, value_name = "GLOB")]
    pub exclude: Vec<String>,

    /// Do not skip `.git`, `.terraform`, `node_modules`, `vendor`, `target`, `bin`, `obj`.
    #[arg(
        long,
        help = "Do not skip .git, .terraform, node_modules, vendor, target, bin, obj"
    )]
    pub no_default_excludes: bool,

    /// Skip files larger than this (a source file is listed as incomplete).
    #[arg(long, value_name = "SIZE", default_value = DEFAULT_MAX_FILE_SIZE)]
    pub max_file_size: String,

    /// Do not descend deeper than this many directory levels.
    #[arg(long, value_name = "N", default_value_t = DEFAULT_MAX_DEPTH)]
    pub max_depth: u32,

    /// Time allowed for parsing and matching one file (reported as incomplete when reached).
    #[arg(long, value_name = "DURATION", default_value = DEFAULT_FILE_TIMEOUT)]
    pub file_timeout: String,

    /// Matches kept from one file (the file is reported as incomplete when reached).
    #[arg(long, value_name = "N", default_value_t = DEFAULT_MAX_MATCHES)]
    pub max_matches: u32,

    /// Also list informational findings and declared libraries in the SARIF file.
    #[arg(long)]
    pub sarif_inventory: bool,

    /// Exit 1 when any source file or folder was not fully analyzed.
    #[arg(long)]
    pub strict: bool,

    /// Explain the result on stderr: files read and not read, partial reads and times.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}
