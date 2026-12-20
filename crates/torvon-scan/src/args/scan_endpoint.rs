//! Arguments of `torvon scan endpoint`.

use super::choices::FailOn;
use clap::{Args, ValueEnum};
use std::path::PathBuf;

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

    /// Output format(s); repeat or comma-separate.
    #[arg(
        short,
        long,
        value_name = "FORMAT",
        value_delimiter = ',',
        env = "TORVON_FORMAT",
        default_value = "cbom"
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
        default_value = "none"
    )]
    pub fail_on: FailOn,

    /// Exit 1 when a target was not measured.
    #[arg(long)]
    pub strict: bool,

    /// Time allowed for each step of a connection.
    #[arg(long, value_name = "DURATION", default_value = "5s")]
    pub timeout: String,

    /// Targets probed at the same time.
    #[arg(long, value_name = "N", default_value_t = 4)]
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

    /// Print the stages of the scan on stderr.
    #[arg(short = 'v', long)]
    pub verbose: bool,
}
