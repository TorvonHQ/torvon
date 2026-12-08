# Research: SARIF output for GitHub code scanning

From the code and GitHub's SARIF documentation (2026-12-07 and 08). Not yet tested with a real upload.

## R1. Current output
Rules repeat the recommendation in `shortDescription`, `fullDescription` and `help.text` and have no `properties`. The driver has `name` and `version`. Informational findings and libraries are `note` results. A finding with no line has no `region`.

## R2. Security severity
- **Decision**: rule `properties["security-severity"]`, a string: critical "9.5", high "8.0", medium "5.5", low "2.0", with tag `security`.
- **Rationale**: GitHub maps over 9.0, 7.0-8.9, 4.0-6.9 and 0.1-3.9 to its four labels. The descriptor already takes the most serious result (findings are sorted by severity).
- **Alternatives**: `level` only, which gives just Error, Warning and Note.

## R3. How titles reach the SARIF
- **Decision**: optional `title` on `Rule`; `Report::build` collects rule id to title from `ReportInput.rules`; the SARIF reporter uses it as `shortDescription`, falling back to the recommendation.
- **Rationale**: the CBOM, `torvon-cbom` and `torvon-detect` stay untouched.
- **Alternatives**: a title on each finding (changes the CBOM contract types).

## R4. Requiring titles
- **Decision**: a test over the built-in catalogue fails when a rule whose severity, or key-size severity, is above `info` has no title, or a title is over 80 characters. The loader rejects an empty or over-long title.
- **Rationale**: meets FR-004 without forcing titles on inventory rules and test fixtures.

## R5. Inventory and the "partial" mark
- **Decision**: by default the SARIF reporter lists only findings above informational and no libraries; `--sarif-inventory` lists them too, as before. The model counts the alerting findings beyond its 100,000 limit separately, and the SARIF `findings_left_out` is that count plus what the 25,000 cap drops.
- **Rationale**: informational entries cut by the model limit must not mark the run partial (FR-008).
- **Alternatives**: `kind: "informational"` results, which GitHub does not document as supported.

- **Flag**: `--sarif-inventory`, boolean, no environment variable (like `--strict`). The name says it affects the SARIF only. `torvon-scan` passes it to `SarifReporter`. `render_all` already has 5 parameters, the clippy limit, so group `formats` and the flag in one value.
- **Left out with the flag**: `findings_left_out` counts every omitted entry, as today.

## R6. Run completeness
- **Decision**: keep `executionSuccessful` as today.
- **Rationale**: minimal impact. `toolExecutionNotifications` can come later.

## R7. Fields not added
Columns, `partialFingerprints`, `precision`, `problem.severity`, `name`, `helpUri`, `help.markdown`, `automationDetails`. The upload action computes fingerprints; there is no per-rule precision data. GitHub's table lists columns as required although its minimum example is not consistent with it: confirm with the real upload in quickstart.md.

## R8. Official schema
- **Decision**: store the OASIS SARIF 2.1.0 schema in `crates/torvon-report/schemas/` and validate in tests.
- **Rationale**: tests stay offline. Record its origin and license notice with the file.

## R9. Information address
`https://github.com/TorvonHQ/torvon`, the repository the docs already link.

## R10. GitHub limits
25,000 results per run (rejected above), top 5,000 by severity kept, 10 MB compressed.

## Sources
- https://docs.github.com/en/code-security/concepts/code-scanning/sarif-files
- https://docs.github.com/en/code-security/reference/code-scanning/sarif-files/sarif-support
- https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html
