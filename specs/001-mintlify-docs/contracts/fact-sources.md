# Contract: where each documented fact comes from

| Fact | Source of truth | Page |
|---|---|---|
| Commands, options, defaults, possible values, env vars | `crates/torvon-scan/tests/snapshots/help__*.snap` | `cli/commands`, `cli/flags-and-exit-codes` |
| Default format of `scan repo`, what `-v` prints | `specs/010-scan-repo-text/contracts/text-report.md`, `crates/torvon-scan/src/commands/output_format.rs`, `crates/torvon-report/src/explain/` | `cli/flags-and-exit-codes`, `quickstart`, `reference/scan-endpoint` |
| Exit codes | same snapshots and README table | `cli/flags-and-exit-codes` |
| Install steps, file names, checksum step, env vars | `README.md`, `install.sh`, `install.ps1`, `.github/workflows/build.yml` | `installation` |
| GitLab CI example, manual download step | `README.md` Use in CI, `install.sh` | `guides/ci` |
| GitHub Action examples, behavior, versioning, inputs, defaults, permissions, runners | `action.yml`, `scripts/` and `README.md` of `TorvonHQ/scan-action` | `guides/github-action`, `guides/ci`, `README.md` Use in CI |
| Commit SHAs of the pinned actions in the examples | `git ls-remote --tags` of `TorvonHQ/scan-action` and `actions/checkout` | `guides/github-action`, `guides/endpoints-in-ci`, `README.md` Use in CI |
| Action inputs and their defaults | `action.yml` of `TorvonHQ/scan-action` at the documented release | `guides/github-action` |
| Action outputs and what they count | `action.yml`, `scripts/summary.sh`, `scripts/lib/findings.sh` of `TorvonHQ/scan-action` | `guides/github-action` |
| Action permissions and messages | `scripts/*.sh` and `README.md` of `TorvonHQ/scan-action` | `guides/github-action` |
| Endpoint action inputs, outputs, gates and job summary | `endpoint/action.yml`, `scripts/endpoint-*.sh`, `scripts/gate.sh` and `README.md` of `TorvonHQ/scan-action` | `guides/endpoints-in-ci` |
| How `exclude` and `lang` reach the CLI, and what the patterns match | `scripts/scan.sh` of `TorvonHQ/scan-action`; runs of the built CLI (`specs/004-github-action-docs/research.md`) | `guides/github-action`, `cli/flags-and-exit-codes` |
| What the SARIF file holds and leaves out | `crates/torvon-report/src/sarif/`, `corpus/golden/*.sarif` | `guides/ci` |
| `torvon:` properties | a CBOM produced from `corpus/` by the built binary; `crates/torvon-cbom` | `reference/cbom-format` |
| Terraform resources, defaults and TLS policies | `crates/torvon-rules/rules/terraform*.toml`, `corpus/golden/terraform-mixed.findings.json`, `corpus/README.md` | `reference/detectors-and-rules`, `reference/limits` |
| Languages and rule format | `torvon langs list`, `crates/torvon-rules/rules/README.md` | `reference/detectors-and-rules` |
| What is not analyzed | `README.md`, `corpus/README.md` | `reference/limits` |
| Dependency files read (npm included) and the `package-type` values | `crates/torvon-detect/src/manifest/format.rs`, `crates/torvon-cbom/src/contract/library.rs`, `corpus/golden/ts-coverage.findings.json` | `reference/detectors-and-rules`, `reference/cbom-format` |
| Third-party JavaScript libraries and the import requirement | `crates/torvon-rules/rules/ts.toml`, `js.toml` (`imports`), `corpus/README.md` | `reference/detectors-and-rules`, `reference/limits` |
| Track, status and primitive per algorithm name; `track` on post-quantum findings | `crates/torvon-rules/rules/README.md` (`by_algorithm`), `corpus/golden/ts-coverage.findings.json` | `reference/detectors-and-rules`, `reference/cbom-format` |
| `scan endpoint` options, defaults and exit codes | `crates/torvon-scan/tests/snapshots/help__scan_endpoint.snap` | `reference/scan-endpoint`, `cli/commands`, `guides/endpoints-in-ci` |
| Endpoint findings, recognized providers and what is not measured | `crates/torvon-endpoint/data/`, `corpus/endpoint/README.md` | `reference/scan-endpoint` |
| P-256 CA findings, public trust and what each browser vendor published | `specs/013-p256-ca-chain/spec.md` (FR-001 to FR-012, Sources), `crates/torvon-endpoint/data/taxonomy.toml` | `reference/scan-endpoint`, `guides/endpoints-in-ci` |
| Weak certificate, chain verdict and ML-KEM negotiation findings | `specs/013-p256-ca-chain/spec.md` (FR-016 to FR-021), `crates/torvon-endpoint/data/taxonomy.toml` | `reference/scan-endpoint`, `reference/cbom-format`, `guides/endpoints-in-ci` |
| Endpoint CBOM properties | `specs/005-scan-endpoint/contracts/cbom-properties.md`, `crates/torvon-cbom/src/property_names.rs` | `reference/cbom-format` |
| Release notes | `CHANGELOG.md`, through `scripts/changelog-page.sh` | `changelog` |
| Network, data handling, release checks, vulnerability reports | `SECURITY.md`, `CLAUDE.md` Fixed decisions | `security` |

Where sources disagree, the built tool wins and the disagreement is reported to the maintainer.
