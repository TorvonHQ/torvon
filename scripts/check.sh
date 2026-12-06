#!/usr/bin/env bash
# Runs every quality gate. Same script locally and in CI.
#   scripts/check.sh          full gates
#   scripts/check.sh --fast   skips the full test suite; runs only the architecture tests
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== fmt";    cargo fmt --all -- --check
echo "== clippy"; cargo clippy --workspace --all-targets -- -D warnings
if [ "${1:-}" = "--fast" ]; then
  echo "== architecture tests"; cargo test -p torvon-arch-tests
else
  echo "== test"; cargo test --workspace
fi
echo "== file size"; scripts/check-file-size.sh
echo "== docs";      scripts/check-docs.sh
echo "all gates passed"
