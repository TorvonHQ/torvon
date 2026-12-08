//! Environment variables take precedence over the same options on the command line.
//!
//! clap gives the flag priority over the environment; this tool wants
//! the opposite, so the environment is applied after parsing.

use crate::args::choices::{FailOn, Format, Lang};
use crate::args::scan_repo::ScanRepoArgs;
use crate::cli_error::CliError;
use clap::ValueEnum;
use std::path::PathBuf;

/// Replaces parsed options with the values of `TORVON_FORMAT`, `TORVON_OUT`,
/// `TORVON_FAIL_ON`, `TORVON_LANG` and `TORVON_VERBOSE` when they are set and non-empty.
pub fn apply(
    args: &mut ScanRepoArgs,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<(), CliError> {
    let value_of = |name: &str| lookup(name).filter(|value| !value.is_empty());
    if let Some(value) = value_of("TORVON_FORMAT") {
        args.format = parse_list::<Format>("TORVON_FORMAT", &value)?;
    }
    if let Some(value) = value_of("TORVON_OUT") {
        args.out = Some(PathBuf::from(value));
    }
    if let Some(value) = value_of("TORVON_FAIL_ON") {
        args.fail_on = parse_one::<FailOn>("TORVON_FAIL_ON", &value)?;
    }
    if let Some(value) = value_of("TORVON_LANG") {
        args.lang = parse_list::<Lang>("TORVON_LANG", &value)?;
    }
    if let Some(value) = value_of("TORVON_VERBOSE") {
        args.verbose = parse_switch("TORVON_VERBOSE", &value)?;
    }
    Ok(())
}

/// A yes/no value: `1 true yes on` or `0 false no off`, in any letter case.
fn parse_switch(variable: &str, value: &str) -> Result<bool, CliError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => Err(CliError::usage(
            format!("invalid value for {variable}"),
            "possible values: 1, true, yes, on, 0, false, no, off",
        )),
    }
}

fn parse_list<T: ValueEnum>(variable: &str, value: &str) -> Result<Vec<T>, CliError> {
    value
        .split(',')
        .map(|item| parse_one(variable, item))
        .collect()
}

fn parse_one<T: ValueEnum>(variable: &str, item: &str) -> Result<T, CliError> {
    let item = item.trim();
    T::from_str(item, false).map_err(|_| {
        CliError::usage(
            format!("invalid value for {variable}"),
            format!("'{item}' (possible values: {})", possible_values::<T>()),
        )
    })
}

fn possible_values<T: ValueEnum>() -> String {
    T::value_variants()
        .iter()
        .filter_map(ValueEnum::to_possible_value)
        .map(|value| value.get_name().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::apply;
    use crate::args::choices::{FailOn, Format, Lang};
    use crate::args::scan_repo::ScanRepoArgs;
    use crate::args::Cli;
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn parsed_args() -> ScanRepoArgs {
        ScanRepoArgs {
            path: PathBuf::from("."),
            format: vec![Format::Text],
            out: None,
            fail_on: FailOn::Medium,
            lang: vec![Lang::Java],
            exclude: Vec::new(),
            no_default_excludes: false,
            max_file_size: "2MiB".to_string(),
            max_depth: 32,
            file_timeout: "5s".to_string(),
            max_matches: 10_000,
            sarif_inventory: false,
            strict: false,
            verbose: false,
        }
    }

    fn environment(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    /// `TORVON_VERBOSE` has no clap `env =`: clap would fold it into the `-v` field and the
    /// `-v -q` check could no longer tell the command line from the environment.
    #[test]
    fn the_verbose_variable_is_a_switch_handled_here() {
        for (value, expected) in [("1", true), ("TRUE", true), ("on", true), ("0", false)] {
            let mut args = parsed_args();
            args.verbose = !expected;
            apply(&mut args, environment(&[("TORVON_VERBOSE", value)])).expect("valid");
            assert_eq!(args.verbose, expected, "{value}");
        }
        let mut args = parsed_args();
        let error = apply(
            &mut args,
            environment(&[("TORVON_VERBOSE", "\u{1b}[31mmaybe")]),
        )
        .expect_err("invalid value")
        .to_string();
        assert!(error.contains("TORVON_VERBOSE"), "{error}");
        assert!(
            !error.contains("maybe") && !error.contains('\u{1b}'),
            "{error}"
        );
    }

    /// Variables `apply` handles without a clap `env =` (see the test above for why).
    const HANDLED_WITHOUT_CLAP_ENV: [&str; 1] = ["TORVON_VERBOSE"];

    /// `apply` handles the variables declared with `env =` in the clap definitions, plus
    /// `HANDLED_WITHOUT_CLAP_ENV`: `TORVON_VERBOSE` is deliberately not declared.
    #[test]
    fn handled_variables_match_the_clap_declarations() {
        use clap::CommandFactory;
        let command = Cli::command();
        let repo = command
            .find_subcommand("scan")
            .and_then(|scan| scan.find_subcommand("repo"))
            .expect("scan repo exists");
        let mut declared: Vec<String> = repo
            .get_arguments()
            .filter_map(|argument| argument.get_env())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        declared.sort();
        assert_eq!(
            declared,
            [
                "TORVON_FAIL_ON",
                "TORVON_FORMAT",
                "TORVON_LANG",
                "TORVON_OUT"
            ]
        );
        for name in HANDLED_WITHOUT_CLAP_ENV {
            assert!(!declared.iter().any(|declared| declared == name), "{name}");
        }
    }

    #[test]
    fn set_variables_replace_the_parsed_values() {
        let mut args = parsed_args();
        let lookup = environment(&[
            ("TORVON_FORMAT", "cbom,html"),
            ("TORVON_OUT", "report"),
            ("TORVON_FAIL_ON", "high"),
            ("TORVON_LANG", "csharp,js"),
        ]);
        apply(&mut args, lookup).expect("valid environment");
        assert_eq!(args.format, vec![Format::Cbom, Format::Html]);
        assert_eq!(args.out, Some(PathBuf::from("report")));
        assert_eq!(args.fail_on, FailOn::High);
        assert_eq!(args.lang, vec![Lang::Csharp, Lang::Js]);
    }

    #[test]
    fn unset_and_empty_variables_change_nothing() {
        let mut args = parsed_args();
        apply(&mut args, environment(&[("TORVON_FORMAT", "")])).expect("empty is ignored");
        assert_eq!(args.format, vec![Format::Text]);
        assert_eq!(args.fail_on, FailOn::Medium);
        assert_eq!(args.lang, vec![Lang::Java]);
    }

    #[test]
    fn invalid_value_names_the_variable_and_the_valid_values() {
        let mut args = parsed_args();
        let error = apply(&mut args, environment(&[("TORVON_FAIL_ON", "bogus")]))
            .expect_err("invalid value")
            .to_string();
        assert!(error.contains("TORVON_FAIL_ON"), "{error}");
        assert!(
            error.contains("critical, high, medium, low, info, none"),
            "{error}"
        );
    }
}
