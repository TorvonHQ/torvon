# Tasks: Readable text report for `scan repo` and a useful `--verbose`

**Input**: `specs/010-scan-repo-text/` ([spec](spec.md), [plan](plan.md), [research](research.md), [data model](data-model.md), [contract](contracts/text-report.md), [quickstart](quickstart.md))

**Tests**: included. The constitution asks for the test that states the behavior first: write it, see it fail, then implement.

**Rules for every task**: no `unwrap`, `expect` or `panic` outside tests; functions of at most 50 lines and 5 parameters; at most 400 lines per `.rs` file; no `utils`, `helpers`, `common` or `manager` names. Run `cargo test -p <crate>` for the crate changed. Fixtures use invented projects only. Commit only when the user asks.

**Delivery**: one pull request from `feature/010-scan-repo-text`. No intermediate state ships, so the temporary measures of T023, T024 and T034 (keeping the stage lines) are skipped: T035 and T036 are done together with them.

## Phase 1: Setup

- [X] T001 Create the branch `feature/010-scan-repo-text` from `main`; keep the untracked `specs/010-scan-repo-text/`, and confirm `.specify/feature.json` points to it

## Phase 2: Foundational (blocks US1 to US4)

- [X] T002 Move `crates/torvon-report/src/endpoint/text/heading.rs` and `paint.rs` to a new module `crates/torvon-report/src/text_layout/` (`mod.rs`, `heading.rs`, `paint.rs`), make the items `pub(crate)`, update the imports in `endpoint/text/*.rs` and `lib.rs`; the endpoint golden files in `crates/torvon-report/tests/golden/endpoint` must pass unchanged
- [X] T003 Add `crates/torvon-report/src/text_layout/wrap.rs`: wrap a paragraph at spaces to a width of 89 characters with a first-line prefix and a continuation indent, never cutting a word; unit tests in the same file (short text, long word, exact width)
- [X] T004 [P] In `crates/torvon-detect/src/scan/not_measured.rs` name the three sentences of the contract as `pub const LIMIT_LANGUAGES`, `LIMIT_INDIRECTION`, `LIMIT_KEY_FILES` (the entries that start "Source code in languages other than", "Cryptography reached through wrappers", "Committed key, keystore"), use them inside `NOT_MEASURED` without changing text or order, export them from `lib.rs` and re-export them in `crates/torvon-report/src/model/mod.rs`
- [X] T005 Extend the report model, with tests in `crates/torvon-report/tests/it/model.rs`: `Coverage.config_files` and `manifest_files` from `ScanSummary` in `model/coverage.rs`; `GroupLocation.finding` (index into `Report.findings`) in `model/groups.rs`; `PqcSummary.vulnerable_in_tests`, counted over every finding, in `model/pqc.rs`. The `json`, `html` and `sarif` outputs and their goldens must not change

## Phase 3: US1, understand the first scan (P1)

**Goal**: `scan repo --format text` writes the report of the contract.
**Independent test**: render fixed scan results and compare with golden files.

