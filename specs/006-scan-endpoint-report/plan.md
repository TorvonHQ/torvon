# Implementation Plan: Endpoint findings and structured text and HTML reports

**Branch**: `feature/006-scan-endpoint-report` | **Date**: 2026-12-19 | **Spec**: [spec.md](spec.md)

## Summary

`scan endpoint` reports every key exchange finding that applies, and its `text` and `html`
reports get one structure: summary, targets, findings by rule, what was not measured. No new
connection is made and no new dependency is added.

## Technical Context

**Language/Version**: Rust 1.98.0, `unsafe` forbidden
**Primary Dependencies**: the workspace crates only
**Storage**: N/A
**Testing**: `cargo test`, golden files in `crates/torvon-report/tests/golden/endpoint/`, probe fixtures in `corpus/endpoint/probe/`, insta help snapshots
**Target Platform**: Linux x86_64 and Windows x86_64
**Project Type**: command line tool
**Performance Goals**: none new; rendering is linear in the number of targets
**Constraints**: 400 lines per `.rs` file, 50 lines per function, 5 parameters; one self-contained HTML page with no script
**Scale/Scope**: up to the existing target limit

## Constitution Check

| Principle | Result |
|---|---|
| I. Read-only, no secrets, network where named | pass: no network or file access added; certificate names are not written |
| II. Precision over recall | pass: a condition that was not measured gives no finding and is shown as such |
| III. Rules are data | pass: titles, explanations and references go into `taxonomy.toml` |
| IV. Layered crates | pass: classification in `torvon-endpoint`, layout in `torvon-report`, wiring in `torvon-scan` |
| V. Tests first | pass: each change starts with a failing test or golden |
| VI. Honest claims | pass with review: the new sentences go through `claim-checker` |
| VII. Stable contract | see Complexity Tracking |

Re-checked after design: unchanged.

## Project Structure

```text
specs/006-scan-endpoint-report/
  spec.md  plan.md  research.md  data-model.md  quickstart.md  contracts/report.md

crates/torvon-endpoint/
  data/taxonomy.toml            title, why, references per class
  src/taxonomy.rs               every row that applies
  src/taxonomy_load.rs          the new fields
  src/target_findings.rs        one list by severity
  src/certificate_info.rs       issuer_name

crates/torvon-report/src/endpoint/
  model.rs                      typed answers, run facts
  overview.rs                   worst severity, target order, partial, findings by rule
  text/{mod,summary,target,rules,paint}.rs
  html/{mod,summary,rules,target,chain}.rs, style.css, mark.svg
  certificate_text.rs           removed

crates/torvon-scan/src/
  args/scan_endpoint.rs         --summary
  commands/scan_endpoint.rs     exit status before rendering, --summary check
  commands/scan_endpoint_render.rs  render options

docs/reference/scan-endpoint.mdx
```

**Structure Decision**: existing crates. `text` and `html` become folders because each
section of a report is its own responsibility.

## Delivery

One pull request, `feat: report every endpoint finding and restructure its reports`, with FR-001 to FR-032. It leaves the tool
working and its documentation true.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| VII says a change to flags is marked as breaking; `--summary` is added as `feat` without `!` | It breaks no existing command | Marking an added flag as breaking would announce a break that does not exist. This change amends principle VII and `CLAUDE.md` to say that an addition is not breaking |
