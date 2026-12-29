# Quickstart: validate the feature

Run from the repository root:

1. Regenerate the findings goldens: `TORVON_BLESS=1 cargo test -p torvon-scan --test it report_golden::`
2. Regenerate the endpoint golden: `TORVON_BLESS=1 cargo test -p torvon-report --test it endpoint_golden::the_json`
3. Review `git diff --stat corpus/golden crates/torvon-report/tests/golden`: only `*.findings.json` and `endpoint/report.json` change, each by the new top-level fields only.
4. `cargo test -p torvon-report`
5. `scripts/check.sh` once.

Docs check by hand: change one character in `docs/schemas/endpoint/v1.json`, run `scripts/check-docs.sh`, expect a failure that names the file, then undo.
