# Tasks: Complete the GitHub Action documentation

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/action-page.md](contracts/action-page.md), [quickstart.md](quickstart.md)

**Tests**: no unit tests. The checks are `scripts/check-docs.sh`, `npx mint broken-links`, the input/output diff and pattern runs of [quickstart.md](quickstart.md), and the `claim-checker` agent.

**Organization**: the new page is built section by section. Phase 2 creates it with the parts every story needs; each story then adds its sections in the position given by the section number (§) of [data-model.md](data-model.md#page-guidesgithub-action-new), so the final order is §1 to §12 whatever order the phases run in.

Conventions for every task:

- Facts come only from [contracts/action-page.md](contracts/action-page.md) and [research.md](research.md); the source behind them is `TorvonHQ/scan-action` `v1.1.1` (`git -C <scan-action clone> show v1.1.1:<file>`) and the CLI built at `45031cb`.
- Write in the site's style: short sentences, H2 and H3 only, tables for reference, one copyable YAML block per case, links root-relative without `.mdx`. Use `uses: TorvonHQ/scan-action@v1` and `actions/checkout@v7` in every example, as the existing page does.
- Do not hard-code the Action's default CLI `version`. No regulatory, deadline, fine or quantum-timeline wording. No key or certificate material.
- Keep the anchors `#sarif-and-code-scanning` and `#run-the-command-yourself` on `docs/guides/ci.mdx`.

## Phase 1: Setup

- [X] T001 Create the branch `docs/004-github-action-docs` from `main` and run `scripts/check-docs.sh` to record that it passes before any change (note a pre-existing failure under this task instead of fixing it)

## Phase 2: Foundational (blocks every story)

- [X] T002 Create `docs/guides/github-action.mdx` with the frontmatter of data-model §page, the intro paragraph (§1), `## Quick start` (§2, the minimal workflow with the three permissions copied from the current `docs/guides/ci.mdx`, and "findings do not fail the job by default") and `## What you get` (§3, table of job summary, annotations, Security tab, artifacts; informational findings and declared libraries are not counted or shown there and are in the CBOM)
- [X] T003 Add `## Inputs` (§5) to `docs/guides/github-action.mdx`: the nine-row table of [contracts/action-page.md](contracts/action-page.md#inputs-all-optional), `exclude` and `lang` rows linking to their example sections (`#skip-paths`, `#scan-only-some-languages`), `version` linking to `https://github.com/TorvonHQ/torvon/releases`, then the sentence that `TORVON_*` environment variables in the workflow are ignored
- [X] T004 Add `"guides/github-action"` before `"guides/ci"` in the Guides group of `docs/docs.json`; run `scripts/check-docs.sh` (passes)

**Checkpoint**: the page exists, is in the navigation and lists every input.

## Phase 3: User Story 1 - Skip folders and languages (P1) MVP

**Goal**: a reader skips paths and limits languages using only the docs site.

**Independent test**: the `exclude`, `path` + `exclude` and `lang` sections give copyable examples and the rules of [contracts/action-page.md](contracts/action-page.md#exclude-rules); every pattern in the table behaves as stated (quickstart step 3).

- [X] T005 [US1] Add `## Examples` (§4) with `### Skip paths` (§4.2) to `docs/guides/github-action.mdx`: a YAML block with `exclude: |` and three patterns (`**/test`, `**/fixtures`, `*.min.js`), the pattern table of the contract (Pattern, Skips), then the rules as a short list: one per line, relative to `path`, `*` also matches `/`, no trailing `/` or leading `./` (match nothing, no warning), default excludes still apply and cannot be turned off here, excluded files are absent from every report and do not count for `fail-on`, a malformed pattern fails the job; end with a link to [Flags › Excluding paths](/cli/flags-and-exit-codes#excluding-paths)
- [X] T006 [US1] Add `### Skip paths inside a scanned folder` (§4.3) after T005's section: a YAML block with `path: services/api` and `exclude: src/test`, and one sentence that a pattern written from the repository root (`services/api/src/test`) skips nothing there (research R2)
- [X] T007 [US1] Add `### Scan only some languages` (§4.4) after T006's section: a YAML block with `lang: java,ts`; the values `java`, `csharp`, `ts`, `js`; `ts` does not include `.js` files (list `ts,js` for both); dependency files of other languages are skipped and .NET configuration files are read only with `csharp`; an unknown value fails the job; a language the folder does not contain leaves nothing to analyze (link `#troubleshooting`)
- [X] T008 [P] [US1] In `docs/cli/flags-and-exit-codes.mdx`, at the end of `## Excluding paths`, add one sentence: in the GitHub Action, the same patterns go in the `exclude` input, one per line, relative to its `path` ([link](/guides/github-action#skip-paths))
- [X] T009 [US1] Rerun every pattern of the page's table and the two `path` + `exclude` cases with the built CLI on the fixture of research R2 (quickstart step 3, fixture in a temporary folder outside the repository); fix the page where a result differs and record the difference in `research.md`; also verify the two `lang` statements taken from the Action README: scan a fixture with `pom.xml` (BouncyCastle) and a Java file using `--lang ts` (the library must be absent from the JSON report), and a fixture with a .NET configuration file that the CLI reads using `--lang java` and `--lang csharp` (present only with `csharp`); if either fails, change T007's text to what the CLI does and add the disagreement to T025's issue draft

**Checkpoint**: US1 is deliverable on its own: the page has quick start, inputs and the three filter sections.

## Phase 4: User Story 2 - Common setups as ready examples (P2)

**Goal**: every common setup has a copyable example on the docs site, and the CI guide no longer sends readers to the Action's README.

**Independent test**: each YAML block runs unchanged apart from folder names (quickstart step 4); `docs/guides/ci.mdx` has no pointer to the Action README for outputs, monorepos or troubleshooting.

- [X] T010 [US2] Add `### Fail the job on severe findings` (§4.1) as the first H3 under `## Examples` in `docs/guides/github-action.mdx`: `fail-on: high`; it looks at every finding in the scanned folder, old ones too, so it can fail from the first run; with `info` the job can fail on findings the summary does not show; to block only the alerts a pull request introduces, use the code scanning check in the repository settings
- [X] T011 [US2] Add, after §4.4, `### Keep the CBOM and SARIF` (§4.5: `upload-artifacts: true`, `artifact-name: crypto-reports`, link `#keep-the-reports-private`), `### Scan several folders of a monorepo` (§4.6: the matrix example with `path: services/${{ matrix.service }}` and `category: torvon-${{ matrix.service }}`; why `category` is required when the Action runs more than once in a job) and `### Use the results in a later step` (§4.7: `id: torvon` and outputs passed through `env:`, never interpolated into `run:`)
- [X] T012 [US2] Add `## Outputs` (§6) after `## Inputs`: the table of [contracts/action-page.md](contracts/action-page.md#outputs), with `info` always `0` because the Action's SARIF report leaves informational findings out (research R4), then the path bases (SARIF from the repository root, CBOM from the scanned folder)
- [X] T013 [US2] Add `## Flags without an input` (§9): the Action has no input for `--strict`, `--sarif-inventory`, `--no-default-excludes`, `--max-file-size`, `--max-depth`, `--file-timeout`, `--max-matches`; link to [Run the command yourself](/guides/ci#run-the-command-yourself)
- [X] T014 [US2] Add `## Versions and pinning` (§11) and `## Keep the reports private` (§12) at the end of the page: Action versions are separate from Torvon Scan's, `@v1` follows the latest `v1`, a breaking change ships as `v2`, pin to a full commit SHA to run reviewed Action code, this does not pin the binary, the checksum detects a damaged download, not a compromised release; then what leaves the runner (GitHub only: CLI download, pull request file list, uploads by input; nothing to Torvon) and who can read annotations, job logs and artifacts
- [X] T015 [US2] Shorten `## GitHub Actions` in `docs/guides/ci.mdx` per data-model: keep the minimal workflow and `### Fail the job` (its example and the sentence about old findings); replace the behavior paragraph, the pinning paragraph, the runners line, `### Inputs` and the README pointer with one sentence linking to [GitHub Action](/guides/github-action) for skipping paths, languages, outputs, monorepos and troubleshooting; keep `### Run the command yourself` unchanged; in `## Keep the reports private`, move the Action-specific paragraph to the new page and keep the general sentence

**Checkpoint**: US1 and US2 together cover everything the Action README's Examples, Inputs and Outputs sections cover.

## Phase 5: User Story 3 - Fix a failing or incomplete run (P3)

**Goal**: a reader finds the fix for each Action message on the docs site.

**Independent test**: every message in the contract's troubleshooting table has an entry; the permissions table states what happens without each permission.

- [X] T016 [US3] Add `## Permissions` (§7) and `## Runners` (§8) after `## Outputs` in `docs/guides/github-action.mdx`: the permissions table of the contract, `actions: read` for private repositories, forks get a read-only token; Linux and Windows x86_64 only, the self-hosted requirements list
- [X] T017 [US3] Add `## Troubleshooting` (§10) after `## Flags without an input`: the nine-row table of [contracts/action-page.md](contracts/action-page.md#troubleshooting), including that "No source files were analyzed" does not fail the job; then which errors fail the job whatever `fail-on` is, and that a failed upload does not

**Checkpoint**: the page has all twelve sections in data-model order.

## Phase 6: Polish and cross-cutting

- [X] T018 [P] In `README.md` `## Use in CI`, after the GitHub workflow, add one line linking to the Action page on the docs site for inputs, examples and troubleshooting; no new examples
- [X] T019 [P] In `specs/001-mintlify-docs/contracts/fact-sources.md`, extend the GitHub Action row's page column with `guides/github-action`, and add rows for: Action inputs and defaults (`action.yml`), outputs and what they count (`action.yml`, `scripts/summary.sh`, `scripts/lib/findings.sh`), permissions and messages (`scripts/*.sh`, README of `TorvonHQ/scan-action`), how `exclude` and `lang` reach the CLI (`scripts/scan.sh`)
- [X] T020 Read `docs/guides/github-action.mdx` top to bottom against [data-model.md](data-model.md): sections in §1–§12 order, no text duplicated with `docs/guides/ci.mdx` apart from the minimal workflow and the `fail-on` example, which both pages keep on purpose, every internal anchor used on the page exists
- [X] T021 Run quickstart step 2 (every input and output of `v1.1.1:action.yml` appears on the page) and step 1 (`scripts/check-docs.sh`, `cd docs && npx mint broken-links`); fix any failure
- [X] T022 Run the `claim-checker` agent on `docs/guides/github-action.mdx`, `docs/guides/ci.mdx`, `docs/cli/flags-and-exit-codes.mdx` and `README.md`; fix every finding
- [X] T023 Run the `security-reviewer` agent on `docs/guides/github-action.mdx` and `docs/guides/ci.mdx`: the statements about what leaves the runner, the permissions recommended in each example, the pinning advice, and outputs passed to `run:` through `env:` only; fix every finding. `architecture-reviewer` does not apply (no code changes)
- [X] T024 Run `scripts/check.sh --fast`; it passes
  - Note (2026-12-14): not needed for a docs-only change; `scripts/check-docs.sh` is the gate that applies. A run already started finished with exit code 0.
- [X] T025 Draft, for the maintainer to file in `TorvonHQ/scan-action`, an issue text on the README describing `findings` as "Total number of findings" while it counts only the SARIF results (research R4); do not post it
- [X] T026 Hand quickstart step 4 (the examples run on a throwaway GitHub repository) to the maintainer as a checklist; it needs a repository and workflow runs, so it is not run here. SC-004 stays open until the maintainer reports the runs; say so in the pull request description

## Dependencies

- Phase 1 → Phase 2 → stories. US1, US2 and US3 only need Phase 2; they all edit `docs/guides/github-action.mdx`, so run them one after the other (US1, US2, US3) to avoid conflicting edits, placing each section by its §.
- T015 needs T010–T014 (the content it removes from the CI guide must exist on the new page first).
- T009 needs T005–T007. T017 links sections added in T013.
- Phase 6 needs every story; T018 and T019 can start once Phase 2 is done.

## Parallel opportunities

- T008 (flags page) alongside T005–T007 (new page).
- T018 and T019 alongside each other and alongside any story phase.

## Implementation strategy

- **MVP**: Phases 1–3. The page with quick start, inputs and the filter examples closes the gap the request named; the CI guide keeps working as it is.
- **Then**: US2 (examples, outputs, CI guide shortened), US3 (permissions, troubleshooting), Polish.
- One commit per phase is enough for a docs change: `docs: <description>`.
