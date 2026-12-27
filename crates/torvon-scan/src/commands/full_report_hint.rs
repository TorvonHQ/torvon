//! The line that shows how to write the full report, with the options of this run.

use std::fmt::Display;

use torvon_endpoint::{parse_target, TargetOrigin};

use crate::args::choices::DEFAULT_FAIL_ON;
use crate::args::scan_endpoint::{ScanEndpointArgs, DEFAULT_CONCURRENCY, DEFAULT_TIMEOUT};
use crate::args::scan_repo::{
    ScanRepoArgs, DEFAULT_FILE_TIMEOUT, DEFAULT_MAX_DEPTH, DEFAULT_MAX_FILE_SIZE,
    DEFAULT_MAX_MATCHES,
};

/// Characters no shell reads as anything else in a bare word.
const PLAIN: &str = "._/:-";
/// Characters that stay literal between double quotes in bash, PowerShell and cmd.
const QUOTABLE: &str = "\\ *?[]()&+,=@~{}";

fn plain(c: char) -> bool {
    c.is_alphanumeric() || PLAIN.contains(c)
}

/// `text` as one argument, or `placeholder` when pasting it could change what runs.
fn argument(text: &str, placeholder: &str) -> String {
    if !text.is_empty() && text.chars().all(plain) {
        return text.to_string();
    }
    // Bash reads two leading backslashes as one, even between quotes.
    if text.starts_with("\\\\") || !text.chars().all(|c| plain(c) || QUOTABLE.contains(c)) {
        return placeholder.to_string();
    }
    // A backslash before the closing quote would escape it.
    let kept = text.trim_end_matches('\\');
    if kept.ends_with(':') && kept != text {
        return placeholder.to_string();
    }
    format!("\"{kept}\"")
}

/// A target as `host:port`: the path and the query of a URL may hold a token. The default
/// port is left out when the target was given without it.
fn target(text: &str) -> String {
    let Ok(parsed) = parse_target(text, TargetOrigin::Argument(0)) else {
        return "<TARGET>".to_string();
    };
    let full = parsed.host_port();
    let shown = if full == format!("{text}:443") {
        text
    } else {
        &full
    };
    argument(shown, "<TARGET>")
}

/// `--name value` when the value is not the default.
fn unless<T: Display + PartialEq>(name: &str, value: &T, default: &T) -> Option<String> {
    (value != default).then(|| format!("{name} {value}"))
}

/// The options that change what is scanned or the exit code.
fn options(args: &ScanRepoArgs) -> Vec<String> {
    let mut options = Vec::new();
    if !args.lang.is_empty() {
        let names: Vec<&str> = args
            .lang
            .iter()
            .map(|lang| torvon_rules::Language::from(*lang).as_str())
            .collect();
        options.push(format!("--lang {}", names.join(",")));
    }
    for glob in &args.exclude {
        options.push(format!("--exclude {}", argument(glob, "<GLOB>")));
    }
    if args.no_default_excludes {
        options.push("--no-default-excludes".to_string());
    }
    let size = argument(&args.max_file_size, "<SIZE>");
    options.extend(unless(
        "--max-file-size",
        &size.as_str(),
        &DEFAULT_MAX_FILE_SIZE,
    ));
    options.extend(unless("--max-depth", &args.max_depth, &DEFAULT_MAX_DEPTH));
    let time = argument(&args.file_timeout, "<DURATION>");
    options.extend(unless(
        "--file-timeout",
        &time.as_str(),
        &DEFAULT_FILE_TIMEOUT,
    ));
    options.extend(unless(
        "--max-matches",
        &args.max_matches,
        &DEFAULT_MAX_MATCHES,
    ));
    if args.strict {
        options.push("--strict".to_string());
    }
    options.extend(unless("--fail-on", &args.fail_on.word(), &DEFAULT_FAIL_ON));
    options
}

/// The line written on standard error after the default text report.
#[must_use]
pub fn line(args: &ScanRepoArgs) -> String {
    let path = argument(&args.path.to_string_lossy(), "<PATH>");
    let mut parts = vec![format!("Full report: torvon scan repo {path}")];
    parts.extend(options(args));
    parts.push("--format html,cbom --out report".to_string());
    parts.join(" ")
}

