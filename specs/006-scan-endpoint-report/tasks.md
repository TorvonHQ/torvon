# Tasks: Endpoint findings and structured text and HTML reports

**Input**: Design documents from `specs/006-scan-endpoint-report/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/report.md](contracts/report.md), [quickstart.md](quickstart.md)

**Tests**: included. Constitution V requires tests first: write each test task, see it fail, then implement.

**Organization**: one phase per user story. All phases go in one pull request.

The pull request is `feat: report every endpoint finding and restructure its reports`.

There is no setup work: no new crate and no new dependency. Data and model shared by US3 and US4 is in Phase 3.

All paths are from the repository root. Examples and fixtures use only `example.com`, `*.example` and 192.0.2.0/24.

---

## Phase 1: User Story 1 - See every problem of an endpoint in one run (P1) 🎯 MVP

**Goal**: a measured target gets one finding for each condition that holds (FR-001 to FR-004).

**Independent test**: `cargo test -p torvon-endpoint`: a fixture server that accepts RSA key transport and TLS 1.0 gets both findings.

- [X] T001 [P] [US1] Update the fixtures in `corpus/endpoint/probe/` to the new expectations, with every finding in taxonomy order (`expect_class` first, the rest in `expect_also`): `rsa-key-transport.toml` = `kx-rsa-key-transport`, `kx-legacy-protocol`, `kx-hybrid-mlkem`; `legacy-classical.toml` = `kx-classical-only`, `kx-legacy-protocol`; `legacy-protocol.toml` = `kx-legacy-protocol`, `kx-hybrid-mlkem`; drop from `absent_classes` what is now expected and fix the comment lines that say the most severe row wins. Keep in each fixture's `absent_classes` the ids that must not appear
- [X] T002 [US1] In `crates/torvon-endpoint/tests/it/taxonomy_classify.rs`, read the new list in `classes_of` and add tests for: group answers undecided but RSA key transport and TLS 1.1 accepted gives those two findings only; a version or RSA key transport `NotMeasured` gives no finding for it (FR-004); a target whose status is not `ok` gives none; large ClientHello beside RSA key transport keeps taxonomy order; for every fixture the most severe finding equals the one reported before this change, written as a literal table (SC-002). Run and see T001 and T002 fail
- [X] T003 [US1] In `crates/torvon-endpoint/src/taxonomy.rs`, replace `row_id` and `Classification { row, transport_failure }` with `Classification { rows: Vec<&TaxonomyClass> }`: collect RSA key transport, the group row (`group_row`, unchanged), legacy protocol and large ClientHello, each on its own condition, and return them by filtering `taxonomy.classes()` so the order is the taxonomy order. Update the module and field doc comments
- [X] T004 [US1] In `crates/torvon-endpoint/src/target_findings.rs`, set `key_exchange` from `Classification.rows`, and add `TargetFindings::by_severity()` returning key exchange and certificate findings as one list in taxonomy order (FR-005); export nothing new beyond it
- [X] T005 [US1] In the comment at the top of `crates/torvon-endpoint/data/taxonomy.toml`, say that a target takes every `kx-` class that applies and at most one of `kx-classical-only`, `kx-hybrid-mlkem`, `kx-pure-mlkem`
- [X] T006 [P] [US1] Add to `crates/torvon-endpoint/tests/it/to_cbom_kx.rs` a test: a target with RSA key transport, no ML-KEM group and TLS 1.0 accepted produces three `kx-` findings on the TLS component, and the document passes `torvon_cbom::validate_cbom` (SC-004). Fix `crates/torvon-endpoint/src/to_cbom.rs` only if it fails

**Checkpoint**: `cargo test -p torvon-endpoint` passes.

---

## Phase 2: User Story 2 - Read the same findings in every format (P2)

**Goal**: every format lists the same findings; `json` and `html` most severe first (FR-005 to FR-007). Strict order in `text` comes with its new layout in Phase 4.

**Independent test**: one result with three findings rendered as JSON, text and HTML lists the same rule ids.

- [X] T007 [US2] In `crates/torvon-report/tests/it/endpoint_golden.rs`, add a test with a target that has RSA key transport, TLS 1.0 accepted and a classical leaf certificate: JSON lists `kx-rsa-key-transport`, `kx-classical-only`, `kx-legacy-protocol`, `cert-classical-key` in that order; text and HTML contain the class name of each (they do not print rule ids yet); add a hybrid target with a classical leaf and assert the certificate finding comes before the hybrid one in JSON and HTML. See it fail
- [X] T008 [US2] In `crates/torvon-report/src/endpoint/model.rs`, make `findings` hold `TargetFindings::by_severity()` and remove `certificate_finding`; adapt `json.rs` and `html.rs` to the one list, `certificate_text.rs` to find the `cert-` finding in it, and `text.rs` so that the verdict line and the `also:` lines use only `kx-` findings. JSON shape unchanged
- [X] T009 [US2] Regenerate the goldens with `TORVON_BLESS=1 cargo test -p torvon-report --test it endpoint_golden::` and review the diff of `crates/torvon-report/tests/golden/endpoint/` by hand: only order and added findings may change
- [X] T010 [P] [US2] In `docs/reference/scan-endpoint.mdx`, replace the sentence that says a target gets one `kx-` finding with the rule of FR-001 and FR-002, and say that `json` and `html` list the most severe first (FR-008); say nothing about the order of `text` until T030
- [X] T011 [P] [US2] In `specs/005-scan-endpoint/spec.md`, rewrite FR-010 so it no longer says only the most severe row applies, pointing to FR-001 to FR-005 of this spec (FR-008)
- [X] T012 [US2] Phase 2 gate: run `scripts/check.sh --fast`, then `cargo test -p torvon-endpoint -p torvon-report` and `cargo test -p torvon-scan --test it scan_endpoint`; run the `claim-checker` agent on the changed docs, and the `security-reviewer`, `architecture-reviewer` and `rules-reviewer` (fixtures and taxonomy changed) agents on the diff. The full suite runs in CI

**Checkpoint**: every format lists the same findings.

---

## Phase 3: User Story 3 - data and model shared by both reports

**Purpose**: what the new text and HTML layouts need. Blocks Phases 4 and 5.

- [X] T013 [US3] In `crates/torvon-endpoint/tests/it/taxonomy_load.rs`, test that every built-in class has a non-empty `title` and `why` and that each reference has a `label` and an `https://` `url`; add the new keys to the inline TOML of the existing tests. See it fail
- [X] T014 [US3] Add `title: String`, `why: String` and `references: Vec<Reference { label, url }>` to `TaxonomyClass` in `crates/torvon-endpoint/src/taxonomy_load.rs` (`deny_unknown_fields` stays; `references` may be empty) and export `Reference` from `lib.rs`
- [X] T015 [US3] Write `title`, `why` and `references` for the eight classes in `crates/torvon-endpoint/data/taxonomy.toml`, exactly as in the table of [data-model.md](data-model.md). URLs: `https://www.rfc-editor.org/rfc/rfc9325`, `https://www.rfc-editor.org/rfc/rfc8996`, `https://csrc.nist.gov/pubs/fips/203/final` (and `204`, `205`), `https://datatracker.ietf.org/doc/draft-ietf-tls-ecdhe-mlkem/`. `fix`, `severity`, `id` do not change. Run the `claim-checker` agent on the file (FR-019)
- [X] T016 [US3] Test first in `crates/torvon-endpoint/tests/it/certificate_info.rs`, then add `issuer_name: String` to `CertificateInfo` in `crates/torvon-endpoint/src/certificate_info.rs`: organization and common name of the issuer joined by a space (either alone when the other is absent, the full issuer string when both are), sanitised; `unreadable` for an unreadable certificate. Add the field where tests build `CertificateInfo`. It is not added to JSON or CBOM
- [X] T017 [US3] In `crates/torvon-report/src/endpoint/model.rs`, add `RunFacts { tool_version, timestamp, exit_code: u8, fail_on: &'static str, strict_failed: bool }` to `EndpointReport` and to `EndpointReport::build`; give each `EndpointView` typed group answers (name, `GroupClass`, `GroupAnswer`), typed version and RSA answers (`Acceptance`), and each `EndpointFinding` the `title`, `why` and `references`. JSON output stays byte-identical (the golden proves it)
- [X] T018 [US3] Create `crates/torvon-report/src/endpoint/overview.rs` with tests in `crates/torvon-report/tests/it/endpoint_overview.rs` (register it in `tests/it/main.rs`; expose through `lib.rs` only what the test needs, or use `#[cfg(test)]` unit tests in the module): worst severity of a view; target order (worst severity, then `host:port` and SNI; measured without findings next; failed last; FR-011); `partial` = status `ok` and a probed group with no answer (reset or timeout) or not measured, or a version or RSA key transport not measured, ignoring groups never probed; key exchange kind `hybrid` / `pure` / `classical` / `unknown`, with ` + RSA kt`; findings by rule with affected targets, most severe first (FR-014); unmeasured items once each with their targets, including groups with no answer or not measured (FR-015)
- [X] T019 [US3] In `crates/torvon-scan/src/commands/scan_endpoint.rs`, compute the exit status before rendering and pass `RunFacts` to `scan_endpoint_render::render_all`, using one `run_stamp::for_this_run` stamp for both the CBOM and the HTML page (`SOURCE_DATE_EPOCH` applies), built only when `cbom` or `html` is requested, so `-f text` and `-f json` do not start failing on a bad `SOURCE_DATE_EPOCH`; `RunFacts.timestamp` is an `Option`; add `FailOn::word()` in `crates/torvon-scan/src/args/choices.rs` returning the option value

