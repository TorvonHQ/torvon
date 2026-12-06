#!/usr/bin/env bash
# Fails if any Rust source file (outside tests) exceeds MAX_LINES (default 400).
set -euo pipefail
cd "$(dirname "$0")/.."

MAX="${MAX_LINES:-400}"
bad=0
while IFS= read -r -d '' f; do
  n=$(wc -l < "$f")
  if [ "$n" -gt "$MAX" ]; then
    echo "too long ($n > $MAX lines): $f"
    bad=1
  fi
done < <(find crates -name '*.rs' -not -path '*/tests/*' -not -path '*/target/*' -print0)

exit "$bad"
