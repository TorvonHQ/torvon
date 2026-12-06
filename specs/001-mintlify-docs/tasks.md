# Tasks: Mintlify documentation site

**Input**: Design documents from `/specs/001-mintlify-docs/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: No unit tests. Constitution V asks for the check first, so `scripts/check-docs.sh` is written in Phase 2 and each story's pages must pass it.

**Organization**: Grouped by user story. US5 (publish) is P1 but its config file is a prerequisite for every story, so it is split: the config skeleton is Phase 2, the publish check is Phase 7.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- Pages start at H2 and carry `title` and `description` frontmatter. Links are root-relative, without `.mdx`.
- Every page: no regulatory, deadline, fine or quantum-timeline statements; no key or certificate material. Source for each fact: `contracts/fact-sources.md`.

## Phase 1: Setup

- [X] T001 Create the folders `docs/cli`, `docs/reference`, `docs/guides`
- [X] T002 Build the release binary with `cargo build --release -p torvon-scan` and run `target/release/torvon scan repo corpus --format cbom,json,html,sarif --out <scratchpad>/sample-report` to get a sample CBOM and reports for reference (do not commit the output; it names files and lines of `corpus/`, so read it before copying anything into a page)

## Phase 2: Foundational (blocks all stories)

- [X] T003 Write `scripts/check-docs.sh` (POSIX sh, executable) with these checks, each failing with a clear message: every path in `docs/docs.json` navigation has a `docs/<path>.mdx`; every `.mdx` is in the navigation; every page has `title` and `description` frontmatter; every flag and possible value in `crates/torvon-scan/tests/snapshots/help__scan_repo.snap` appears in `docs/cli/flags-and-exit-codes.mdx`; no match for the patterns in `specs/001-mintlify-docs/contracts/forbidden-claims.md` and no `BEGIN ... PRIVATE KEY` or certificate block in `docs/`; `docs/index.mdx` contains the phrase "No findings does not mean" and the words "read-only", "offline" and "telemetry"; every release file name in `docs/installation.mdx` (`torvon-*.tar.gz`, `torvon-*.zip`, `SHA256SUMS`) also appears in `.github/workflows/build.yml` or `README.md`
- [X] T004 Write `docs/docs.json` per `contracts/docs-config.md`: `$schema`, `name` "Torvon Scan", `theme` "mint", neutral `colors.primary`, navbar link to `https://github.com/TorvonHQ/torvon`, navigation with only the pages that exist: Get started (index, quickstart, installation). Each later story adds its own group to this file in its last task: CLI (cli/commands, cli/flags-and-exit-codes), Reference (reference/cbom-format, reference/detectors-and-rules, reference/limits), Guides (guides/ci). Keep analytics and third-party integrations out of the file

**Checkpoint**: `scripts/check-docs.sh` runs by hand and passes once the US1 pages exist. It is not yet in `scripts/check.sh`, so that gate stays green.

## Phase 3: User Story 1 - Install and run a first scan (P1) MVP

**Goal**: A reader goes from nothing to a report using only the site.

**Independent test**: Follow `index`, `installation`, `quickstart` on a clean shell; a report is written (SC-001).

- [X] T006 [P] [US1] Write `docs/index.mdx`: what the tool does, read-only, offline, no telemetry, Withholds secret values, output formats, "no findings does not mean safe", links to quickstart and limits. Wording from `README.md`
- [X] T007 [P] [US1] Write `docs/installation.mdx`: install scripts for Linux and Windows, `TORVON_INSTALL_DIR` and `TORVON_NO_PATH`, manual download table with `SHA256SUMS` verification, `torvon --version`, build from source. Source: `README.md`, `install.sh`, `install.ps1`
- [X] T008 [US1] Write `docs/quickstart.mdx`: scan a checkout with `torvon scan repo ./my-service --format cbom,html --out ./report`, the stderr summary line (copied from a real run, T002), where the report is, `torvon validate` on the CBOM. Depends on T002
- [X] T009 [US1] Run `scripts/check-docs.sh`; fix findings in the US1 pages
- [ ] T009a [US1] On a clean shell, follow only `docs/index.mdx`, `docs/installation.mdx` and `docs/quickstart.mdx`, note the time from start to a written report and confirm it is under 10 minutes; record the result in `specs/001-mintlify-docs/quickstart.md` step 4

## Phase 4: User Story 2 - Commands, flags and exit codes (P2)

**Goal**: Exact reference for the public contract.

**Independent test**: Every flag, value and exit code in the help snapshots is on the pages and nothing extra (SC-003).

- [X] T010 [P] [US2] Write `docs/cli/commands.mdx`: `scan repo`, `validate`, `rules list`, `langs list`, global options `--no-color` and `--quiet`, stdout versus `--out` behavior. Source: `help__*.snap`
- [X] T011 [P] [US2] Write `docs/cli/flags-and-exit-codes.mdx`: table of every `scan repo` option with default, possible values and `TORVON_*` env var; the exit-code table incl. `--strict` and `validate` behavior (README table)
- [X] T012 [US2] Add the CLI group to `docs/docs.json`, run `scripts/check-docs.sh` and diff the flags page against `help__scan_repo.snap` by hand for options and defaults

## Phase 5: User Story 3 - CBOM and rules (P2)