- [X] T006 [US1] Write `crates/torvon-report/tests/it/repo_text.rs` (register it in `tests/it/main.rs`) with golden files under `crates/torvon-report/tests/golden/repo/` (`TORVON_BLESS=1` rewrites, as `endpoint_golden.rs` does), built from the fixtures of `tests/it/report_fixture`: findings in code and tests; all findings in tests; one rule in tests and code; one rule with two recommendations; a finding without line; a rule without title; more than 8 algorithms, 20 code rules, 10 test rules and 5 places; a path with a control and a bidirectional character; `signature with SHA-256`; a post-quantum finding and libraries with and without version; a key, a certificate, a material and an `unspecified` protocol finding (FR-033)
- [X] T007 [US1] Create `crates/torvon-report/src/repo_text/mod.rs` with `pub struct TextReporter { pub tool_version: &'static str, pub color: bool, pub exit_code: u8, pub fail_on: &'static str, pub strict_failed: bool }` implementing `Reporter` (`src/reporter.rs`), joining the sections in the order of FR-005; export it from `src/lib.rs`
- [X] T008 [P] [US1] `repo_text/header.rs`: `Torvon Scan <version> · repo · <n> source files (ts 40, js 2)`, languages with files only, in the order of `Report.coverage.languages`; no date or time
- [X] T009 [P] [US1] `repo_text/algorithm_line.rs`: derive the algorithm lines from `Report.findings` above informational: shown name (research R12; FR-033 for keys, certificates, protocols and material, using `FindingView.asset`), uses (R11, joined by `, `, `-` when not vulnerable), counts outside and in tests, worst severity outside tests or `<SEVERITY> · tests only`, order R13; table tests for R11 and R12
- [X] T010 [US1] `repo_text/summary.rs`: the `Summary` table (`ALGORITHM`, `QUANTUM-VULNERABLE`, `CODE`, `TESTS`, `WORST`), columns as wide as their content, counts right aligned, at most 8 lines then `  and <n> more`, color through `text_layout::Paint` on the severity word only
- [X] T011 [US1] `repo_text/findings.rs`: from `Report.groups`, the sections `Findings in code` (groups with a place outside tests; severity and order from those places, vulnerable first between equals; `  <SEVERITY>  <title or id>  (<id>)`; up to 5 `<algorithm>  <file>:<line>` lines; `+ <n> more here, <m> more in tests`; `fix:` wrapped with T003; at most 20, then `  and <n> more rules, listed by --format html`) and `Findings only in tests` (number of places and files and the first place; at most 10, same closing line); paths through `display_text::visible`, never cut
- [X] T012 [P] [US1] `repo_text/inventory.rs`: `pq or hybrid:`, `also in use:` (informational assets with counts, named as FR-033 says) and `libraries:` (name and version when known, each once), wrapped, names through `visible`; section left out when empty
- [X] T013 [P] [US1] `repo_text/not_measured.rs`: run-specific lines first (files with parse errors, entries not fully analyzed, findings left out), then the three constants of T004 wrapped, then `  - <NOT_MEASURED.len() - 3> more limits, listed by --format html`
- [X] T014 [US1] `repo_text/result.rs`: `<n> quantum-vulnerable: <n> in code, <n> in tests` from `Report.pqc`; counts by severity from `Report.summary` (or `no findings`), then `   exit <code> (--fail-on <level>)` and ` · failed by --strict` when set
- [X] T015 [US1] Deliver the format: in `crates/torvon-scan/src/commands/report_render.rs` map `Format::Text` to `OutputFile::ReportText` and render it with a `TextReporter` carried by `Requested`; remove `require_delivered` and its test from `commands/report_destination.rs`; in `commands/scan_repo.rs` compute the exit status before rendering, set `strict_failed` to `args.strict && summary.strict_incomplete > 0`, set color only when stdout is a terminal, color is allowed and there is no `--out` (pass `Presentation` from `commands/mod.rs`), and split `run` to stay under 50 lines
- [X] T016 [US1] Replace the "arrives in a later release" assertions in `crates/torvon-scan/tests/it/scan_formats.rs` and `scan_output.rs`; add `tests/it/scan_text.rs` (register in `main.rs`): text on a pipe has no escape code; `--out` writes `torvon-report.txt`; `text` with other formats needs `--out`; two runs are byte-identical (SC-006); for every tree in `corpus/trees` the `Result` counts equal those of `json` (SC-004) and the exit code equals the `cbom` run at every `--fail-on`, with and without `--strict` (SC-003). Extend `tests/it/no_certificate_material.rs` so that the text output holds no key or certificate material (FR-016)

## Phase 4: US2, keep every script working (P1)

**Goal**: `text` is the default only on an interactive terminal (FR-002).
**Independent test**: table test of the choice; redirected output identical to the baseline.

- [X] T017 [US2] Create `crates/torvon-scan/src/commands/output_format.rs` with a table test of every row of "Default format" in the contract, then the pure function `resolve(given, stdout_terminal, ci, out_given) -> Vec<Format>`; `ci` means `CI` or `GITHUB_ACTIONS` set and not empty
- [X] T018 [US2] Remove `default_value = "cbom"` from `format` in `crates/torvon-scan/src/args/scan_repo.rs`, document both defaults in its help, and call `resolve` in `commands/scan_repo.rs` after `env_override`; keep that `text` was the default for T019. Cover in `tests/it/scan_text.rs` an empty `TORVON_FORMAT` and a pipe with no flag giving the CBOM
- [X] T019 [US2] In `commands/scan_repo.rs` leave out the summary line and `0 files analyzed` when text goes to stdout; when text was the default print `Full report: torvon scan repo <path> [options] --format html,cbom --out report`, with the non-default options the contract lists (path and globs quoted if they have a space or a glob character; `<PATH>` or `<GLOB>` if they have a control or hidden character, research R15); `-q` prints none. Put the line builder with its unit tests in `commands/full_report_hint.rs`
- [X] T020 [US2] Update `SCAN_REPO_AFTER` in `crates/torvon-scan/src/help_text.rs` and `ROOT_AFTER` if it implies the old default; review and accept `tests/it/snapshots/it__help__scan_repo.snap` (FR-003)

