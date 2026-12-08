# Implementation Plan: SARIF output ready for GitHub code scanning

**Branch**: `feature/002-sarif-code-scanning` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

## Summary

Change what `torvon.sarif` says, not what the scan finds. Rules gain a `title` field; the report model hands titles to the SARIF reporter; the reporter adds `security-severity`, rule tags, `semanticVersion` and `informationUri`, leaves out informational entries and libraries unless `--sarif-inventory` is given, and always writes a start line. See [research.md](research.md).

## Technical Context

**Language/Version**: Rust (workspace toolchain)

**Primary Dependencies**: no new library; `serde_json`, and `jsonschema` (already a dev-dependency of `torvon-report`)

**Storage**: N/A

**Testing**: `cargo test`, golden files in `corpus/golden/`, JSON Schema validation

**Target Platform**: Linux x64 and Windows x64, as released

**Project Type**: command line tool

**Performance Goals**: no measurable change

**Constraints**: offline (the official schema is stored in the repository), 400 lines per file, no change to CBOM, JSON, HTML, existing flags or exit codes; one new flag

**Scale/Scope**: 134 rule titles; changes in `torvon-rules` and `torvon-report`, plus the flag in `torvon-scan`

## Constitution Check

| Principle | Result |
|---|---|
| I. Read-only, offline, no secrets | Pass. Titles are fixed rule data; schema validation uses a local file. |
| II. Precision | Pass. A title must be true of everything its rule matches. |
| III. Rules are data, with evidence | Pass. Titles live in the TOML; no matching changes. |
| IV. Layered crates | Pass. `torvon-report` already depends on `torvon-rules`; no new edge. |
| V. Tests first | Pass. Tests for titles, filtering and schema come first. |
| VI. Honest claims | Pass, with `claim-checker` review of the titles and docs. |
| VII. Stable contract | Pass. CBOM, properties, exit codes and existing flags are untouched; `--sarif-inventory` is additive. SARIF content changes and is noted in the release. |

Re-checked after design: no violations.

## Project Structure

```text
specs/002-sarif-code-scanning/
├── spec.md  plan.md  research.md  data-model.md  quickstart.md
├── contracts/sarif-output.md
└── checklists/requirements.md

crates/torvon-rules/
├── rules/{java,csharp,csharp-config,js,ts}.toml   # title
├── src/rule.rs, rule_fields.rs                    # optional field, validation
└── tests/                                         # every alerting rule has a title
crates/torvon-report/
├── src/model/report.rs                            # rule titles, findings above informational left out
├── src/sarif/                                     # mod, driver_value, rule_value, result_value, library_result
├── schemas/                                       # structure schema updated; official 2.1.0 schema added
└── tests/
crates/torvon-scan/src/                            # args, report_render
corpus/golden/*.sarif                              # re-blessed
docs/                                              # what the SARIF holds
```

**Structure Decision**: existing crates; no new crate or module.

## Complexity Tracking

None.