**Goal**: A security engineer can read the CBOM and knows the limits.

**Independent test**: Every `torvon:` property in the T002 sample CBOM is on the CBOM page (SC-004).

- [X] T013 [P] [US3] Write `docs/reference/cbom-format.mdx`: CycloneDX 1.6 conformance, every `torvon:` property family from the sample CBOM (`finding:N:*`, `incomplete:N:*`, `not-measured:N`, `searched-languages`, counters, versions), the quantum-vulnerable marks table (`pqc`, `track`, `status`) with the README's limits. Use placeholders, no key material. Depends on T002. Copy only property names and minimal examples from the sample; confirm no key, certificate or secret value is in the text
- [X] T014 [P] [US3] Write `docs/reference/detectors-and-rules.mdx`: languages from `torvon langs list` (Java, C#, TypeScript, JavaScript; state Go is not analyzed), .NET configuration and dependency files, rules as TOML data embedded in the binary, one positive and one negative example per rule, `torvon rules list`. Source: `crates/torvon-rules/rules/README.md`
- [X] T015 [P] [US3] Write `docs/reference/limits.mdx`: what is not analyzed and the file limits (2 MiB, depth 32, 5 s, 10,000 matches, skipped folders) from `README.md` and `corpus/README.md`; other pages link here instead of copying; link to `corpus/README.md` on GitHub as the statement of what the rules do not measure
- [X] T016 [US3] Add the Reference group to `docs/docs.json`, run `scripts/check-docs.sh`; compare the CBOM page with the sample CBOM property by property

## Phase 6: User Story 4 - Run in CI (P3)

**Goal**: A working pipeline example that fails on a chosen severity.

**Independent test**: The example follows the README's tested pipeline and the exit codes page.

- [X] T017 [US4] Write `docs/guides/ci.mdx`: GitHub Actions and GitLab CI examples from `README.md` (download, checksum check, `--fail-on high`, report artifact), exit-code behavior, `--strict`, the note that reports name files and lines so storage access matters
- [X] T018 [US4] Add the Guides group to `docs/docs.json` and run `scripts/check-docs.sh`

## Phase 7: User Story 5 - Publish (P1)

**Goal**: Mintlify builds the folder with no errors.

**Independent test**: `mint validate` and `mint broken-links` are clean and every nav entry opens.

- [X] T019 [US5] In `docs/`, run `npx mint validate` and `npx mint broken-links` (Node 20.17+, not 25); fix every error and warning (watch for the duplicate-H1 warning)
- [X] T020 [US5] Run `npx mint dev` in `docs/` and open every navigation entry; fix rendering problems
- [X] T021 [US5] Document the maintainer steps in `CONTRIBUTING.md` (not under `docs/`, so Mintlify does not publish it): connect the GitHub App in Mintlify Git Settings, set the docs directory to `docs`, branch `main`; no secrets are needed. Also add the rule that a change to a flag, exit code or `torvon:` property updates its page in `docs/` in the same pull request; edit `CLAUDE.md` for this only if the maintainer approves

## Phase 8: Polish

- [X] T022 [P] Run the `claim-checker` agent on `docs/` and fix every claim it flags
- [X] T023 [P] Run the `security-reviewer` agent on `docs/` and `scripts/check-docs.sh` (no key material, safe script) and the `architecture-reviewer` agent on `scripts/check-docs.sh` and the `scripts/check.sh` change (one responsibility, layout)
- [X] T005 Call `scripts/check-docs.sh` from `scripts/check.sh` (also in the `--fast` path, it is cheap) and run `scripts/check.sh --fast`; it passes with the full navigation
- [ ] T024 Run `scripts/check.sh` (full) and confirm it passes
- [ ] T025 Add a line to the README that points to the docs site once the URL exists, and tell the maintainer about the Go entry in `CLAUDE.md` that the tool does not support
- [X] T026 Commit by file name in Conventional Commits form: `docs: add Mintlify documentation site` (config and pages) and `build: check the docs against the tool` (script and `check.sh` change); never skip hooks

## Dependencies

- Phase 1 -> Phase 2 -> all stories. T008 and T013 need T002.
- US1 is the MVP. US2, US3 and US4 are independent of each other after Phase 2. US5 needs all pages that are in the navigation.
- T003 and T004 can be written in parallel. T005 comes only after US4 so `scripts/check.sh` is never red between commits.

## Parallel examples

- US1: T006 and T007 together, then T008.
- US2/US3: T010, T011, T013, T014, T015 all touch different files and can run together.

## Implementation strategy

1. MVP: Phases 1-3. The check requires navigation and files to match, so until the other pages exist, keep only the US1 pages in `docs/docs.json` and add the rest with their story.
2. Add US2, US3, US4 in order; run the check after each.
3. Finish with US5, polish and the commits.

## Status notes (2026-12-06)

- Not done: T009a (the 10-minute run needs a fresh reader or machine), T020 (`npx mint dev` preview not opened; `mint validate` and `mint broken-links` pass), T024 (full `scripts/check.sh`; `--fast` passed), T025 (no site URL yet; the `CLAUDE.md` Go entry is for the maintainer), T026 (no commits were requested).
- `--format text` is accepted by the option but ends the run with exit 2; the flags page says so.
