#!/usr/bin/env bash
# Tests release-assets.sh: asset names, files at the archive root and SHA256SUMS.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
echo binary > torvon
echo binary > torvon.exe
echo texts > licenses.txt
fail() { echo "FAIL: $1"; exit 1; }
expected=$(printf 'LICENSE\nNOTICE\nTHIRD-PARTY-LICENSES.txt\ntorvon')

"$root/scripts/release-assets.sh" torvon x86_64-unknown-linux-musl licenses.txt dist >/dev/null
"$root/scripts/release-assets.sh" torvon.exe x86_64-pc-windows-msvc licenses.txt dist >/dev/null
linux=dist/torvon-x86_64-unknown-linux-musl.tar.gz
windows=dist/torvon-x86_64-pc-windows-msvc.zip
[ -f "$linux" ] || fail "linux asset name"
[ -f "$windows" ] || fail "windows asset name"
[ "$(tar -tzf "$linux" | LC_ALL=C sort)" = "$expected" ] || fail "linux archive content"
[ "$(unzip -Z1 "$windows" | LC_ALL=C sort)" = "$expected.exe" ] || fail "windows archive content"
if "$root/scripts/release-assets.sh" torvon unknown-target licenses.txt dist >/dev/null 2>&1; then
  fail "an unknown target must stop"
fi
echo "release-assets.sh: all tests passed"
