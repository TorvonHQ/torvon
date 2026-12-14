# Research: GitHub Action documentation

## R1. Which Action release is the source

- **Decision**: `TorvonHQ/scan-action` `v1.1.1` (`origin/main` at `aec5090`).
- **Rationale**: `v1.1.0` added `exclude` and `lang`; `v1.1.1` moved the default CLI to `0.1.2`.
- **Alternatives considered**: documenting `v1.0.0` (no `exclude` or `lang`); documenting `main` beyond the tag (could carry unreleased inputs).

## R2. How `exclude` and `lang` patterns behave

- **Decision**: state only the behavior below, which was run against the CLI built at `45031cb` (`torvon 0.1.2 (45031cb) cyclonedx-1.6 rules-290`).
- **How**: the Action passes each non-empty line of `exclude` as `--exclude=<line>` and `lang` with spaces removed as `--lang=<value>`, with the scanned folder set to `path` (`scripts/scan.sh` at `v1.1.1`). So the CLI's own behavior is the Action's behavior.

Fixture: `services/api/src/test/K.java`, `services/api/main/K.java`, `test/K.java` (RSA key generation in Java) and `web/a.min.js` (RSA key generation in Node). Files with findings:

| Scan | Files with findings | Exit |
|---|---|---|
| `.` | all four | 0 |
| `. -x '**/test'` | `services/api/main/K.java`, `web/a.min.js` | 0 |
| `. -x '**/test/**'` | `services/api/main/K.java`, `web/a.min.js` | 0 |
| `. -x test` | all but `test/K.java` | 0 |
| `. -x test/` | all four (matches nothing) | 0 |
| `. -x ./test` | all four (matches nothing) | 0 |
| `. -x '*.min.js'` | the three Java files | 0 |
| `. -x '**/*.min.js'` | the three Java files | 0 |
| `services/api -x src/test` | `main/K.java` | 0 |
| `services/api -x services/api/src/test` | `main/K.java`, `src/test/K.java` (matches nothing) | 0 |
| `. -x '{test,web}'` | the two `services/api` files | 0 |
| `. -x test -x web` | the two `services/api` files | 0 |
| `. -x '['` | none; `error: --exclude <GLOB>: not a valid glob` | 2 |
| `. --lang java` | the three Java files | 0 |
| `. --lang java,ts` | the three Java files (`.js` is `js`, not `ts`) | 0 |
| `. --lang 'java, ts'` | none; `invalid value ' ts' for '--lang <LANGS>'` | 2 |
| `. --lang csharp` | none; `warning: 0 files analyzed` | 0 |
| `. --lang go` | none; `invalid value 'go' for '--lang <LANGS>'` | 2 |
| `. -x '**'` | none; `warning: 0 files analyzed` | 0 |
| `. -x '*'` | none; `warning: 0 files analyzed` (`*` also matches `/`) | 0 |

Notes on these runs:

- The CLI rejects a space in `--lang` (`java, ts`), but the Action removes spaces from `lang` before passing it, so `lang: java, ts` works in the Action. The page shows the form without spaces.
- A `lang` or `exclude` that leaves nothing to analyze is not an error: the CLI exits with 0 and prints `warning: 0 files analyzed`, which the Action turns into the "No source files were analyzed" warning in the job summary (`scripts/scan.sh`, `scripts/summary.sh`). With `fail-on` set, such a job passes. The page says so under troubleshooting.
- `.js` files are skipped with `lang: ts`; to scan both, list `ts,js`.
- The `lang` effects on dependency and .NET configuration files come from the Action README and were verified in T009 (CLI at `45031cb`), on a fixture with `pom.xml` (BouncyCastle), `src/A.java` and a copy of `corpus/trees/dotnet-config` (`appsettings.json`, `appsettings.Production.json`, `web/web.config`, `web/app.config`, `src/Program.cs`):

  | `--lang` | Files with findings |
  |---|---|
  | all | `pom.xml`, `src/A.java`, the four configuration files, `Program.cs` |
  | `ts` | none |
  | `java` | `pom.xml`, `src/A.java` |
  | `csharp` | the four configuration files, `Program.cs` |

  Both statements hold: a dependency file of another language is skipped, and .NET configuration files are read only with `csharp`.

- **Rationale**: the Action README's single example (`**/test/**`) does not show the root-only, file-type or `path`-relative cases, which are the ones users get wrong. Both `**/test` and `**/test/**` work; the page shows `**/test` first because it matches the CLI docs.
- **Alternatives considered**: copying the README text only (leaves the `path`-relative trap undocumented).

## R3. One page or a section of the CI guide

- **Decision**: a new page `guides/github-action`, listed before `guides/ci`.
- **Rationale**: inputs, outputs, permissions, runners, troubleshooting and versioning would double the CI guide, and the Action is the path most readers take. The CI guide keeps its anchors, which other pages link to.
- **Alternatives considered**: grow the CI guide's section (one long page mixing two tools); tabs on one page (Mintlify tabs hide content from search and anchors).

## R4. What the counts mean

- **Decision**: document `findings` as the number of findings in the Action's SARIF report, and `info` as `0`.
- **Rationale**: `scripts/summary.sh` counts results in the SARIF file, and the Action does not pass `--sarif-inventory`, so informational findings are not in it.
- **Evidence**: a fixture with an RSA key pair generator, an AES/GCM cipher in `src/A.java` and BouncyCastle declared in `pom.xml`, scanned with `--format cbom,sarif,json` (the Action's formats plus JSON for comparison), CLI at `45031cb`:

  | Report | Findings |
  |---|---|
  | JSON | `high` `key-pair-generator-java`; `informational` `cipher-recognized-java`; `informational` `library-maven-bouncycastle` |
  | SARIF | `high` `key-pair-generator-java` only |

  The Action's `findings_list` reads only the SARIF results, so this run gives `findings` = 1, `high` = 1, `info` = 0.
- **Disagreement**: the Action README says "Total number of findings", which reads as including informational ones: this disagreement is reported to the Action's maintainer (spec FR-011), and the docs follow the scripts.
- **Alternatives considered**: repeat the README wording (wrong for users who read `info`).

## R5. Messages to list in troubleshooting

- **Decision**: the README's seven messages, plus the two the scripts print that a user acts on: `The scan failed (CLI exit code N)` (`scan.sh`) and `Torvon reported findings at or above fail-on` (`gate.sh`).
- **Rationale**: with `exclude` and `lang`, a typo now ends in CLI exit code 2, which the README does not list.

## R6. Keeping the docs in step with the Action

- **Decision**: no automated check across repositories. Add rows to `specs/001-mintlify-docs/contracts/fact-sources.md` for inputs, outputs, permissions and messages, and a manual input/output diff in [quickstart.md](quickstart.md) step 2.
- **Rationale**: `scripts/check-docs.sh` runs offline on this repository alone; fetching the Action would add a network step to the quality gate.
- **Alternatives considered**: vendoring `action.yml` into this repository (a second copy that drifts).