**Checkpoint**: `cargo test -p torvon-endpoint -p torvon-report` passes with JSON unchanged.

---

## Phase 4: User Story 3 - Find the worst endpoint and compare hosts in the text report (P2)

**Goal**: the text layout of [contracts/report.md](contracts/report.md) and `--summary` (FR-009 to FR-021, FR-031, FR-032).

**Independent test**: render a fixed set of targets and compare with `tests/golden/endpoint/report.txt`.

### Tests

- [X] T020 [US3] In `crates/torvon-report/tests/it/endpoint_golden.rs`, extend the fixed results to cover: several findings on one target, the same rule on two targets, a `partial` target (a group reset), a failed target, an unidentified and a recognized terminator, a client certificate request, a chain of two certificates, a measured target that sent no certificate, an invalid chain, a long host name and a group list that wraps. Goldens: `report.txt` (no color) and `report-summary.txt` (`--summary`)
- [X] T021 [US3] Create `crates/torvon-report/tests/it/endpoint_text.rs` (register in `tests/it/main.rs`): header has no date (FR-010); summary order and `FAILED` (FR-011); each fix appears exactly once (SC-006); `OK` only on the four lines of FR-013, never on the chain verdict or validity of an invalid or expired chain, never with an unmeasured part; a group reset in a `partial` target is named under `Not measured` with `--summary` (FR-015); "not accepted", never "refused", for groups and versions (FR-006); color output with escape codes stripped equals the plain output, and plain has no `\x1b` (FR-017); a long value is written whole (FR-018); control characters from a certificate are escaped; only the leaf certificate is listed (FR-020); two renders are identical (SC-007). See them fail

