# Feature Specification: Complete the GitHub Action documentation

**Feature Branch**: `docs/004-github-action-docs`

**Created**: 2026-12-14

**Status**: Draft

**Input**: User description: "Improve the GitHub Action documentation: it covers the minimum but shows no examples for exclude and other inputs."

## Baseline

The docs site describes the Action in the "GitHub Actions" section of the CI guide (`docs/guides/ci.mdx`, written for Action `v1.0.0`). The Action is now at `v1.1.1` (`TorvonHQ/scan-action`, `origin/main` at `aec5090`). Compared with the Action's `action.yml` and `README.md`, the site:

| Gap | Action source |
|---|---|
| Does not list the `exclude` input (glob patterns, one per line, relative to `path`) | `action.yml`, `scripts/scan.sh`, README "Skip test folders" |
| Does not list the `lang` input (comma-separated `java`, `csharp`, `ts`, `js`) | `action.yml`, README "Scan only some languages" |
| Has no example for `exclude`, `lang`, `upload-artifacts`, monorepo folders or outputs | README "Examples" |
| Does not list the outputs (`findings`, per-severity counts, `sarif-file`, `cbom-file`, `sarif-uploaded`) | `action.yml` outputs, README "Outputs" |
| Gives the permissions only as comments in the workflow, not what each one does or what happens without it | README "Permissions" |
| Has no troubleshooting list for the Action's messages | README "Troubleshooting" |
| Does not say that `TORVON_*` variables in the workflow are ignored | README "Inputs", `scripts/scan.sh` |
| Sends readers to the Action's README for outputs, monorepos and troubleshooting, so the site is not enough on its own | `docs/guides/ci.mdx` |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Skip folders and languages in the Action (Priority: P1)

A developer whose repository holds test fixtures, generated code or vendored samples wants the Action to skip them, so that the job summary, annotations and `fail-on` reflect only the code they own. They find on the docs site a copyable example for `exclude`, learn how the patterns are written, and do the same for `lang`.

**Why this priority**: It is the gap the request named. Without it, a team either sees noise from test keys and fixtures or gives up on `fail-on`.

**Independent Test**: A reader who knows only the docs site writes a workflow that skips `**/test/**` and scans only Java, runs it on a test repository, and the skipped files are absent from the SARIF and do not trip `fail-on`.

**Acceptance Scenarios**:

1. **Given** the Action section of the docs, **When** a reader looks for how to skip paths, **Then** they find the `exclude` input in the inputs table and at least one copyable example with several patterns written one per line.
2. **Given** the `exclude` example, **When** the reader reads the text next to it, **Then** it states that patterns are relative to the folder in `path`, that `*` also matches `/`, that a pattern ending in `/` or starting with `./` matches nothing, that the default excludes still apply, and that excluded files do not count for `fail-on`.
3. **Given** the Action section, **When** a reader looks for how to limit languages, **Then** they find the `lang` input, its allowed values, a copyable example, and what else it changes (dependency files of other languages are skipped, .NET configuration files are read only with `csharp`).
4. **Given** a reader combining `path` and `exclude`, **When** they read the docs, **Then** an example or sentence shows that an `exclude` pattern is written from `path`, not from the repository root.

---

### User Story 2 - Find the common setups as ready examples (Priority: P2)

A developer setting up the Action for a real repository finds, on the docs site alone, a ready example for each common case: fail on severe findings, keep the reports, scan several folders of a monorepo, and use the counts in a later step.

**Why this priority**: These cases are documented only in the Action's README today. Readers of the docs site have to leave it to finish their setup.

**Independent Test**: Each example on the page is pasted into a workflow on a test repository, unchanged apart from folder names, and runs as described.

**Acceptance Scenarios**:

1. **Given** the Action section, **When** a reader wants to keep the CBOM and SARIF, **Then** they find an example with `upload-artifacts` and `artifact-name`, next to a pointer to the privacy note.
2. **Given** a monorepo, **When** the reader follows the matrix example, **Then** each folder has its own `category`, and the text says why: without it the later uploads in the same job are rejected.
3. **Given** a later step that needs the counts, **When** the reader follows the outputs example, **Then** they find every output listed with its meaning, and learn that SARIF paths are relative to the repository root while CBOM paths are relative to the scanned folder.

---

### User Story 3 - Fix a failing or incomplete Action run (Priority: P3)

A developer whose run shows "No source files were analyzed", a skipped upload or a partial annotation list finds what the message means and what to change, without opening the Action's repository.

**Why this priority**: Useful after setup. Runs that fail on configuration are the first support question once `exclude` and `lang` exist, because an over-broad pattern can skip everything.

**Independent Test**: For each message the Action prints that needs the reader to act, the docs site has an entry that names the fix.

**Acceptance Scenarios**:

