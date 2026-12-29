# Report schemas

| File | What it is |
|---|---|
| `findings-v1.schema.json` | The findings JSON of Torvon Scan |
| `endpoint-v1.schema.json` | The findings JSON of `scan endpoint`, numbered independently |
| `sarif-structure.schema.json` | The part of SARIF that `torvon.sarif` uses, closed to anything else |
| `sarif-2.1.0.schema.json` | The official SARIF 2.1.0 JSON Schema, unchanged, used by tests only |

In the two report schemas a list of known values is written as `examples` and no object is closed, so a newer report of the same number still validates. The tests close both, so a field or value that is not described fails there. `docs/schemas/` holds copies that must be identical; `scripts/check-docs.sh` compares them.

`sarif-2.1.0.schema.json` is a work of OASIS Open (SARIF Technical Committee), published with SARIF Version 2.1.0 Errata 01 under the OASIS IPR Policy (https://www.oasis-open.org/policies-guidelines/ipr/). Copyright OASIS Open. It is not covered by the license of this repository.

- Source: https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json
- SHA-256: `c3b4bb2d6093897483348925aaa73af03b3e3f4bd4ca38cef26dcb4212a2682e`
