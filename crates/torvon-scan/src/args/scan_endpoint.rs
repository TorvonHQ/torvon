//! Arguments of `torvon scan endpoint`.

use super::choices::{FailOn, DEFAULT_FAIL_ON};
use clap::{Args, ValueEnum};
use std::path::PathBuf;

/// `--timeout` when not given.
pub const DEFAULT_TIMEOUT: &str = "5s";
/// `--concurrency` when not given.
pub const DEFAULT_CONCURRENCY: u32 = 4;

/// Output format of `scan endpoint`. The hidden values are read so that they can be refused
/// with a reason instead of as unknown text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[allow(missing_docs)] // variant names are the documented option values; help text stays inline
pub enum EndpointFormat {
    Cbom,
    Json,
    Text,
    #[value(hide = true)]
    Html,
    #[value(hide = true)]
    Sarif,
}

/// Options of `scan endpoint`.
#[derive(Debug, Clone, Args)]
// Each bool is an independent command line flag.
#[allow(clippy::struct_excessive_bools)]
pub struct ScanEndpointArgs {
    /// Endpoint: host, host:port, [v6]:port or an https URL (port 443 by default).
    #[arg(value_name = "TARGET")]
    pub targets: Vec<String>,

    /// File with one target per line.
    #[arg(long = "targets", value_name = "FILE")]
    pub targets_file: Option<PathBuf>,

    /// Server name to send, for a single target.
    #[arg(long, value_name = "NAME")]
    pub sni: Option<String>,

    /// Output format(s); repeat or comma-separate [default: text on a terminal, else cbom].
    #[arg(
        short,
        long,
        value_name = "FORMAT",
        value_delimiter = ',',
        env = "TORVON_FORMAT"
    )]
    pub format: Vec<EndpointFormat>,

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

    /// Exit 1 when a target was not measured.
    #[arg(long)]
    pub strict: bool,

    /// Time allowed for each step of a connection.
    #[arg(long, value_name = "DURATION", default_value = DEFAULT_TIMEOUT)]
    pub timeout: String,

    /// Targets probed at the same time.
    #[arg(long, value_name = "N", default_value_t = DEFAULT_CONCURRENCY)]
    pub concurrency: u32,

    /// PEM trust anchors that replace the system store.
    #[arg(long, value_name = "FILE")]
    pub ca_file: Option<PathBuf>,

    /// Do not send the one HEAD request used to recognize the provider.
    #[arg(long)]
    pub no_http_probe: bool,

    /// Leave the block of each target out of the text report.
    #[arg(long)]
    pub summary: bool,

    /// Explain the run on stderr: each probe, its answer and its time.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}
