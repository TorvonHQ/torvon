# Tasks: Versioned JSON Reports

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/json-reports.md](contracts/json-reports.md), [quickstart.md](quickstart.md)

**Branch**: `bugfix/014-json-report-schemas`

**Tests**: requested. Tests are written before the code they cover.

## Testing approach

- `cargo check -p torvon-report --all-targets` at each checkpoint; the tests run in Phase 6.
- No new dependency: `jsonschema` is already a dev-dependency.
- `R` below means `crates/torvon-report`.

## Phase 1: Setup

- [X] T001 In `.gitattributes` add `crates/torvon-report/schemas/*-v1.schema.json text eol=lf` and `docs/schemas/** text eol=lf`; make sure `R/schemas/findings-v1.schema.json` has LF line endings in the working tree

## Phase 2: Foundational (blocks all stories)

- [X] T002 Create `R/tests/it/schema_check/mod.rs` and add `mod schema_check;` to `R/tests/it/main.rs`. It exposes `published_errors(schema_text, document) -> Vec<String>` (validate with the file as it is) and `strict_errors(schema_text, document) -> Vec<String>` (validate with a copy changed in memory, recursively: every object that has `properties` and no `additionalProperties` gets `additionalProperties: false`; every object that has `examples` gets `enum` with the same values). It also exposes `closing_keywords(schema_text) -> Vec<String>`, which reports any `enum`, any `additionalProperties: false` and any `const` other than `properties.schema`

## Phase 3: User Story 1 - A real findings report passes its own schema (P1)

**Goal**: the findings schema accepts every real report, and published lists are open.

**Independent test**: every `corpus/golden/*.findings.json` passes the published and the strict check.

- [X] T003 [US1] Create `R/tests/it/findings_schema.rs` (add `mod findings_schema;` to `R/tests/it/main.rs`): read every `../../corpus/golden/*.findings.json` from `CARGO_MANIFEST_DIR`, fail if there is none, and assert that `published_errors` and `strict_errors` are empty, with the file name in the message. Add a test that a sample report with an unknown field, and one with `language` = `"rust"`, passes published and fails strict. Add a test that `closing_keywords` of the published schema is empty
- [X] T004 [US1] In `R/schemas/findings-v1.schema.json`: replace every `enum` with `"type": "string", "examples": [...]` (language in `no_post_quantum_detection` and `coverage.languages[].language`, both with `terraform`; `$defs.severity`; `$defs.context`; `finding.pqc`, `family`, `track`, `status`, `asset`, `mode`; `incomplete[].reason`; `library.package_type`, `relation`); replace the `const` of `library.severity` with `examples: ["informational"]`; remove every `"additionalProperties": false`. Keep `"schema": { "const": 1 }` and every `required`
- [X] T005 [US1] In `R/tests/it/findings_json.rs`: make `schema_errors` call `schema_check::strict_errors`, so the existing unnamed-key, incomplete-reason, mode and written-name tests stay strict

- [X] T006 [US1] In `R/tests/it/findings_schema.rs` assert, for each list, that every value the code can write is in the schema's `examples` (the schema may hold more): `Severity::ALL` in `$defs.severity`; `ALL` of the context, asset kind, `Mode`, `Pqc`, `Family`, `Track`, `Status`, package type and relation enums of `torvon-cbom` in their lists; `IncompleteReason::ALL` in `incomplete[].reason`; `torvon_rules::Language::ALL` in both language lists, leaving out only a value that no report can carry, named with the reason in a comment. Take the enum names from `crates/torvon-cbom/src/contract/` and `crates/torvon-rules/src/rule.rs`

**Checkpoint**: `cargo check -p torvon-report --all-targets`.

## Phase 4: User Story 2 - The endpoint report is a versioned contract (P2)

**Goal**: the endpoint JSON has `schema`, `tool` and its own schema.

**Independent test**: the endpoint golden and rendered reports pass the published and the strict check.

