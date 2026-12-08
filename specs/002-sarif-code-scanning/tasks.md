# Tasks: SARIF output ready for GitHub code scanning

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/sarif-output.md](contracts/sarif-output.md), [quickstart.md](quickstart.md)

Tests come first (constitution V). Run them per crate (`cargo test -p <crate>`).

## Phase 1: Setup

- [X] T001 Add the official OASIS SARIF 2.1.0 schema as `crates/torvon-report/schemas/sarif-2.1.0.schema.json` (from https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json, unchanged; if that address fails, take the same file from another OASIS address) and record the address used, its origin and license notice in `crates/torvon-report/schemas/README.md`
- [X] T002 In `crates/torvon-report/tests/sarif.rs`, add a test that validates the rendered document of the existing fixtures against that schema with `jsonschema`, offline (FR-010); it should pass on the current output

## Phase 2: Foundational

None. The three stories share files but have no common prerequisite beyond Phase 1.

## Phase 3: User Story 1 - Triage findings by severity (P1)

**Goal**: alerts show Critical, High, Medium or Low and can be filtered by `pqc-vulnerable`.
**Independent test**: each rule in the SARIF has the `security-severity` of [data-model.md](data-model.md) and the tags of the contract.

- [X] T003 [US1] In `crates/torvon-report/tests/sarif.rs`, add failing tests: `security-severity` strings "9.5", "8.0", "5.5", "2.0" per severity; a rule with mixed severities takes the highest; tags `["security"]`, plus `pqc-vulnerable` only for vulnerable rules; driver has `semanticVersion` equal to `version` and `informationUri` `https://github.com/TorvonHQ/torvon`; both versions absent when the tool line has none; a finding with `line: None` gets `region.startLine` 1
- [X] T004 [US1] Extend `crates/torvon-report/schemas/sarif-structure.schema.json` with rule `properties` (`security-severity`, `tags`), driver `semanticVersion` and `informationUri`, and make `region` required
- [X] T005 [P] [US1] In `crates/torvon-report/src/sarif/rule_value.rs`, add rule `properties`: pass the finding's `Pqc` in `Source` and map severity to the score; omit `security-severity` for informational
- [X] T006 [P] [US1] In `crates/torvon-report/src/sarif/driver_value.rs`, add `semanticVersion` and `informationUri`
- [X] T007 [P] [US1] In `crates/torvon-report/src/sarif/result_value.rs`, always write `region.startLine`, using 1 when the line is unknown (FR-009)

## Phase 4: User Story 2 - Read the alert list (P1)

**Goal**: each alert has a short title; the recommendation stays in the description and help.
**Independent test**: every rule that can report above `info` has a title of 1 to 80 characters and it is the SARIF `shortDescription`.

- [X] T008 [US2] Add failing tests: in `crates/torvon-rules/tests/loader_valid.rs` and `loader_invalid.rs` that `title` is read, optional, and rejected when empty or over 80 characters; in `crates/torvon-rules/tests/catalogue.rs` that every built-in rule whose `severity` or `severity_by_key_size.severity` is above `info` has a title (FR-004)
- [X] T009 [US2] Add `title: Option<String>` to `Rule` in `crates/torvon-rules/src/rule.rs` (`Rule::new` sets `None`, signature unchanged), read and validate it in `crates/torvon-rules/src/rule_fields.rs` (add to the known fields; limit constant in `rule_limits.rs`; same character checks as `recommendation`), and, in `crates/torvon-rules/tests/previous_rules_unchanged.rs`, drop the `title` field from the `Debug` text before hashing (both `title: None,` and the three-line `title: Some(` form), so the recorded snapshot stays unchanged and is not re-blessed
- [X] T010 [P] [US2] Write titles in `crates/torvon-rules/rules/java.toml` for every rule above `info`: English, at most 80 characters, true of everything the rule matches (name no single algorithm when it matches several), no secret values, no regulatory or timeline claims
- [X] T011 [P] [US2] Same as T010 for `crates/torvon-rules/rules/csharp.toml` and `csharp-config.toml`
- [X] T012 [P] [US2] Same as T010 for `crates/torvon-rules/rules/js.toml` and `ts.toml`, with identical wording for the same check across languages
- [X] T013 [P] [US2] Document the `title` field in `crates/torvon-rules/rules/README.md`
- [X] T014 [US2] Add failing tests in `crates/torvon-report/tests/sarif.rs`: `shortDescription` is the rule title, `fullDescription` and `help` are the recommendation, and a rule id with no title falls back to the recommendation
- [X] T015 [US2] In `crates/torvon-report/src/model/report.rs`, add `rule_titles: BTreeMap<String, String>` filled from `input.rules.rules()`; use it in `crates/torvon-report/src/sarif/rule_value.rs` (through `driver_value.rs`), passing titles through `visible()` (after T005 and T006)

