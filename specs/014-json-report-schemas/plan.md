# Implementation Plan: Versioned JSON Reports

**Branch**: `bugfix/014-json-report-schemas` | **Date**: 2026-12-29 | **Spec**: [spec.md](spec.md)

## Summary

Make the findings schema accept the real output, give the endpoint JSON a number, a tool line and a schema, point both reports to their schema, publish exact copies with the docs, and keep the published schemas open while the tests stay strict.

The design has one schema file per report. Value lists are written as `examples` (open for consumers). The tests derive a strict copy in memory that turns `examples` into `enum` and closes every object that names its properties.

## Technical Context

**Language/Version**: Rust (workspace edition), Bash for the docs check

**Primary Dependencies**: `serde_json`; `jsonschema` (already a dev-dependency of `torvon-report`). No new dependency.

**Storage**: N/A

**Testing**: `cargo test -p torvon-report`, then `scripts/check.sh`

**Target Platform**: Windows, Linux, macOS

**Project Type**: CLI

**Performance Goals**: N/A

**Constraints**: no network for the schema addresses; deterministic output

**Scale/Scope**: two schemas, two top-level writers, one docs page

## Constitution Check

| Principle | Status |
|---|---|
| I. Read-only, no secrets, network only where named | Pass. The new fields are constants and the version line. |
| II, III. Precision, rules as data | Not touched. |
| IV. Layered crates | Pass. `torvon-report` writes the fields; `torvon-scan` only passes the tool line. |
| V. Tests first, gates green | Pass. Tests are written before the code and run once all tasks are written. |
| VI. Honest claims | Pass. The docs page states only the versioning rule. |
| VII. Stable contract | Pass. Only additions; no field renamed or removed. |

Re-check after design: unchanged.

## Project Structure

```text
specs/014-json-report-schemas/   spec, plan, research, data-model, contracts/, quickstart

crates/torvon-report/
├── schemas/findings-v1.schema.json   $id, $schema field, terraform, open lists
├── schemas/endpoint-v1.schema.json   new
├── schemas/README.md                 new row
├── src/findings_json/mod.rs          $schema
├── src/endpoint/json.rs              $schema, schema, tool
├── src/endpoint/model.rs             RunFacts gains the tool line
└── tests/it/
    ├── schema_check/mod.rs           new: published and strict validation
    ├── findings_schema.rs            new: corpus goldens and open/strict behavior
    ├── endpoint_schema.rs            new: endpoint goldens and rendered reports
    └── findings_json.rs, libraries.rs, endpoint_fixture.rs   adjusted

crates/torvon-scan/src/commands/   mod.rs, scan_endpoint.rs, scan_endpoint_render.rs
crates/torvon-scan/tests/it/scan_endpoint_cli.rs
docs/schemas/{findings,endpoint}/v1.json   copies
docs/reference/json-reports.mdx, docs/docs.json
docs/reference/scan-endpoint.mdx
scripts/check-docs.sh, .gitattributes
corpus/golden/*.findings.json, crates/torvon-report/tests/golden/endpoint/report.json   regenerated
```

**Structure Decision**: existing crates. The schema logic stays in tests; no production code reads a schema.

## Complexity Tracking

No violation.