1. **Given** a run whose `exclude` or `lang` leaves no file to analyze, **When** the reader searches the docs for the message, **Then** they are told to check `path`, `exclude` and `lang`, and that the checkout must run before the Action.
2. **Given** a run whose upload was skipped, **When** the reader looks at the permissions table, **Then** they see what each permission is used for and what happens without it.
3. **Given** a workflow that sets `TORVON_FAIL_ON` or another `TORVON_*` variable, **When** the reader reads the inputs section, **Then** they learn the variables are ignored by the Action and that inputs are the way to configure it.

---

### Edge Cases

- A pattern written for the CLI from the repository root (`services/api/test`) used with `path: services/api` skips nothing: the docs must show the pattern written from `path`.
- An `exclude` value with blank lines or with spaces around a pattern: the docs show the one-per-line form only and do not promise other separators.
- A pattern copied with a trailing `/` (`test/`) or a leading `./`: it matches nothing and gives no warning, as in the CLI.
- A pattern or `lang` value the CLI rejects: the run ends as a scan failure whatever `fail-on` is.
- `lang` set to a language the repository does not use: no file is analyzed and the run shows the "No source files were analyzed" warning.
- A flag the Action has no input for (`--strict`, `--sarif-inventory`, `--no-default-excludes`, `--max-file-size`): the docs point to running the command directly, as they do today.
- The Action's default `version` changes with each Action release: the docs do not hard-code it.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The docs site MUST list every input of the Action's current `v1` release, with its default and meaning, including `exclude` and `lang`.
- **FR-002**: The docs site MUST show a copyable `exclude` example with more than one pattern, and state the pattern rules: one per line, relative to `path`, `*` matches `/`, no trailing `/` or leading `./`, default excludes still apply, excluded files do not count for `fail-on`.
- **FR-003**: The docs site MUST show at least one `exclude` pattern for each common need: a folder at any depth, a file type, and one folder by its path from `path`.
- **FR-004**: The docs site MUST show a copyable `lang` example, list its allowed values and state its effect on dependency and .NET configuration files.
- **FR-005**: The docs site MUST show copyable examples for keeping reports as artifacts, scanning several folders with a matrix, and reading outputs in a later step.
- **FR-006**: The docs site MUST list every output of the Action with its meaning, and state which base each report's paths are relative to.
- **FR-007**: The docs site MUST list the permissions the Action uses, what each is for and what happens without it.
- **FR-008**: The docs site MUST list the Action's messages that need the reader to act, with the fix for each, and state which errors fail the job whatever `fail-on` is set to.
- **FR-009**: The docs site MUST state that `TORVON_*` environment variables are ignored by the Action.
- **FR-010**: The CLI's `--exclude` documentation and the Action's `exclude` documentation MUST agree on the pattern rules and link to each other.
- **FR-011**: Every example MUST be checked against the Action's `action.yml` and scripts at the release being documented, and every pattern example against the built CLI; where they disagree, the built tool wins and the disagreement is reported to the maintainer.
- **FR-012**: The fact-sources contract (`specs/001-mintlify-docs/contracts/fact-sources.md`) MUST name the Action source for each new kind of fact (inputs, outputs, permissions, messages).
- **FR-013**: Existing links into the CI guide (for example `/guides/ci#sarif-and-code-scanning`) MUST keep working.
- **FR-014**: The new text MUST make no regulatory, deadline, fine or quantum-timeline claim, and MUST not state a coverage the tool does not have.
- **FR-015**: `README.md` MUST stay a short introduction: it may gain a link to the Action documentation but not the examples.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the Action's inputs and outputs at the documented release appear on the docs site, with defaults matching `action.yml`, except `version`, whose default is shown as "set by the Action release" because it changes with each release.
- **SC-002**: The docs site has no remaining sentence that sends readers to the Action's README for outputs, monorepos or troubleshooting.
- **SC-003**: A reader can set up the Action to skip test folders and limit languages using only the docs site, in under 5 minutes, with the first run behaving as documented.
- **SC-004**: Every YAML example on the Action documentation runs unchanged (apart from folder names) on a test repository on the first attempt.
- **SC-005**: Every message in the Action's troubleshooting list has a matching entry on the docs site.
- **SC-006**: The docs site builds with no broken links, and the claim review finds no forbidden claim in the changed pages.

## Assumptions

- The facts come from the Action's `v1.1.1` release (`action.yml`, `scripts/`, `README.md` at `aec5090`).
- The Action's own README stays its reference; the docs site carries the same facts so that readers do not need to leave it. The two are kept in step by hand, guided by the fact-sources contract.
- The Action gets a page of its own in the Guides group, because its inputs, outputs, permissions and troubleshooting outgrow a section of the CI guide. The CI guide keeps the quick start, the exit-code gate, the SARIF section, the manual download and GitLab, and links to the new page. Page layout is settled in the plan.
- No change to the CLI or the Action is in scope. A gap found in either while writing is reported, not fixed here.
- The docs keep the existing writing style of the site: short sentences, tables for reference, one copyable block per case.