- [X] T007 [US2] Create `R/tests/it/endpoint_schema.rs` (add `mod endpoint_schema;` to `R/tests/it/main.rs`): validate `R/tests/golden/endpoint/report.json` and the renderings of `report_of(&rich_results())`, of one failed target only, and of no target, with both checks. Assert `schema` = 1 and `tool` = the fixture tool line. Assert that a new group name, TLS version name and `ruleId` pass both checks, that an unknown field passes published and fails strict, and that `closing_keywords` of the published schema is empty
- [X] T008 [US2] Create `R/schemas/endpoint-v1.schema.json` (draft 2020-12, title `torvon.findings.json of scan endpoint, schema 1`, no `enum`, no closed object) following `data-model.md`. Required at the top: `schema` (const 1), `tool`, `targets`. Per target: the fields in `data-model.md`. `address`, `sni`, `negotiatedGroup`: string or null. `certificates[]`: `keyBits` integer or null, `curve` string or null, `position` integer, the rest strings. `examples` only for: `status` (ok, unreachable, refused, timeout, tls-error, invalid); `severity` (informational, low, medium, high, critical); `rsaKeyTransport` and `versions` values (accepted, not-accepted, not-measured); `groups` values (accepted, not-accepted:alert, not-accepted:closed, not-accepted:reset, not-accepted:timeout, not-accepted:older-version, not-measured); `validation.result` (valid, invalid, not-verifiable, not-run); `terminator.kind` (cdn, reverse-proxy, cloud-load-balancer). Plain strings: `validation.reason` (or null), group names, version names, `ruleId`, `class`, algorithm names, `provider`, `evidence`
- [X] T009 [US2] In `R/tests/it/endpoint_schema.rs` assert that every value the code can write is in the `examples` of `R/schemas/endpoint-v1.schema.json`: `status` (`TargetStatus`), `severity` (`Severity::ALL`), `rsaKeyTransport` and `versions` (`acceptance_text` of every `Acceptance`), `groups` (`answer_text` of every `GroupAnswer`, with every `Behaviour`), `validation.result` (`ChainValidation`), `terminator.kind` (`TerminatorKind`). Those without `ALL` are listed in the test next to an exhaustive `match`, so a new variant stops the build until it is added. No production code changes
- [X] T010 [US2] In `R/src/endpoint/model.rs` add `pub tool: String` to `RunFacts` (doc: the tool line of the reports; `tool_version` stays for text and HTML); set `tool: "torvon 0.0.0 (REV) cyclonedx-1.6 rules-0".to_string()` in `run_facts()` of `R/tests/it/endpoint_fixture.rs`
- [X] T011 [US2] In `R/src/endpoint/json.rs` render `{"schema": 1, "targets": ..., "tool": visible(&report.run.tool)}`, with the number in a `SCHEMA_NUMBER` constant and a doc line saying it is independent of the findings number
- [X] T012 [US2] In `crates/torvon-scan/src/commands/mod.rs` pass `rules.catalogue_len()` to `scan_endpoint::run`; in `crates/torvon-scan/src/commands/scan_endpoint.rs` build `version_line::tool_line(count)` and pass it to `scan_endpoint_render::render_all`; in `crates/torvon-scan/src/commands/scan_endpoint_render.rs` put it in `RunFacts.tool` (at most 5 parameters per function)
- [X] T013 [US2] In `crates/torvon-scan/tests/it/scan_endpoint_cli.rs` assert, on an existing JSON run, that `tool` equals the trimmed output of `torvon --version`

**Checkpoint**: `cargo check -p torvon-report --all-targets`.

## Phase 5: User Story 3 - A consumer finds the schema and relies on the rule (P3)

**Goal**: reports point to schemas that are published with a stated rule.

**Independent test**: each report's `$schema` equals the `$id` of its schema and of the published copy; the docs check fails on a differing copy.

- [X] T014 [US3] In `R/tests/it/findings_schema.rs` and `R/tests/it/endpoint_schema.rs` assert that the report's `$schema` equals the schema's `$id` and the address in `contracts/json-reports.md`; in `R/tests/it/findings_json.rs` add `$schema` first in the sorted top-level keys and change the `starts_with` assertion to `{\n  "$schema":`
- [X] T015 [US3] In both files of `R/schemas/` add `"$id"` with the report's address and a `"$schema": { "type": "string" }` property; it is required in the endpoint schema and optional in the findings schema (`research.md`, section 6)
- [X] T016 [US3] In `R/src/findings_json/mod.rs` and `R/src/endpoint/json.rs` add the `"$schema"` field with the address as a constant; update the module docs to name the schema file
- [X] T017 [US3] Copy `R/schemas/findings-v1.schema.json` to `docs/schemas/findings/v1.json` and `R/schemas/endpoint-v1.schema.json` to `docs/schemas/endpoint/v1.json`
- [X] T018 [US3] In `scripts/check-docs.sh`, before the final result, `cmp -s` each of the two pairs and call `bad "<copy> differs from <source>"` (also when the copy is missing)
- [X] T019 [P] [US3] Create `docs/reference/json-reports.mdx` (with `title` and `description`): the two reports and that both are written as `torvon.findings.json`, the three top-level fields, links to `/schemas/findings/v1.json` and `/schemas/endpoint/v1.json`, and the versioning rule of `contracts/json-reports.md`. Add `reference/json-reports` to the "Rules and formats" group of `docs/docs.json`, and link to the page from the part of `docs/reference/scan-endpoint.mdx` that describes the report formats
- [X] T020 [P] [US3] In `R/schemas/README.md` add the `endpoint-v1.schema.json` row, and say that lists are `examples`, that tests close them, and that the copies in `docs/schemas/` must be identical

**Checkpoint**: `cargo check -p torvon-report --all-targets`.

## Phase 6: Polish and verification

- [X] T021 Run `TORVON_BLESS=1 cargo test -p torvon-scan --test it report_golden::` and `TORVON_BLESS=1 cargo test -p torvon-report --test it endpoint_golden::the_json`
- [X] T022 Review the diff of `corpus/golden` and `R/tests/golden`: only `*.findings.json` and `endpoint/report.json` change, and only by `$schema` (both), `schema` and `tool` (endpoint)
- [X] T023 Run `cargo test -p torvon-report`; fix the cause of any failure
- [ ] T024 Run `scripts/check.sh` once; fix the cause of any failure and run it again
- [X] T025 Change one character of `docs/schemas/endpoint/v1.json`, confirm `scripts/check-docs.sh` fails and names it, then restore the copy
- [X] T026 Record in `specs/014-json-report-schemas/spec.md` and `research.md` what stays out of scope (finding ids, repository or commit data, timestamps) and what only a deploy can confirm (the serving of `.json`)

## Dependencies

- Phase 1 → Phase 2 → US1 → US2 → US3 → Phase 6.
- US1 stands alone and is the MVP. US2 needs only T002. US3 needs the schemas of US1 and US2.
- T010 → T011 → T012 → T013. T015 and T016 → T017 → T018.

## Parallel opportunities

Little: most tasks share the schema files or `main.rs`. T019 and T020 can run alongside T018.

## Implementation strategy

1. MVP: Phases 1 to 3 fix the defect (the findings schema rejects real reports).
2. Then US2, then US3. Each checkpoint compiles.
