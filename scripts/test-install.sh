#!/usr/bin/env bash
# Tests install.sh against a fake release: a stand-in `curl` serves local files. No network.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
asset=torvon-x86_64-unknown-linux-musl.tar.gz
mkdir -p "$work/bin" "$work/latest/download" "$work/download/v0.1.0"

release() { # <folder> <version>
  printf '#!/bin/sh\necho "torvon %s"\n' "$2" > "$work/torvon"
  chmod +x "$work/torvon"
  tar -czf "$1/$asset" -C "$work" torvon
  (cd "$1" && sha256sum "$asset" > SHA256SUMS)
}
release "$work/latest/download" 0.2.0
release "$work/download/v0.1.0" 0.1.0

cat > "$work/bin/curl" <<EOF2
#!/bin/sh
out=""; url=""
while [ \$# -gt 0 ]; do
  case "\$1" in -o) out="\$2"; shift ;; https://*) url="\$1" ;; esac
  shift
done
echo "\$url" >> "$work/urls"
cp "$work/\${url#https://github.com/TorvonHQ/torvon/releases/}" "\$out"
EOF2
printf '#!/bin/sh\ncase "$1" in -s) echo "${FAKE_OS:-Linux}";; -m) echo "${FAKE_ARCH:-x86_64}";; esac\n' > "$work/bin/uname"
chmod +x "$work/bin/curl" "$work/bin/uname"

run() { PATH="$work/bin:$PATH" TORVON_INSTALL_DIR="$work/dest" sh "$root/install.sh" > "$work/log" 2>&1; }
fail() { echo "FAIL: $1"; cat "$work/log"; exit 1; }
version() { "$work/dest/torvon" --version; }

TORVON_VERSION=v0.1.0 run || fail "pinned install"
[ "$(version)" = "torvon 0.1.0" ] || fail "pinned version"
run || fail "latest install"
[ "$(version)" = "torvon 0.2.0" ] || fail "upgrade in place"

echo tampered >> "$work/latest/download/$asset"
rm -rf "$work/dest"
if run; then fail "a wrong checksum must stop"; fi
[ ! -e "$work/dest/torvon" ] || fail "nothing is installed after a wrong checksum"

printf '#!/bin/sh\nexit 3\n' > "$work/torvon"
tar -czf "$work/latest/download/$asset" -C "$work" torvon
(cd "$work/latest/download" && sha256sum "$asset" > SHA256SUMS)
if run; then fail "a binary that does not run must stop"; fi
[ ! -e "$work/dest/torvon" ] || fail "a binary that does not run is not installed"
if TORVON_VERSION="v0.1.0
x" run; then fail "a version with a second line must stop"; fi
if TORVON_VERSION='v1/../../x' run; then fail "a malformed version must stop"; fi
if FAKE_OS=Darwin run; then fail "an unsupported system must stop"; fi
if FAKE_ARCH=aarch64 run; then fail "an unsupported architecture must stop"; fi
if grep -v '^https://github.com/TorvonHQ/torvon/releases/' "$work/urls"; then fail "unexpected URL"; fi
echo "install.sh: all tests passed"
