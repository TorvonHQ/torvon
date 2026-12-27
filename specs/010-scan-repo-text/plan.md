# Implementation Plan: Readable text report for `scan repo` and a useful `--verbose`

**Branch**: `feature/010-scan-repo-text` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/010-scan-repo-text/spec.md`

## Summary

`scan repo` and `scan endpoint` share the default format and the lines on stderr after a text report. A repository scan shows three numbered stages and prepares only the rules of the languages present. `scan repo` gets a text report, built by `torvon-report` from the model that `json` and `html` already use, and makes it the default on an interactive terminal. The spinner of `scan endpoint` is made to serve both commands. `-v` stops naming stages and explains the result: `torvon-detect` keeps a few facts per file that it drops today, and `torvon-endpoint` reports the answer and time of each probe. Decisions and their reasons are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust, the workspace toolchain; `unsafe` forbidden

**Primary Dependencies**: none new

**Storage**: N/A; `--out` writes `torvon-report.txt`, a name `torvon-vfs` already knows

**Testing**: `cargo test` per crate; golden files; insta help snapshots; the local TLS test server of `torvon-net`

**Target Platform**: Linux, macOS and Windows terminals

**Project Type**: command line tool

**Performance Goals**: first progress line within 100 ms on a terminal (SC-005); preparation of the rules under 1 s for a project in one language (SC-009); the scan itself no slower

**Constraints**: CBOM bytes unchanged when stdout is not a terminal; no source text or key material in any output; 400 lines per file, 50 per function, 5 parameters

**Scale/Scope**: 8 algorithms, 20 rules in code, 10 rules in tests, 5 places per rule; 20 paths and 8 extensions per `-v` list

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Read-only, no secrets, network only where named | Pass | Pass: new lines hold paths, extensions, counts, times and fixed words. No server text. Paths are cleaned. No new I/O or network use |
| II. Precision over recall | Pass | Pass with principle II as amended to 1.4.0: the text report names three limits, counts the rest and says where to read them. No change to what a rule matches; never `OK` |
| III. Rules are data | Pass | Pass: no rule changes what it matches; the recommendation of the key size rules drops the word "today" |
| IV. Layered crates, one responsibility | Pass | Pass: rendering in `torvon-report`, per-file facts in `torvon-detect`, probe answers in `torvon-endpoint`, composition in `torvon-scan`. No new crate, `ALLOWED` unchanged |
| V. Tests first, gates green | Pass | Pass: each story starts with its golden or table test |
| VI. Honest claims | Pass | Pass: fixed sentences only, checked by `claim-checker` |
| VII. Stable contract | Pass | Pass: the new default is marked breaking. CBOM properties and exit codes do not change |

## Project Structure

### Documentation (this feature)

```text
specs/010-scan-repo-text/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/text-report.md
├── checklists/requirements.md
└── tasks.md              # /speckit-tasks
```

### Source Code

```text
crates/
├── torvon-report/src/
│   ├── text_layout/          # moved from endpoint/text: heading, paint; new: word wrap
│   ├── repo_text/            # new: TextReporter, one file per section
│   ├── explain/              # new: the lines of -v (repo.rs, endpoint.rs)
│   └── model/                # coverage, groups, pqc: the few new facts
├── torvon-detect/src/
│   ├── analysis/test_path.rs # FR-030
│   ├── engine/file_matcher.rs# says when the prefilter skipped a file
│   └── scan/                 # new detail.rs; progress events; progress_step removed
├── torvon-endpoint/src/
│   ├── progress.rs           # probe_finished, finished target
│   ├── probe_answer.rs       # new: the fixed answers
│   └── first_reply.rs        # keeps how a legacy offer ended
├── torvon-net/src/first_reply/reply.rs   # alert, closed, reset, timeout
└── torvon-scan/src/
    ├── spinner.rs            # generic line
    ├── repo_spinner.rs, endpoint_spinner.rs
    ├── verbose/              # new: keeps the probes of a running target
    ├── commands/output_format.rs         # new: the default of FR-002
    └── (removed) stage_line.rs, stderr_progress.rs, line_progress.rs
docs/, README.md
```

**Structure Decision**: the existing workspace. The text report of `scan repo` sits beside the other reports and shares the layout code of the endpoint text report.

## Delivery

One pull request, from `feature/010-scan-repo-text`, titled `feat!: print a text report for scan repo and explain results with --verbose`. It carries US1 to US6, the documentation and the amendment of principle II. No intermediate state has to work on its own, so `-v` goes straight to its final form.

## Complexity Tracking

No violation.