### Implementation

Each block's labels, order and columns are in [contracts/report.md](contracts/report.md): severity or `OK` at column 80, lists wrap before column 90.

- [X] T022 [US3] Turn `crates/torvon-report/src/endpoint/text.rs` into `text/mod.rs`: `EndpointTextReporter { color: bool, summary_only: bool }` composing header, summary, target blocks (left out when `summary_only`), findings, not measured and result in the order of FR-009; delete `certificate_text.rs`, moving the lines `html.rs` still uses into `html.rs` until Phase 5 replaces them
- [X] T023 [P] [US3] `crates/torvon-report/src/endpoint/text/paint.rs`: color by severity when enabled, right-aligned marker, wrapping of lists; width counted without escape codes
- [X] T024 [US3] `crates/torvon-report/src/endpoint/text/summary.rs`: the `Summary` table (`HOST`, `KEY EXCHANGE`, `CERTIFICATE` = leaf key and size or curve, `WORST`), `partial` marked in the line (FR-031)
- [X] T025 [US3] `crates/torvon-report/src/endpoint/text/target.rs`: one block per target (FR-012). Key exchange: negotiated, accepted, RSA transport, versions, `not measured` when partial ("no answer (reset)", "not measured (reason)"). Certificate: key, signature, subject, issuer name, valid, sha256, chain verdict and count, client certificate request. Terminator: provider, evidence, origin or unidentified note. Then the rule ids. Markers: RSA line `kx-rsa-key-transport`; versions line `kx-legacy-protocol`; accepted line `kx-classical-only` or `kx-large-client-hello`; key line the `cert-` finding. `OK` as FR-013 says. Without a certificate, say that none was sent. A failed target: status, reason and "nothing was measured"
- [X] T026 [US3] `crates/torvon-report/src/endpoint/text/rules.rs`: `Findings` (severity, id, title, targets, why, fix, note; FR-014), `Not measured` (FR-015) and `Result` (reached, failed, counts by severity, exit code, `--fail-on`, and `--strict` when it made the exit code 1; FR-016)
- [X] T027 [US3] Test first in `crates/torvon-scan/tests/it/scan_endpoint_args.rs` (`--summary` without `text` in `--format` or `TORVON_FORMAT` exits 2 with `--summary applies to --format text`; with `text` it does not change the exit code), then add `--summary` to `crates/torvon-scan/src/args/scan_endpoint.rs` with its help line and the check in `check_formats` of `commands/scan_endpoint.rs` (FR-032). Also amend principle VII in `.specify/memory/constitution.md` (version 1.2.0) and the matching line of `CLAUDE.md`: a change that breaks an existing use of the contract is marked as breaking, an addition is not; say why in the pull request description
- [X] T028 [US3] Pass color to the text reporter: in `crates/torvon-scan/src/commands/mod.rs` give `scan_endpoint::run` `matches!(presentation, Presentation::Table { color: true })`, never with `--out`; pass it and `--summary` through `commands/scan_endpoint_render.rs` to `EndpointTextReporter { color, summary_only }`; update the unit test in `commands/scan_endpoint.rs`. `-v` and `--quiet` keep their meaning (FR-021)
- [X] T029 [US3] Update the expected lines in `crates/torvon-scan/tests/it/scan_endpoint_cli.rs` (and any other test of `scan_endpoint` text), accept the new help in `crates/torvon-scan/tests/it/snapshots/it__help__scan_endpoint.snap`, bless `report.txt` and `report-summary.txt` and review them by hand
- [X] T030 [US3] In `docs/reference/scan-endpoint.mdx`, document the text layout, `partial`, `--summary` and when color is used, with an example on `example.com`; say there that `text` lists the most severe first; add `--summary` where `docs/cli/` lists the options; check `docs/guides/` for text that quotes the old output
- [X] T031 [US3] Phase 4 gate: `scripts/check.sh --fast`, `cargo test -p torvon-endpoint -p torvon-report`, `cargo test -p torvon-scan --test it -- scan_endpoint help::`, `claim-checker` on the docs and new strings, `security-reviewer`, `architecture-reviewer` and `rules-reviewer` (taxonomy changed) on the diff. The full suite runs in CI

