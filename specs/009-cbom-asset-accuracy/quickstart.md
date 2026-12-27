# Quickstart: check the feature

## Setup

Add `corpus/trees/cbom-assets` with the code of issue #55 in Java, JS, TS and C#, plus the cases of the acceptance scenarios.

```bash
cargo run -p torvon-scan -- scan repo corpus/trees/cbom-assets --format cbom --out <tmp>
cargo run -p torvon-scan -- validate <tmp>/torvon.cbom.json
```

Check the flag names against `torvon scan repo --help` before use.

## Expected, per item

| Item | Look for |
|---|---|
| R2 | `RSA` with `parameterSetIdentifier` `1024` and two findings; no `unspecified` for a proven size; 1024 and 2048 apart |
| R1 | `RC4` is `stream-cipher`; `AES/GCM/NoPadding` is `ae`, mode `gcm` |
| R5 | one `SHA1withRSA` signature; no `SHA1` hash for that line |
| R4 | one `SHA-1` hash asset with every location; `name-as-written` where spelled differently |
| R3 | no `IvParameterSpec` or `PBEKeySpec` among the algorithms |
| R6 | `--fail-on critical` exits 1 with RSA 1024 and 0 with RSA 2048 |
| R7 | `AESEngine` appears as `AES` with `name-as-written`; `DSADigestSigner` is never `DSA` |

The scenarios in [spec.md](spec.md) give the exact values; [contracts/cbom-output.md](contracts/cbom-output.md) gives the shapes.

## Gates

```bash
cargo test -p torvon-detect
cargo test -p torvon-rules
TORVON_BLESS=1 cargo test -p torvon-detect --test it golden::
TORVON_BLESS=1 cargo test -p torvon-scan --test it report_golden::
scripts/check.sh
```

Review golden diffs by hand: no pqc mark or line may change, no severity outside R6, and findings are removed only under FR-024.