## Phase 5: US3, know that the scan is running (P2)

**Goal**: one spinner for both commands.
**Independent test**: drive the spinner with fixed events into a buffer.

- [X] T021 [US3] Extend `crates/torvon-scan/tests/it/tty_progress.rs`: first frame at creation; stages `walking the tree`, `preparing <n> rules`, `analyzing <done> of <total> files`; a lower count does not go back; erased on drop; `print_above` erases, writes the lines and redraws
- [X] T022 [US3] Move the generic line and thread of `crates/torvon-scan/src/tty_progress.rs` to `src/spinner.rs` (`Spinner::new(out, ascii, first_text)`, `set_text`, `print_above`, erase on drop); `tty_progress.rs` keeps the `ProbeProgress` adapter; add `src/scan_spinner.rs` with the `ScanProgress` adapter, first text `walking the tree`
- [X] T023 [US3] In `crates/torvon-detect/src/scan/progress.rs` add `preparing_rules(count)`; in `scan/parallel_scan.rs` report every file. Until T036, keep `progress_step.rs` and let `crates/torvon-scan/src/stderr_progress.rs` print only the due counts, so `-v` prints as today; update `crates/torvon-detect/tests/it/scan_progress.rs`
- [X] T024 [US3] In `crates/torvon-scan/src/commands/progress_choice.rs` give `scan repo` a spinner when stderr is a terminal and neither `-q`, `-v` nor CI applies, whatever the format (FR-019); call `preparing_rules` before `TreeSitterDetector::new` in `scan_repo.rs`, keep walk first (research R3), and drop the spinner before any write, errors included; test the choice in `tests/it/progress_choice.rs`

## Phase 6: US4, not mistake silence for a pass (P2)

**Goal**: empty results say what was not checked.
**Independent test**: golden files of the empty cases.

- [X] T025 [US4] Add golden cases to `crates/torvon-report/tests/it/repo_text.rs`: no finding above informational; no file read; only manifests, with and without findings; no file read because the only source file is too large or unreadable; parse errors and incomplete entries
- [X] T026 [US4] Add `crates/torvon-report/src/repo_text/nothing_read.rs` (`Nothing to scan`: languages read from `coverage.languages`, files skipped as the sum of `coverage.skipped`, `This is not a pass: nothing was checked.`) and use it in `repo_text/mod.rs` when source, config and manifest counts are all 0 and there is no incomplete entry, with result line `0 files analyzed   exit <code> (--fail-on <level>)`
- [X] T027 [US4] In `repo_text/result.rs` handle: no finding above informational (`No finding above informational. This does not show that nothing is vulnerable.`), and 0 source files with manifests, configuration or incomplete entries (FR-032 lines of the contract, never the previous sentence; the incomplete count by reason goes in `not_measured.rs`). No `OK` anywhere (FR-009)

## Phase 7: US5, find out why something is missing (P2)

### 7a. `scan repo -v`

**Independent test**: scan a tree with one file of each case; compare stderr with golden files after replacing times.

