#!/usr/bin/env bash
# Packs one release archive: <binary> <target> <third-party-licenses> <out-dir>.
# The asset names carry no version, so the "latest" download URL never changes.
set -euo pipefail
[ $# -eq 4 ] || { echo "usage: $0 <binary> <target> <licenses-file> <out-dir>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/.." && pwd)
binary=$1 target=$2 licenses=$3 out=$4

case "$target" in
  x86_64-unknown-linux-musl) name=torvon archive=torvon-$target.tar.gz ;;
  x86_64-pc-windows-msvc) name=torvon.exe archive=torvon-$target.zip ;;
  *) echo "unknown target: $target" >&2; exit 2 ;;
esac

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp "$binary" "$stage/$name"
chmod 755 "$stage/$name"
cp "$root/LICENSE" "$root/NOTICE" "$stage/"
cp "$licenses" "$stage/THIRD-PARTY-LICENSES.txt"
mkdir -p "$out"
out=$(cd "$out" && pwd)
rm -f "$out/$archive"
files=("$name" LICENSE NOTICE THIRD-PARTY-LICENSES.txt)

if [[ $archive == *.tar.gz ]]; then
  tar -czf "$out/$archive" -C "$stage" "${files[@]}"
elif command -v 7z >/dev/null 2>&1; then
  (cd "$stage" && 7z a -tzip "$out/$archive" "${files[@]}" >/dev/null)
else
  (cd "$stage" && powershell.exe -NoProfile -Command \
    "Compress-Archive -Path torvon.exe,LICENSE,NOTICE,THIRD-PARTY-LICENSES.txt -DestinationPath '$(cygpath -w "$out/$archive")'")
fi
echo "$out/$archive"
