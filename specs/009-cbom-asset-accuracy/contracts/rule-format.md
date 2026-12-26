# Contract: rule data

Rules are embedded in the binary; this format is internal. Document it in `crates/torvon-rules/rules/README.md`.

## Material

```toml
asset = "material"
material = "other"
algorithm = "algorithm-parameter"
```

```toml
[[rule.by_algorithm]]
match = 'IvParameterSpec|GCMParameterSpec'
asset = "material"
material = "initialization-vector"
name = "initialization-vector"

[[rule.by_algorithm]]
match = 'DESedeKeySpec'
name = "3DES"
primitive = "block-cipher"
```

## `rules/algorithm-names.toml`

```toml
schema = 1

[[name]]
canonical = "SHA-1"
written = ["sha1", "sha-1", "SHA1CryptoServiceProvider", "SHA1Cng", "SHA1Managed"]

[[name]]
canonical = "SHA-1"
written = ["SHA"]
language = "java"
```

The canonical name also matches itself in any letter case. The full list is FR-017.

## Key size band

```toml
severity_by_key_size = { below = 2048, severity = "critical", recommendation = "A key under 2048 bits is weak today, apart from the quantum risk." }
```