/// The options that change which endpoints are probed, how, or the exit code.
fn endpoint_options(args: &ScanEndpointArgs) -> Vec<String> {
    let mut options = Vec::new();
    let file = |path: &std::path::Path| argument(&path.to_string_lossy(), "<FILE>");
    if let Some(targets) = &args.targets_file {
        options.push(format!("--targets {}", file(targets)));
    }
    if let Some(name) = &args.sni {
        options.push(format!("--sni {}", argument(name, "<NAME>")));
    }
    if let Some(anchors) = &args.ca_file {
        options.push(format!("--ca-file {}", file(anchors)));
    }
    let time = argument(&args.timeout, "<DURATION>");
    options.extend(unless("--timeout", &time.as_str(), &DEFAULT_TIMEOUT));
    options.extend(unless(
        "--concurrency",
        &args.concurrency,
        &DEFAULT_CONCURRENCY,
    ));
    if args.no_http_probe {
        options.push("--no-http-probe".to_string());
    }
    if args.strict {
        options.push("--strict".to_string());
    }
    options.extend(unless("--fail-on", &args.fail_on.word(), &DEFAULT_FAIL_ON));
    options
}

/// The same line for `scan endpoint`.
#[must_use]
pub fn endpoint_line(args: &ScanEndpointArgs) -> String {
    let mut parts = vec!["Full report: torvon scan endpoint".to_string()];
    let targets = args.targets.iter();
    parts.extend(targets.map(|given| target(given)));
    parts.extend(endpoint_options(args));
    parts.push("--format html,cbom --out report".to_string());
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::{endpoint_line, line};
    use crate::args::{Cli, Command, ScanSource};

    fn hint(arguments: &[&str]) -> String {
        let mut all = vec!["torvon", "scan", "repo"];
        all.extend_from_slice(arguments);
        let Ok(Command::Scan {
            source: ScanSource::Repo(args),
        }) = Cli::try_parse_from(all).map(|cli| cli.command)
        else {
            unreachable!("the arguments name scan repo");
        };
        line(&args)
    }

    #[test]
    fn the_path_is_repeated_as_given() {
        assert_eq!(
            hint(&["."]),
            "Full report: torvon scan repo . --format html,cbom --out report"
        );
        assert!(hint(&["a b\\c"]).contains("repo \"a b\\c\" "));
        assert!(hint(&["a\u{202e}b"]).contains("repo <PATH> "));
    }

    #[test]
    fn options_that_differ_from_their_defaults_are_repeated() {
        let line = hint(&[
            ".",
            "--lang",
            "ts,js",
            "--exclude",
            "gen/**",
            "--strict",
            "--fail-on",
            "high",
            "--max-depth",
            "5",
            "--max-file-size",
            "2MiB",
        ]);
        assert_eq!(
            line,
            "Full report: torvon scan repo . --lang ts,js --exclude \"gen/**\" --max-depth 5 \
             --strict --fail-on high --format html,cbom --out report"
        );
    }

    fn endpoint_hint(arguments: &[&str]) -> String {
        let mut all = vec!["torvon", "scan", "endpoint"];
        all.extend_from_slice(arguments);
        let Ok(Command::Scan {
            source: ScanSource::Endpoint(args),
        }) = Cli::try_parse_from(all).map(|cli| cli.command)
        else {
            unreachable!("the arguments name scan endpoint");
        };
        endpoint_line(&args)
    }

    #[test]
    fn an_endpoint_line_repeats_targets_and_changed_options() {
        assert_eq!(
            endpoint_hint(&["example.com"]),
            "Full report: torvon scan endpoint example.com --format html,cbom --out report"
        );
        assert_eq!(
            endpoint_hint(&["a.example", "b.example:8443", "--timeout", "2s", "--strict"]),
            "Full report: torvon scan endpoint a.example b.example:8443 --timeout 2s --strict \
             --format html,cbom --out report"
        );
    }

    #[test]
    fn a_target_is_shown_as_host_and_port_only() {
        let line = endpoint_hint(&["https://a.example/v1?access_token=abc123#frag"]);
        assert!(
            line.starts_with("Full report: torvon scan endpoint a.example:443 "),
            "{line}"
        );
        assert!(!line.contains("abc123") && !line.contains("v1"), "{line}");
    }

    #[test]
    fn a_value_a_shell_would_run_is_not_shown() {
        for value in [
            "$(id)", "a`id`", "a;id", "a|b", "a\"b", "a$b", "a<b", "a%b", "a!b",
        ] {
            let line = hint(&[value]);
            assert!(line.contains(" repo <PATH> "), "{value}: {line}");
        }
        assert!(hint(&["C:\\my dir\\"]).contains("repo \"C:\\my dir\" "));
        assert!(hint(&[".\\src\\"]).contains("repo \".\\src\" "));
        assert!(hint(&["\\\\srv\\share"]).contains("repo <PATH> "));
    }
}
