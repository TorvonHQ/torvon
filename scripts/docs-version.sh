#!/usr/bin/env bash
# Writes the latest released version in CHANGELOG.md to the version link of docs/docs.json.
#   scripts/docs-version.sh            rewrite the link label
#   scripts/docs-version.sh --check    fail if the label is out of date
set -euo pipefail
cd "$(dirname "$0")/.."

config=docs/docs.json
label='"label": "v[0-9][^"]*"'

version=$(tr -d '\r' < CHANGELOG.md | awk '/^## .*[0-9]{4}-[0-9]{2}-[0-9]{2}$/ && !found { sub(/^## \[?/, ""); sub(/[] ].*$/, ""); print; found = 1 }')
[ -n "$version" ] || { echo "docs-version: no release found in CHANGELOG.md" >&2; exit 1; }
[ "$(grep -cE "$label" "$config")" -eq 1 ] || { echo "docs-version: $config must have one version link" >&2; exit 1; }

case ${1:-} in
  "")
    updated=$(mktemp)
    trap 'rm -f "$updated"' EXIT
    sed -E "s/$label/\"label\": \"v$version\"/" "$config" > "$updated"
    cat "$updated" > "$config"
    ;;
  --check)
    if ! grep -qF "\"label\": \"v$version\"" "$config"; then
      echo "docs-version: $config does not show v$version; run scripts/docs-version.sh" >&2
      exit 1
    fi
    ;;
  *) echo "usage: scripts/docs-version.sh [--check]" >&2; exit 2 ;;
esac
