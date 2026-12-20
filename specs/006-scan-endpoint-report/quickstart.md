# Quickstart: validating the feature

Run from the repository root. No public server is needed.

```sh
cargo test -p torvon-endpoint          # every row per fixture server
cargo test -p torvon-report            # text and HTML goldens, hostile values
cargo test -p torvon-scan --test it -- scan_endpoint help::
```

Review a changed golden by hand after `TORVON_BLESS=1 cargo test -p torvon-report`.

| Check | Expected |
|---|---|
| Fixture that accepts RSA key transport and TLS 1.0 | both findings (SC-001) |
| `--fail-on` at each level, before and after | same exit code (SC-002) |
| `scan endpoint <targets> -f text` twice | identical text (SC-007) |
| `-f cbom --summary` | exit 2 |
| `-f text | cat` | no escape codes |
| `-f html --out r` opened in a browser | light, dark and print readable; summary links work |
