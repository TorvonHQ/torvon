# Contract: `torvon.sarif`

SARIF 2.1.0, one run, sorted keys, two-space indent, one trailing newline. Only the changes are listed.

## Driver
```json
{ "name": "torvon", "version": "X.Y.Z", "semanticVersion": "X.Y.Z",
  "informationUri": "https://github.com/TorvonHQ/torvon", "rules": [] }
```
`version` and `semanticVersion` are both absent when the tool line has no semantic version.

## Rule
```json
{ "id": "key-pair-generator-java",
  "shortDescription": { "text": "Quantum-vulnerable key pair generation" },
  "fullDescription": { "text": "<recommendation>" },
  "help": { "text": "<recommendation>" },
  "defaultConfiguration": { "level": "error" },
  "properties": { "security-severity": "8.0", "tags": ["security", "pqc-vulnerable"] } }
```
`pqc-vulnerable` is present only for quantum-vulnerable rules.

## Results
- By default only findings above informational and no library results. With `--sarif-inventory`, those are listed too: `level` `note`, and their rules have tag `security` and no `security-severity`.
- `locations[0].physicalLocation.region.startLine` is always present (1 when unknown).
- `message` and result `properties` are unchanged.

## Run
- `findings_left_out` counts only entries that would have been listed.
- Leaving informational entries out does not change `executionSuccessful`.
- `invocations`, `pqc_limit` and `not_measured` are unchanged.
