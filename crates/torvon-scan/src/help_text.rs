//! Long help text shown after the option lists. The wording is frozen by the
//! help snapshots.

/// Shown after the options of `torvon --help`.
pub const ROOT_AFTER: &str = "\
Only `scan endpoint` connects to the network, to the targets given. Designed never to print key
material.

Exit codes:
  0  completed, no finding at or above --fail-on
  1  at least one finding at or above --fail-on
  2  usage error, I/O error or internal failure

Examples:
  torvon scan repo ./my-service
  torvon scan repo . --format cbom --out ./report --fail-on high
  torvon validate ./report/torvon.cbom.json";

/// Shown after the options of `torvon scan repo --help`.
pub const SCAN_REPO_AFTER: &str = "\
Exit codes:
  0  scan completed; no finding at or above --fail-on (default: never fails on findings)
  1  scan completed; at least one finding at or above --fail-on, or with --strict a
     source file or folder that could not be fully analyzed
  2  usage error, unreadable PATH, output error or internal failure

Source code is searched only in some languages; `torvon langs list` shows them. The
CBOM, and a report of a scan that read source files, list known areas that are not
measured; the list is not exhaustive.

With one --format and no --out, the result goes to stdout. Without --format it is a
text report on a terminal, and the CBOM when stdout is redirected, --out is given or
CI is set. With several formats, --out is required. Progress and warnings always go
to stderr.
Environment variables TORVON_* override the matching options. TORVON_VERBOSE=1 acts
as --verbose; --quiet wins over it.

Examples:
  torvon scan repo ./my-service
  torvon scan repo . | jq .
  torvon scan repo . --out ./report --fail-on high --strict";

/// Shown after the options of `torvon scan endpoint --help`.
pub const SCAN_ENDPOINT_AFTER: &str = "\
Connects only to the targets given. Scan only hosts you may connect to.

Without --format the result is a text report on a terminal, and the CBOM when stdout
is redirected, --out is given or CI is set.

Exit codes:
  0  scan completed; no finding at or above --fail-on (default: never fails on findings)
  1  scan completed; at least one finding at or above --fail-on, or with --strict a
     target that was not measured
  2  usage error, output error or internal failure

Examples:
  torvon scan endpoint example.com
  torvon scan endpoint --targets hosts.txt --out ./report --fail-on high";

/// Shown after the options of `torvon validate --help`.
pub const VALIDATE_AFTER: &str = "\
Exit codes:
  0  the document is valid
  2  the document is not valid (each error is printed with its JSON pointer),
     usage error, unreadable file or internal failure

Validation is offline; no network access is needed.";
