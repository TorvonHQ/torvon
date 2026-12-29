//! `torvon scan endpoint`: composes the pieces. Reads the targets, probes each one in turn and
//! hands the results to the renderers. What a result means is decided in `torvon-endpoint`.

use std::io;
use std::time::Duration;

use super::endpoint_progress::EndpointProgress;
use super::output_format::Closing;
use super::scan_endpoint_render::RenderOptions;
use super::scan_endpoint_targets::{targets_of, too_many, MAX_TARGETS};
use super::{full_report_hint, output_format, report_destination, scan_endpoint_render};
use crate::args::scan_endpoint::{EndpointFormat, ScanEndpointArgs};
use crate::cli_error::CliError;
use crate::duration_text::parse_duration;
use crate::exit_status::ExitStatus;
use crate::stream_writer::write_line;
use crate::version_line;
use torvon_endpoint::{
    builtin_groups, builtin_providers, builtin_taxonomy, GroupTable, Position, ProbeProgress,
    ProbeResult, Providers, Scanner, Target, TargetRunner,
};
use torvon_net::{in_parallel, HandBuiltProbe, RustlsProbe, SystemResolver, TrustAnchors};

/// The largest `--ca-file` read; system bundles are a fraction of it.
const MAX_CA_BYTES: usize = 4 * 1024 * 1024;

/// The most targets probed at once, whatever `--concurrency` asks for.
const MAX_WORKERS: usize = 256;

/// Runs `scan endpoint`. `color` says whether standard output may carry ANSI color;
/// `rule_count` is the number of rules the tool line states.
pub fn run(
    args: &ScanEndpointArgs,
    quiet: bool,
    color: bool,
    rule_count: usize,
) -> Result<ExitStatus, CliError> {
    check_targets(args)?;
    let formats = formats_of(args);
    check_formats(args, &formats)?;
    let timeout = check_limits(args)?;
    let table = builtin_groups().map_err(catalogue_error)?;
    let taxonomy = builtin_taxonomy().map_err(catalogue_error)?;
    let targets = targets_of(args)?;
    let anchors = anchors_of(args)?;
    let providers = builtin_providers().map_err(catalogue_error)?;
    // Dropped, and so erased, before anything else is written.
    let progress = EndpointProgress::of_run(args.verbose, quiet);
    let probing = Probing {
        table: &table,
        anchors: &anchors,
        providers: &providers,
        progress: &progress,
        timeout,
        http_probe: !args.no_http_probe,
    };
    let concurrency =
        usize::try_from(args.concurrency).map_or(MAX_WORKERS, |asked| asked.min(MAX_WORKERS));
    let results = probe_all(targets, &probing, concurrency);
    drop(progress);
    // Decided before rendering: the reports state it.
    let status = exit_status(args, &results, &table, &taxonomy);
    let options = render_options(args, &formats, &results, status, color);
    let tool = version_line::tool_line(rule_count);
    let rendered = scan_endpoint_render::render_all(&options, &results, &table, &taxonomy, tool)?;
    report_destination::deliver(&rendered, args.out.as_deref(), &mut io::stdout())?;
    if !quiet {
        after_report(args, &formats, &results);
    }
    Ok(status)
}

fn formats_of(args: &ScanEndpointArgs) -> Vec<EndpointFormat> {
    let destination = output_format::Destination::of_run(args.out.is_some());
    output_format::resolve(
        &args.format,
        destination,
        EndpointFormat::Text,
        EndpointFormat::Cbom,
    )
}

/// The closing count, or, after a text report on stdout, how to get the rest.
fn after_report(args: &ScanEndpointArgs, formats: &[EndpointFormat], results: &[ProbeResult]) {
    let text = formats.contains(&EndpointFormat::Text);
    match output_format::closing(args.format.is_empty(), args.out.is_some(), text) {
        Closing::Hint => {
            let _ = write_line(&mut io::stderr(), &full_report_hint::endpoint_line(args));
        }
        Closing::Counts => scan_endpoint_render::summary(results),
        Closing::Nothing => {}
    }
}

fn render_options<'a>(
    args: &'a ScanEndpointArgs,
    formats: &'a [EndpointFormat],
    results: &[ProbeResult],
    status: ExitStatus,
    color: bool,
) -> RenderOptions<'a> {
    RenderOptions {
        formats,
        // A file holds no escape codes.
        color: color && args.out.is_none(),
        summary_only: args.summary,
        exit_code: status.byte(),
        fail_on: args.fail_on.word(),
        strict_failed: args.strict && any_unmeasured(results),
    }
}

fn any_unmeasured(results: &[ProbeResult]) -> bool {
    results.iter().any(|r| !r.status.is_measured())
}

fn catalogue_error(error: torvon_endpoint::DataError) -> CliError {
    CliError::Catalogue {
        first: error.to_string(),
    }
}

