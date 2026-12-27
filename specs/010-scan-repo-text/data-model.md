# Data model: spec 010

All values are counts, times, relative paths or fixed words. None holds source text.

## Text report (`torvon-report`)

### TextReporter

| Field | Meaning |
|---|---|
| `tool_version` | the version of the header |
| `color` | severity words carry color; false for a file |
| `exit_code`, `fail_on`, `strict_failed` | the run facts of `Result` |

### Additions to the model

| Type | Field | Why |
|---|---|---|
| `Coverage` | `config_files`, `manifest_files` | FR-032 and `Nothing to scan` |
| `GroupLocation` | `finding`: index into `Report.findings` | the algorithm and severity of each place |
| `PqcSummary` | `vulnerable_in_tests` | `Result` counts, listed or not |

The `json` and `html` outputs do not change.

### Algorithm line (derived)

Key: the shown name (R12). Holds the set of uses (R11), findings outside tests, findings in tests, worst severity outside tests (or in tests, with `tests only`). Informational findings are left out. Order: R13. At most 8.

### Rule entry (derived from `Group`)

`Findings in code`: a group with a place outside tests; severity and order are those of its places outside tests; at most 5 places, at most 20 entries. `Findings only in tests`: a group whose places are all in tests; at most 10 entries.

### Which layout

| Source files analyzed | Manifests or configuration read | Layout |
|---|---|---|
| 0 | none, and no incomplete entry | `Nothing to scan` |
| 0 | some, or incomplete entries | sections with content, and the `No source file was checked` result (FR-032) |
| more | any | the usual sections |

## Scan detail (`torvon-detect`)

`ScanOutcome.detail: ScanDetail`

| Field | Meaning |
|---|---|
| `without_candidates`, `without_findings`, `with_findings` | source files; their sum is `files_analyzed` |
| `partial` | first 20 paths with syntax errors, in path order |
| `unread` | extension to count; declaration files counted apart in the summary |
| `slowest` | at most three of (path, time), slowest first |

`FileAnalysis` gains `no_candidates`; `AnalyzedFile` gains `elapsed`.

## Progress events

`ScanProgress`: `files_found(count)`, `preparing_language(language, position, languages)`, `rules_prepared(count, languages)`, `files_analyzed(done, total)`. `rules_loaded`, `preparing_rules` and `output_written` go away. `ScanOutcome.rules: PreparedRules` holds how many rules were prepared and their languages, for `-v`.

`ProbeProgress`: `targets_read(count)`, `probe_started(step)`, `probe_finished(step, answer, time)`, `target_finished(target)`.

`FinishedTarget`: index, count, `host:port`, address if resolved, fixed reason. It is sent by `TargetRunner`, so that a target with no probe is reported too.

`ProbeAnswer`: the cases of research R9.
