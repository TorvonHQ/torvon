# Contract: JSON reports

## Addresses

| Report | `$schema` in the report and `$id` in the schema | Source file | Published copy |
|---|---|---|---|
| Repository | `https://docs.torvon.io/schemas/findings/v1.json` | `crates/torvon-report/schemas/findings-v1.schema.json` | `docs/schemas/findings/v1.json` |
| Endpoint | `https://docs.torvon.io/schemas/endpoint/v1.json` | `crates/torvon-report/schemas/endpoint-v1.schema.json` | `docs/schemas/endpoint/v1.json` |

Nothing fetches these addresses.

## Versioning rule

- `schema` changes when a field is removed or changes meaning. The two reports are numbered independently.
- New fields and new values keep the number. Consumers ignore what they do not know.

## Output

Keys stay sorted, so `$schema` is the first key. The repository report stays indented; the endpoint report stays compact. Both end with one newline. Both are written as `torvon.findings.json`; `$schema` tells them apart.

## Checks

| Check | Fails when |
|---|---|
| Published schema on every golden and rendered report | a report is rejected |
| Strict copy on the same documents | a field or listed value is not described |
| Values the code can write against `examples` | a value is missing from a list |
| Published schema shape | it has `enum`, `additionalProperties: false`, or a `const` other than `schema` |
| `$id` | it differs from the report's `$schema` |
| `scripts/check-docs.sh` | a published copy is missing or differs |