- [X] T028 [P] [US5] Write `crates/torvon-detect/tests/it/scan_detail.rs` (register in `main.rs`): split of source files, partial paths capped at 20, unread files by extension (no extension, declaration files apart), three slowest
- [X] T029 [US5] Set `FileAnalysis.no_candidates` at the prefilter return in `crates/torvon-detect/src/engine/file_matcher.rs`; add `AnalyzedFile.elapsed` in `analysis/file_outcome.rs`, measured in `scan/parallel_scan.rs`
- [X] T030 [US5] Add `crates/torvon-detect/src/scan/detail.rs` with `ScanDetail` (data model), built in `scan/tally.rs` (extensions from `source.files()` zipped with the outcomes; configuration files are not in the three groups), and expose it as `ScanOutcome.detail` in `detector.rs`
- [X] T031 [US5] Write `crates/torvon-scan/tests/it/scan_verbose.rs` (register in `main.rs`): the block of the contract for a tree built in a temp dir (broken `.js`, `.pem`, `.md`, `.d.ts`, file over `--max-file-size`); stdout, files and exit code equal with and without `-v` (FR-023); `-v -q` stays a usage error; `-q` wins over `TORVON_VERBOSE=1`; extend `tests/it/no_certificate_material.rs` to the stderr of `-v` (FR-028)
- [X] T032 [US5] Create `crates/torvon-scan/src/verbose/mod.rs` and `verbose/repo.rs`: the lines `walk`, `rules`, `read`, `partial`, `stopped`, `not read`, `skipped`, `slowest`, `total`, `wrote`, as in the contract; zero-count lines left out except `walk`, `rules`, `read`, `total`; 20 paths and 8 extensions then `and <n> more`; paths and extensions through `torvon_report::visible`
- [X] T033 [US5] In `commands/scan_repo.rs` time the walk, the preparation and the reading, and write the block once, after the files are written and before the report goes to stdout, through the spinner's `print_above` when there is one
- [X] T034 [US5] In `commands/progress_choice.rs` make spinner and verbose lines two independent switches (research R10), so the spinner stays under `-v`
- [X] T035 [US5] Delete `crates/torvon-scan/src/stderr_progress.rs` and `stage_line.rs` and their `lib.rs` entries; rewrite the stage-line tests in `tests/it/scan_progress.rs` and check `scan_progress_speed.rs`
- [X] T036 [US5] Delete `crates/torvon-detect/src/scan/progress_step.rs`, `MAX_COUNT_LINES`, `rules_loaded` and `output_written` from `ScanProgress`; update `scan/mod.rs`, `lib.rs` and `tests/it/scan_progress.rs`
- [X] T037 [US5] Update the `--verbose` help in `args/scan_repo.rs` and accept the changed help snapshot

### 7b. `scan endpoint -v`

**Independent test**: scripted probe in unit tests; local TLS server in `torvon-net`.

- [X] T038 [P] [US5] Add `crates/torvon-endpoint/src/probe_answer.rs` with `ProbeAnswer` and one `words()` per case of research R9, with a table test of every string; export it in `lib.rs`
- [X] T039 [US5] Change `FirstReplyProbe::first_reply` in `crates/torvon-endpoint/src/first_reply.rs` to return `LegacyReply { answer: Acceptance, ended: Option<Behaviour> }`; update `probe_plan.rs` and `tests/it/scripted/mod.rs`
- [X] T040 [US5] In `crates/torvon-net/src/first_reply/reply.rs` set `ended`: alert, clean close, connection reset, timeout; `None` for any other refusal. Keep each `Acceptance` as today. Update `tests/it/first_reply.rs`, `status.rs` and `kx_groups.rs`, with one case per value
- [X] T041 [US5] In `crates/torvon-endpoint/src/progress.rs` add `probe_finished(step, answer, time)` and change `target_finished` to take `FinishedTarget` (data model); time each probe in `probe_plan.rs`; call `target_finished` from `target_run.rs`, also for invalid and unresolved targets; assert the events in `tests/it/probe_plan.rs`
- [X] T042 [US5] Create `crates/torvon-scan/src/verbose/endpoint.rs`, a `ProbeProgress` that keeps the lines of each target and writes them together when it is done (header `[i/N] host:port at <address>: <n> probes in <t>s`, or `[i/N] host:port: <reason>`), with no server text; unit tests with interleaved targets and one asserting that no certificate field or response header reaches a line (FR-028)
- [X] T043 [US5] In `commands/progress_choice.rs` and `commands/scan_endpoint.rs` combine the spinner and that sink (spinner kept under `-v`, erased before each block through `print_above`); delete `src/line_progress.rs`; update `tests/it/progress_choice.rs` and `scan_endpoint_cli.rs` (no `reading N targets` line; stdout and exit code equal with and without `-v`)
- [X] T044 [US5] Update the `--verbose` help in `crates/torvon-scan/src/args/scan_endpoint.rs` and accept `it__help__scan_endpoint.snap`

## Phase 8: US6, the `spec` folder is test code (P3)

**Independent test**: a table of paths.

- [X] T045 [US6] Add to the tests of `crates/torvon-detect/src/analysis/test_path.rs`: `spec/helper.js`, `a/spec/b/c.ts`, `spec/x.tsx` are test; `spec/A.java`, `spec/A.cs`, `spec/main.tf`, `specs/a.js`, `Spec/a.js`, `spec.js` are main
- [X] T046 [US6] In `context_of` of the same file treat a folder named `spec`, at any depth, as test for the script extensions only, and update its doc comment (FR-030)
- [X] T047 [US6] Run `cargo test -p torvon-detect -p torvon-scan`; if a golden changes, rewrite with `TORVON_BLESS=1` and review the diff by hand
- [X] T048 [US6] Describe the `spec` folder wherever `docs/` lists what marks test code (search `docs/` for `__tests__`)