/// The anchors chains are checked against: `--ca-file` when given, else the system's.
fn anchors_of(args: &ScanEndpointArgs) -> Result<TrustAnchors, CliError> {
    let Some(path) = &args.ca_file else {
        return Ok(TrustAnchors::system());
    };
    let file = path.display().to_string();
    let pem = torvon_vfs::read_file(path, MAX_CA_BYTES).map_err(|error| CliError::Input {
        file: file.clone(),
        cause: error.into(),
    })?;
    TrustAnchors::from_pem(&pem)
        .ok_or_else(|| CliError::usage("--ca-file", format!("{file}: not a PEM certificate file")))
}

/// What every target of a run is probed with.
struct Probing<'a> {
    table: &'a GroupTable,
    anchors: &'a TrustAnchors,
    providers: &'a Providers,
    progress: &'a dyn ProbeProgress,
    timeout: Duration,
    http_probe: bool,
}

/// Runs the targets, at most `concurrency` at once; the results keep their order.
fn probe_all(targets: Vec<Target>, probing: &Probing<'_>, concurrency: usize) -> Vec<ProbeResult> {
    let resolver = SystemResolver {
        timeout: probing.timeout,
    };
    let probe = RustlsProbe::new(probing.table).checking_against(probing.anchors);
    let runner = TargetRunner {
        scanner: Scanner {
            table: probing.table,
            probe: &probe,
            first_reply: &HandBuiltProbe,
            progress: probing.progress,
            timeout: probing.timeout,
            http_probe: probing.http_probe,
            trust: probing.anchors.source(),
        },
        resolver: &resolver,
        providers: probing.providers,
    };
    let count = targets.len();
    probing.progress.targets_read(count);
    in_parallel(targets, concurrency, |number, target| {
        let position = Position {
            index: number + 1,
            count,
        };
        runner.run(target, position)
    })
}

fn exit_status(
    args: &ScanEndpointArgs,
    results: &[ProbeResult],
    table: &GroupTable,
    taxonomy: &torvon_endpoint::Taxonomy,
) -> ExitStatus {
    let unmeasured = args.strict && any_unmeasured(results);
    let found = args.fail_on.threshold().is_some_and(|threshold| {
        scan_endpoint_render::has_finding_at_least(results, table, taxonomy, threshold)
    });
    if unmeasured || found {
        ExitStatus::GateTripped
    } else {
        ExitStatus::Completed
    }
}

fn check_targets(args: &ScanEndpointArgs) -> Result<(), CliError> {
    let given = args.targets.len();
    if given == 0 && args.targets_file.is_none() {
        return Err(CliError::usage("no target given", "")
            .with_hint("name a TARGET or give --targets <FILE>"));
    }
    if args.sni.is_some() && (given > 1 || args.targets_file.is_some()) {
        return Err(CliError::usage("--sni applies to a single target", "")
            .with_hint("write sni=NAME after the target in the --targets file"));
    }
    if given > MAX_TARGETS {
        return Err(too_many());
    }
    Ok(())
}

fn check_formats(args: &ScanEndpointArgs, formats: &[EndpointFormat]) -> Result<(), CliError> {
    for format in formats {
        let refused = match format {
            EndpointFormat::Sarif => ("--format sarif", "SARIF describes source files"),
            EndpointFormat::Cbom
            | EndpointFormat::Json
            | EndpointFormat::Html
            | EndpointFormat::Text => continue,
        };
        return Err(CliError::usage(refused.0, refused.1));
    }
    if args.summary && !formats.contains(&EndpointFormat::Text) {
        return Err(CliError::usage("--summary applies to --format text", ""));
    }
    let several = formats.iter().any(|f| Some(f) != formats.first());
    if several && args.out.is_none() {
        return Err(
            CliError::usage("--out is required when more than one --format is given", "")
                .with_hint("add --out <DIR>"),
        );
    }
    Ok(())
}

fn check_limits(args: &ScanEndpointArgs) -> Result<Duration, CliError> {
    if args.concurrency == 0 {
        return Err(CliError::usage("--concurrency", "must be at least 1"));
    }
    parse_duration(&args.timeout).ok_or_else(|| {
        CliError::usage("--timeout", "not a duration")
            .with_hint("use a whole number and a unit, for example 500ms, 5s or 2m")
    })
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::{run, MAX_TARGETS};
    use crate::args::{Cli, Command, ScanSource};

    // Unit test: this many targets do not fit on a Windows command line.
    #[test]
    fn more_targets_than_the_limit_are_refused_by_name() {
        let cli = Cli::try_parse_from(["torvon", "scan", "endpoint", "a.example"]);
        let Ok(Command::Scan {
            source: ScanSource::Endpoint(mut args),
        }) = cli.map(|cli| cli.command)
        else {
            unreachable!("the command line above is valid");
        };
        args.targets = vec!["a.example".to_string(); MAX_TARGETS + 1];
        let message =
            run(&args, true, false, 0).map_or_else(|error| error.to_string(), |_| String::new());
        assert_eq!(message, "error: too many targets: the limit is 10000");
    }
}