## Phase 5: User Story 3 - Findings become alerts, inventory on request (P1)

**Goal**: no informational finding or declared library in the SARIF unless `--sarif-inventory` is given; CBOM, JSON and HTML unchanged.
**Independent test**: a tree with only inventory entries and libraries gives 0 results and 0 rules, with `executionSuccessful: true`; with `--sarif-inventory` it lists them all.

- [X] T016 [US3] Change tests to the new behavior: in `crates/torvon-report/tests/sarif.rs` add cases for informational-only input, no partial mark from omitted entries, the 25,000 cap applied after the filter, and informational findings beyond `MAX_LISTED_FINDINGS` not counted in `findings_left_out`; with inventory on, expect informational results as `note` with no `security-severity`, and `findings_left_out` counting every omitted entry; in `crates/torvon-report/tests/libraries.rs` and `tests/pqc.rs` expect today's entries with inventory on and none of the informational ones by default
- [X] T017 [US3] In `crates/torvon-report/src/model/report.rs`, add `above_informational_left_out: u32`: findings above informational in `input.content` minus those listed (after T015)
- [X] T018 [US3] In `crates/torvon-report/src/sarif/mod.rs`, add `include_inventory: bool` (default false) to `SarifReporter`; when false, list only findings above informational and no libraries, then apply `MAX_SARIF_RESULTS`; update callers of the unit struct to `SarifReporter::default()`
- [X] T019 [US3] In `crates/torvon-report/src/sarif/run_status.rs`, take `findings_left_out` from `above_informational_left_out` plus the SARIF cap when inventory is off; keep `coverage.findings_left_out` when it is on
- [X] T020 [US3] Add failing tests in `crates/torvon-scan/tests/scan_formats.rs` for `--sarif-inventory` (off by default, on lists inventory, no effect without `sarif`), and update `scan_formats_agreement.rs` so the default SARIF is compared with the findings JSON filtered to severities above informational
- [X] T020a [US3] Add `--sarif-inventory` to `crates/torvon-scan/src/args/scan_repo.rs` with a one-line help text, and pass it to `SarifReporter` in `crates/torvon-scan/src/commands/report_render.rs` (group `formats` and the flag so `render_all` keeps at most 5 parameters); review and accept the insta snapshot of the help screen

## Phase 6: Polish

- [X] T020b In `crates/torvon-report/tests/sarif_golden.rs`, add a test that validates every `corpus/golden/*.sarif` against `schemas/sarif-2.1.0.schema.json` (FR-010, SC-004)
- [X] T021 Run `TORVON_BLESS=1 cargo test -p torvon-scan --test report_golden`, review the diff of `corpus/golden/*.sarif` against the contract, and confirm no `.cbom.json`, `.json` or `.html` golden changed (SC-005)
- [X] T022 [P] Document in `docs/guides/ci.mdx` what the SARIF contains and leaves out, add `--sarif-inventory` to `docs/cli/flags-and-exit-codes.mdx`, and say in the guide that the repository root is the folder to scan (FR-013); add the sources to `specs/001-mintlify-docs/contracts/fact-sources.md`
- [X] T023 Run the `rules-reviewer`, `claim-checker`, `security-reviewer` and `architecture-reviewer` agents on the diff and fix what they confirm
- [X] T024 Run `scripts/check.sh`
- [ ] T025 Do the real upload in [quickstart.md](quickstart.md) and record the result in `research.md` R7 (SC-001 to SC-004)

## Dependencies

- T001 → T002 → the stories.
- US1: T003, T004 → T005, T006, T007.
- US2: T008 → T009 → T010 to T013; T014 → T015.
- US3: T016 → T017 → T018 → T019 → T020 → T020a.
- US1, US2 and US3 each deliver on their own, but they edit `rule_value.rs`, `mod.rs` and `sarif.rs` in common: do them in order.
- Polish comes after all stories.

## Parallel opportunities

- US1: T005, T006, T007.
- US2: T010, T011, T012, T013.
- Polish: T022.

## Implementation strategy

MVP is US1: severity labels, with no rule data change. Then US2 (the 134 titles), then US3, in the numbered order: T017 needs T015. Release the three together, and say in the release that the SARIF no longer lists informational entries by default and that `--sarif-inventory` brings them back.

If committing in steps: one Conventional Commit per story (`feat(report)`, `feat(rules)`).

## Phase 7: Convergence

- [X] T026 In `crates/torvon-report/tests/sarif.rs`, add a test that validates against `schemas/sarif-2.1.0.schema.json` the output of `SarifReporter { include_inventory: true }` for a report with informational findings and declared libraries per FR-010 (partial)
