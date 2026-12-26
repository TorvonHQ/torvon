# Data model

## `torvon-cbom`

| Type | Change | Rules |
|---|---|---|
| `AssetKind` | new `Material` (`material`) | has no primitive; needs a material type |
| `CryptoAsset` | `mode: Option<Mode>`, `material_type: Option<MaterialType>` | `mode` only on an algorithm; `material_type` exactly on `Material` |
| `Mode` | `cbc`, `ecb`, `ccm`, `gcm`, `cfb`, `ofb`, `ctr`, `other`, `unknown` | the CycloneDX 1.6 values |
| `MaterialType` | `initialization-vector`, `nonce`, `password`, `secret-key`, `other` | |
| `Finding` | `written_name: Option<String>` | present only when it differs from the asset name |

Identity of an asset: kind, name, primitive, key size, mode, material type, endpoint. `bom-ref` adds mode and material type to the hashed text only when present (FR-027).

## `torvon-detect`

| Type | Change |
|---|---|
| `Hit` | keeps the start and end byte of the finding node |
| `RawFinding` | `written`, `material_type`; `size_is_own` (false for a size received by a join); `key_family` for the band |

Order inside one file: resolve captures → compose C# signatures and drop claimed hits (D4) → resolve family and variant → hybrid KEM → join sizes (D1) → sort and remove repeats. Mode and canonical name are set in `assembly`.

## `torvon-rules`

| Type | Change | Rules |
|---|---|---|
| `AlgorithmVariant` | `name`, `asset`, `material` | `material` exactly when the entry's asset is material; `by_algorithm` sets at least one field |
| `Rule` | `material: Option<MaterialType>` | required by `asset = "material"` |
| `KeySizeSeverity` | optional `recommendation` | used instead of the rule's when the band applies |
| `NameCatalogue` | entries `{canonical, written[], language?}` | a written name under two canonical names for one language is refused (FR-021) |

## `torvon-report`

`FindingView` gets `mode` and `name_as_written`.