**Checkpoint**: the text layout is complete; `html` still has its old layout.

---

## Phase 5: User Story 4 - Share a report that can be read in a browser (P3)

**Goal**: FR-022 to FR-030. Depends on Phase 3 and on the target order and wording of Phase 4.

**Independent test**: the golden page, opened from disk in light mode, dark mode and print preview.

- [X] T032 [US4] In `crates/torvon-report/tests/it/endpoint_golden.rs`, change `a_certificate_name_cannot_add_markup_to_the_page`: forbid `<script`, `src=`, `<link`, `@import`, `url(`, and any `http://` or `https://` that is not a reference URL of the built-in taxonomy; add a hostile host name and provider evidence
- [X] T033 [US4] Create `crates/torvon-report/tests/it/endpoint_html.rs` (register in `tests/it/main.rs`): section order (FR-022); run facts with date, version, counts, exit code and `--fail-on` (FR-023); summary rows worst first, each linking to `#target-N` (FR-024, SC-008); no anchor built from a host (FR-029); findings rows with title, id, targets, why, reference links, fix (FR-025); one section per target with addresses, SNI, groups split in hybrid, pure and classical, chain table with whole fingerprints, terminator and origin note (FR-026); no DNS name of a certificate (FR-027); failed, partial, unidentified and client certificate shown (FR-028); two instants differ only in the date (SC-007). See them fail
- [X] T034 [US4] Turn `crates/torvon-report/src/endpoint/html.rs` into `html/mod.rs` with `style.css` (light, `prefers-color-scheme: dark`, `@media print`; severity always written as a word; FR-030) and `mark.svg`, a copy of `docs/logo/light.svg` without the `xmlns` attribute and with a fill that reads in dark mode; keep the CSP `default-src 'none'; style-src 'unsafe-inline'`
- [X] T035 [P] [US4] `crates/torvon-report/src/endpoint/html/summary.rs`: header and summary table with severity counts
- [X] T036 [P] [US4] `crates/torvon-report/src/endpoint/html/rules.rs`: findings table and not measured
- [X] T037 [P] [US4] `crates/torvon-report/src/endpoint/html/target.rs`: one `<section id="target-N">` per target
- [X] T038 [P] [US4] `crates/torvon-report/src/endpoint/html/chain.rs`: the certificate table and chain verdict; remove the last use of the old certificate lines. Every server value goes through `crate::html::escape::shown`
- [X] T039 [US4] Bless `tests/golden/endpoint/report.html`, review it, and open it in a browser in light, dark and print preview at a narrow and a wide window
- [X] T040 [US4] In `docs/reference/scan-endpoint.mdx`, describe the HTML report; if `html` is still a hidden value in `crates/torvon-scan/src/args/scan_endpoint.rs`, leave it hidden and say nothing new about the option
- [X] T041 [US4] Phase 5 gate: walk through [quickstart.md](quickstart.md), run `scripts/check.sh --fast`, `cargo test -p torvon-report`, `cargo test -p torvon-scan --test it scan_endpoint`, and the `security-reviewer` (page escaping) and `architecture-reviewer` agents on the diff. The full suite runs in CI

---

## Dependencies

```text
Phase 1 (US1) -> Phase 2 (US2) -> Phase 3 -> Phase 4 (US3) -> Phase 5 (US4)
```

Within a phase, tests come before the code they cover. T003 before T004; T008 after T004; T014 before T015; T017 before T018; T019 after T017; T022 before T023 to T026 compile together.

## Parallel opportunities

- Phase 1: T001 and T006 (different files).
- Phase 2: T010 and T011.
- Phase 4: none; T024 to T026 use `paint.rs`.
- Phase 5: T035 to T038 once `html/mod.rs` declares them.

## Implementation strategy

MVP is Phases 1 and 2 (T001 to T012): they close the case where one problem hides another, and need no layout work. Text and HTML follow, each with its own review of the goldens.
