# Quickstart: validate the SARIF

## Local
```bash
cargo test -p torvon-rules
cargo test -p torvon-report
TORVON_BLESS=1 cargo test -p torvon-scan --test report_golden   # review the diff by hand
cargo test -p torvon-scan
scripts/check.sh
```
Expected: only `corpus/golden/*.sarif` change; CBOM, JSON and HTML golden files do not. The SARIF diff matches [contracts/sarif-output.md](contracts/sarif-output.md).

## Real upload (publishes to a repository)
1. In a public test repository holding only `corpus/` samples, scan the root with `--format sarif`.
2. Upload with `github/codeql-action/upload-sarif`.
3. Check: no upload warnings; labels Critical, High, Medium, Low; short titles; filter by `pqc-vulnerable`; no inventory alerts, and Note alerts for it after a second upload with `--sarif-inventory`; each alert opens on the right line.
