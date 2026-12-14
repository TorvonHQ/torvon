# Data model: pages and sections

No data is stored. The "entities" are the pages and their sections, each with the source its facts come from (see [contracts/action-page.md](contracts/action-page.md) for the facts themselves).

## Page: `guides/github-action` (new)

Frontmatter: `title: "GitHub Action"`, `description: "Run Torvon Scan on every push and pull request with the Torvon/Scan Action: inputs, examples, outputs and troubleshooting."`

| # | Section (H2/H3) | Content | Source |
|---|---|---|---|
| 1 | intro (no heading) | One paragraph: what the Action does, that it runs the CLI on the runner, no account or key needed | Action README intro, Quick start |
| 2 | `## Quick start` | Minimal workflow with the three permissions; findings do not fail the job by default | Action README Quick start |
| 3 | `## What you get` | Table: job summary, annotations, Security tab, artifacts (opt-in); informational findings are not counted or shown, the CBOM has them | Action README, `scripts/summary.sh`, `scripts/lib/findings.sh` |
| 4 | `## Examples` | H3 per case, one copyable YAML block each, then the rules in prose | |
| 4.1 | `### Fail the job on severe findings` | `fail-on: high`; looks at every finding, old ones too; use the code scanning check to block only new alerts | Action README, `scripts/gate.sh` |
| 4.2 | `### Skip paths` | `exclude` with several patterns, one per line; pattern table; rules | `action.yml`, `scripts/scan.sh`, CLI run ([research](research.md#r2)) |
| 4.3 | `### Skip paths inside a scanned folder` | `path` + `exclude` written from `path` | `scripts/scan.sh`, CLI run |
| 4.4 | `### Scan only some languages` | `lang: java,ts`; values; effect on dependency and .NET configuration files; an unknown value fails the job | `action.yml`, Action README, CLI run |
| 4.5 | `### Keep the CBOM and SARIF` | `upload-artifacts`, `artifact-name`; link to privacy section | Action README |
| 4.6 | `### Scan several folders of a monorepo` | matrix with `path` and `category`; why `category` | Action README |
| 4.7 | `### Use the results in a later step` | `id:` + outputs through `env:` | Action README |
| 5 | `## Inputs` | Table of all 9 inputs; `version` default "set by the Action release"; `TORVON_*` ignored | `action.yml` |
| 6 | `## Outputs` | Table of all outputs; counts come from the SARIF report, so `info` is `0`; path bases | `action.yml`, `scripts/summary.sh` |
| 7 | `## Permissions` | Table: permission, used for, without it; `actions: read` for private repositories; forks | Action README Permissions |
| 8 | `## Runners` | Linux and Windows x86_64; self-hosted requirements | Action README Supported runners |
| 9 | `## Flags without an input` | `--strict`, `--sarif-inventory`, `--no-default-excludes`, `--max-file-size` and others: link to [CI › Run the command yourself](/guides/ci#run-the-command-yourself) | `action.yml` (absent inputs) |
| 10 | `## Troubleshooting` | Message → what to do table; which errors fail the job regardless of `fail-on` | Action README Troubleshooting, `scripts/*.sh` |
| 11 | `## Versions and pinning` | Action versions separate from CLI; `@v1`; pin to a commit SHA; does not pin the CLI; checksum detects a damaged download, not a compromised release | Action README Versioning, Security |
| 12 | `## Keep the reports private` | What leaves the runner; who can read annotations, logs, artifacts | Action README Security and privacy |

## Page: `guides/ci` (changed)

| Section | Change |
|---|---|
| intro, exit-code table | unchanged |
| `## GitHub Actions` | Keep the minimal workflow and the `fail-on` example; replace the rest (behavior paragraph, versioning, runners, inputs table, README pointer) with one sentence linking to [GitHub Action](/guides/github-action) for skipping paths, languages, outputs, monorepos and troubleshooting |
| `### Run the command yourself` | unchanged (anchor kept, linked from the new page) |
| `## SARIF and code scanning`, `## GitLab CI` | unchanged (anchor kept) |
| `## Keep the reports private` | GitHub-Action-specific paragraph moves to the new page; the general sentence stays |

## Page: `cli/flags-and-exit-codes` (changed)

`## Excluding paths`: one sentence at the end: in the GitHub Action, the same patterns go in the `exclude` input, one per line ([link](/guides/github-action#skip-paths)).

## `docs.json`

Guides group: `["guides/github-action", "guides/ci"]`.

## `README.md`

Use in CI: after the GitHub workflow, one line linking to the Action page on the docs site for inputs and examples. No new examples.

## Validation rules

- Every input name in `action.yml` at `v1.1.1` appears in the Inputs table; every output name in the Outputs table.
- Every YAML block parses and uses only those inputs.
- Every `exclude` pattern shown was run against the CLI with the result stated.
- Anchors `#sarif-and-code-scanning` and `#run-the-command-yourself` on `guides/ci` still resolve.
