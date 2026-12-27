# Contract: what changes in the output

The contract version stays `1`. Everything here is an addition to the format; the changed names and values are the breaking part (spec, "Order of delivery").

## CBOM

Algorithm with a mode:

```json
{"assetType": "algorithm", "algorithmProperties": {"primitive": "ae", "mode": "gcm"}}
```

Material:

```json
{"assetType": "related-crypto-material", "relatedCryptoMaterialProperties": {"type": "initialization-vector"}}
```

A material component has a `name` (`initialization-vector`, `nonce`, `password`, `secret-key`, `algorithm-parameter`, `pss-parameters` and the others of FR-012) and `evidence.occurrences`. It never has a value.

Finding property, only when the source spells the name differently:

```text
torvon:finding:<n>:name-as-written = sha1
```

## Findings JSON

| Field | When |
|---|---|
| `mode` | the asset has one |
| `name_as_written` | it differs from `algorithm` |
| `asset` = `material` | material assets |

Both new fields are absent, not `null`, otherwise.

## SARIF and HTML

No new field. Name, primitive and size agree with the CBOM (FR-028).