## Phase 9: Documentation and checks

- [X] T049 Docs: text report and both defaults in `docs/quickstart.mdx`, `docs/cli/commands.mdx`, `docs/cli/flags-and-exit-codes.mdx` (remove the "`text` is not delivered" paragraph) and `README.md`; update `specs/001-mintlify-docs/contracts/fact-sources.md` (FR-031). The pull request also carries the amendment of principle II (`.specify/memory/constitution.md` 1.4.0 and `CLAUDE.md`), and its description says why
- [X] T050 Docs: what `scan repo -v` shows, in `docs/cli/commands.mdx` and `docs/cli/flags-and-exit-codes.mdx`
- [X] T051 Docs: what `scan endpoint -v` shows, in the same two pages
- [ ] T052 Run the manual checks of [quickstart.md](quickstart.md) that apply, in a real terminal, including the 100 ms first frame (SC-005; if it fails, research R4) and the baseline byte comparison (SC-002)
- [X] T053 Run `scripts/check.sh` and `scripts/check-docs.sh`
- [X] T054 Run the reviewers that apply (`security-reviewer`, `architecture-reviewer`, `claim-checker`) before the commit

## Phase 10: Same default for `scan endpoint` (US1, US2)

- [X] T055 Test every row of "Default format" for `scan endpoint` in `crates/torvon-scan/tests/it/scan_endpoint_args.rs` and `scan_endpoint_cli.rs`, `--summary` without `--format` included (research R18)
- [X] T056 Remove `default_value = "cbom"` from `crates/torvon-scan/src/args/scan_endpoint.rs` and resolve the format with `commands/output_format.rs` before `check_formats` in `commands/scan_endpoint.rs`
- [X] T057 Leave out the closing count when text goes to stdout, and print the `Full report:` line of the endpoint options after the default, in `commands/full_report_hint.rs` with unit tests
- [X] T058 Update the help text and both help snapshots

## Phase 11: Numbered stages (US3)

- [X] T059 Change `ScanProgress` as in the data model, with its tests in `crates/torvon-detect/tests/it/scan_progress.rs`
- [X] T060 Test, then write in `crates/torvon-scan/src/spinner.rs` and `scan_spinner.rs`: one line for the three stages, the time of each, ASCII fallback (research R17)

## Phase 12: Prepare only the languages present (US3)

- [X] T061 Measure the preparation per grammar on a release build and record it in research R16
- [X] T062 Test that findings, `coverage.searched_languages`, every format and the exit code equal the baseline for every corpus tree (FR-037)
- [X] T063 Build the engines from the grammars of the files found, limited by `--lang`, in `crates/torvon-detect/src/tree_sitter_detector.rs`; take the searched languages from the rules
- [X] T064 Test that every built-in rule compiles for every grammar that takes it (FR-038)
- [ ] T065 Check SC-009; if one language alone is over 1 s, record the next step in research R16
- [X] T066 Docs: endpoint default and stages (FR-031)

T047, T052, T053 and T054 run after Phase 12.

## Dependencies

```text
T001 -> Phase 2 -> US1 -> US2
                   US1 -> US4
                   US1 -> US3 -> US5 (7a) 
US3 (T022) -> US5 (7b)
US6: independent
```

US2 and US3 need US1 only for `scan_repo.rs`; edit that file one task at a time (T015, T018, T019, T024, T033).

## Parallel opportunities

- Phase 2: T004 beside T002 and T003.
- US1: T008, T009, T012 and T013, after T007 declares the modules.
- US5: T028 beside T038; 7a and 7b touch different crates except `progress_choice.rs` (T034, T043).
- US6 beside everything.

## Implementation strategy

Implement in the order: T045 to T048, Phases 2 to 6, Phase 7, then documentation and checks.

## Phase 13: Convergence

- [ ] T067 Bring rule preparation under 1 s for a project in TypeScript only, starting from research R16, or change the target in the spec if it stays as it is (deferred for now) per SC-009 (partial)
- [X] T068 Test, then write `none needed` in stage 2 of `crates/torvon-scan/src/repo_spinner.rs` when there is no language to prepare per FR-036 (partial)
- [X] T069 Add `no usable answer` to the set of answers in `contracts/text-report.md`, or write that case with a word of the set in `crates/torvon-endpoint/src/probe_answer.rs` per FR-025 (contradicts)
- [X] T070 Remove from the Constitution Check of `plan.md` the statement that the key size rules drop the word "today", which was reverted per plan: Constitution Check III (contradicts)
