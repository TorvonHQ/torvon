//! Where the reports go: standard output, or the fixed files in the `--out` directory.

use std::io::{ErrorKind, Write};
use std::path::Path;

use super::report_render::RenderedFile;
use crate::args::choices::Format;
use crate::cli_error::CliError;
use torvon_vfs::{OutputDirectory, OutputError};

/// Refuses a format that is not delivered yet. Only `text` is not: this runs before
/// any scan work, so a refusal leaves `--out` untouched.
pub fn require_delivered(formats: &[Format]) -> Result<(), CliError> {
    if formats.contains(&Format::Text) {
        return Err(
            CliError::usage("--format text", "arrives in a later release")
                .with_hint("use --format cbom, json, html or sarif"),
        );
    }
    Ok(())
}

/// Writes the files to the `--out` directory, or the one document to `stdout` when there is no
/// `--out`. A reader that closed the pipe early is a quiet end, not an error. Returns the fixed
/// names of the files written: none when the text went to `stdout`.
pub fn deliver(
    rendered: &[RenderedFile],
    out: Option<&Path>,
    stdout: &mut impl Write,
) -> Result<Vec<&'static str>, CliError> {
    match out {
        Some(directory) => write_files(rendered, directory),
        None => write_stdout(rendered, stdout),
    }
}

/// Removes the earlier files of the requested names, then writes the new ones. A failure ends
/// the run and names the files written and those not written.
fn write_files(rendered: &[RenderedFile], directory: &Path) -> Result<Vec<&'static str>, CliError> {
    let output = OutputDirectory::create(directory).map_err(output_error)?;
    let names: Vec<&'static str> = rendered.iter().map(|item| item.file.name()).collect();
    for item in rendered {
        output
            .remove(item.file)
            .map_err(|error| incomplete(error, &[], &names))?;
    }
    let mut done = Vec::new();
    for item in rendered {
        output
            .write(item.file, item.text.as_bytes())
            .map_err(|error| incomplete(error, &done, &names))?;
        done.push(item.file.name());
    }
    Ok(done)
}

fn write_stdout(
    rendered: &[RenderedFile],
    stdout: &mut impl Write,
) -> Result<Vec<&'static str>, CliError> {
    // Several formats without `--out` are refused earlier, so at most one document is here.
    let Some(item) = rendered.first() else {
        return Ok(Vec::new());
    };
    match stdout
        .write_all(item.text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => Ok(Vec::new()),
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(Vec::new()),
        Err(error) => Err(CliError::Output {
            reason: error.kind().to_string(),
        }),
    }
}

fn output_error(error: OutputError) -> CliError {
    CliError::Output {
        reason: error.to_string(),
    }
}

fn name_list(list: &[&str]) -> String {
    if list.is_empty() {
        "none".to_string()
    } else {
        list.join(", ")
    }
}

/// The error of a write that stopped half way; the lists hold fixed file names only.
fn incomplete(error: OutputError, written: &[&str], all: &[&str]) -> CliError {
    let pending: Vec<&str> = all
        .iter()
        .filter(|name| !written.contains(name))
        .copied()
        .collect();
    CliError::Output {
        reason: format!(
            "{error}; written: {}; not written: {}",
            name_list(written),
            name_list(&pending)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{deliver, require_delivered};
    use crate::args::choices::Format;
    use crate::commands::report_render::RenderedFile;
    use tempfile::TempDir;
    use torvon_vfs::OutputFile;

    fn file(file: OutputFile, text: &str) -> RenderedFile {
        RenderedFile {
            file,
            text: text.to_string(),
        }
    }

    #[test]
    fn only_text_is_refused() {
        for format in [Format::Cbom, Format::Json, Format::Html, Format::Sarif] {
            assert!(require_delivered(&[format]).is_ok());
        }
        let error = require_delivered(&[Format::Cbom, Format::Text]).expect_err("not delivered");
        assert!(error.to_string().contains("arrives in a later release"));
    }

    #[test]
    fn without_out_the_text_goes_to_the_stream() {
        let mut stream = Vec::new();
        deliver(&[file(OutputFile::CbomJson, "{}\n")], None, &mut stream).expect("write");
        assert_eq!(stream, b"{}\n");
    }

    #[test]
    fn with_out_the_files_are_written_and_the_stream_stays_empty() {
        let dir = TempDir::new().expect("temp dir");
        let target = dir.path().join("report");
        let mut stream = Vec::new();
        let rendered = [
            file(OutputFile::CbomJson, "{}\n"),
            file(OutputFile::Sarif, "[]\n"),
        ];
        let names = deliver(&rendered, Some(&target), &mut stream).expect("write");
        assert!(stream.is_empty());
        assert_eq!(names, ["torvon.cbom.json", "torvon.sarif"]);
        assert_eq!(
            std::fs::read_to_string(target.join("torvon.sarif")).expect("read"),
            "[]\n"
        );
    }

    #[test]
    fn a_directory_under_a_requested_name_stops_the_run_before_any_write() {
        let dir = TempDir::new().expect("temp dir");
        std::fs::create_dir(dir.path().join("torvon.sarif")).expect("make dir");
        let rendered = [
            file(OutputFile::CbomJson, "{}\n"),
            file(OutputFile::Sarif, "[]\n"),
        ];
        let error = deliver(&rendered, Some(dir.path()), &mut Vec::new()).expect_err("refused");
        assert!(error
            .to_string()
            .ends_with("written: none; not written: torvon.cbom.json, torvon.sarif"));
        assert!(!dir.path().join("torvon.cbom.json").exists());
    }
}
