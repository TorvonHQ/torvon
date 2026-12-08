# Contract: where each documented fact comes from

| Fact | Source of truth | Page |
|---|---|---|
| Commands, options, defaults, possible values, env vars | `crates/torvon-scan/tests/snapshots/help__*.snap` | `cli/commands`, `cli/flags-and-exit-codes` |
| Exit codes | same snapshots and README table | `cli/flags-and-exit-codes` |
| Install steps, file names, checksum step, env vars | `README.md`, `install.sh`, `install.ps1`, `.github/workflows/build.yml` | `installation` |
| CI examples | `README.md` Use in CI | `guides/ci` |
| What the SARIF file holds and leaves out | `crates/torvon-report/src/sarif/`, `corpus/golden/*.sarif` | `guides/ci` |
| `torvon:` properties | a CBOM produced from `corpus/` by the built binary; `crates/torvon-cbom` | `reference/cbom-format` |
| Languages and rule format | `torvon langs list`, `crates/torvon-rules/rules/README.md` | `reference/detectors-and-rules` |
| What is not analyzed | `README.md`, `corpus/README.md` | `reference/limits` |

Where sources disagree, the built tool wins and the disagreement is reported to the maintainer.
