# Contract: what `docs/guides/github-action.mdx` states

Source: `TorvonHQ/scan-action` `v1.1.1` (`aec5090`): `action.yml`, `scripts/*.sh`, `README.md`. Pattern behavior: CLI built at `45031cb` (`torvon 0.1.2`), runs in [research.md](../research.md). Where the Action's README and its scripts disagree, the page follows the scripts and the disagreement is reported to the maintainer.

## Inputs (all optional)

| Input | Default shown | Meaning shown |
|---|---|---|
| `path` | `.` | Folder to scan, inside the workspace |
| `exclude` | empty | Glob patterns of paths to skip, one per line, relative to `path` |
| `lang` | empty (all) | Languages to scan, comma-separated: `java`, `csharp`, `ts`, `js` |
| `fail-on` | `none` | Fail on a finding at or above `critical`, `high`, `medium`, `low` or `info` |
| `version` | set by the Action release | Torvon Scan release to run (link to releases) |
| `upload-sarif` | `true` | Upload findings to code scanning when the repository and run allow it |
| `category` | empty | Code scanning category; set it when the Action runs more than once in a job |
| `upload-artifacts` | `false` | Store the CBOM and SARIF as workflow artifacts |
| `artifact-name` | empty | Artifact name; empty generates a unique one |

Also stated: `TORVON_*` environment variables in the workflow are ignored; use the inputs.

## `exclude` rules

- One pattern per line; blank lines are ignored.
- Relative to the folder in `path`, written with `/`.
- `*` also matches `/`; `**/name` matches `name` at any depth; `name` matches only at the top of `path`.
- A pattern that ends in `/` or starts with `./` matches nothing, with no warning.
- The default excludes (`.git`, `node_modules`, `vendor`, `target`, `bin`, `obj`) still apply; the Action has no input to turn them off.
- Excluded files are not scanned, so they are absent from every report and do not count for `fail-on`.
- A malformed pattern fails the job (the CLI exits with code 2), whatever `fail-on` is.
- Link to [Flags › Excluding paths](/cli/flags-and-exit-codes#excluding-paths) for the CLI form.

Pattern table on the page (each row verified in research R2):

| Pattern | Skips |
|---|---|
| `**/test` | every folder or file named `test`, at any depth |
| `**/test/**` | the contents of every folder named `test` (same files as above) |
| `test` | `test` at the top of `path` only |
| `*.min.js` | every file ending in `.min.js`, at any depth |
| `src/test` | one folder, by its path from `path` |
| `{test,web}` | either name at the top of `path` |

## `lang` rules

- Values `java`, `csharp`, `ts`, `js`, comma-separated; spaces are removed.
- Dependency files of other languages are skipped too; .NET configuration files are read only with `csharp`.
- `ts` and `js` are separate: `lang: ts` skips `.js` files. List `ts,js` for both.
- An unknown value fails the job (CLI exit code 2).
- A language the folder does not contain, or an `exclude` that skips everything, leaves nothing to analyze. This is not an error: the job passes, even with `fail-on` set, and the job summary warns "No source files were analyzed".

## Outputs

| Output | Meaning shown |
|---|---|
| `findings` | Number of findings in the SARIF report |
| `critical`, `high`, `medium`, `low`, `info` | Number per severity; `info` is `0` because the Action's SARIF report leaves informational findings out (see research R4) |
| `sarif-file` | Path of the SARIF report on the runner |
| `cbom-file` | Path of the CBOM on the runner |
| `sarif-uploaded` | `true` when the code scanning upload succeeded |

Path bases: SARIF paths are relative to the repository root; CBOM paths are relative to the scanned folder.

## Permissions

| Permission | Used for | Without it |
|---|---|---|
| `contents: read` | Checkout | The checkout of a private repository fails |
| `security-events: write` | Code scanning upload | The upload is skipped and the job continues |
| `pull-requests: read` | Annotating changed files first | Annotations are ordered by severity only |

Private repositories may also need `actions: read` for the upload. Pull requests from forks get a read-only token, so the upload is skipped there.

## Troubleshooting

| Message | What to do |
|---|---|
| `No source files were analyzed` | Run `actions/checkout` before the Action; check `path`, `exclude` and `lang`. The job does not fail on this, so read the summary |
| `Code scanning upload was skipped` | Check that code scanning is available, that the job has `security-events: write` and that the pull request is not from a fork; the upload step log has the reason |
| `Could not read the changed files of the pull request` | Grant `pull-requests: read` |
| `The annotation list is partial` | GitHub limits annotations per step; use the Security tab or the SARIF report |
| `Unsupported platform` | Use a Linux or Windows x86_64 runner |
| `Download failed` | Check that `version` names an existing release |
| `Configuration error` | The message names the input to fix |
| `The scan failed (CLI exit code 2)` | The log above it has the CLI error, for example a malformed `exclude` pattern or an unknown `lang` value |
| `Torvon reported findings at or above fail-on` | The gate tripped; see the job summary |

Download, checksum, configuration and scan errors fail the job whatever `fail-on` is. A failed code scanning upload does not.

## Runners

Linux x86_64 and Windows x86_64; macOS and ARM64 are not supported. Self-hosted runners need Bash, `curl`, `jq`, `sha256sum`, `tar` and `grep`; Windows runners also need the `tar.exe` that ships with Windows.

## Must not

- Hard-code the Action's default CLI `version`.
- State that a scan with no findings means the code is safe.
- Make any regulatory, deadline, fine or quantum-timeline claim.
- Show key, certificate or secret material in an example.
