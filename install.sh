#!/bin/sh
# Torvon Scan installer for Linux.
#   curl -fsSL https://raw.githubusercontent.com/TorvonHQ/torvon/main/install.sh | sh
# TORVON_VERSION       release tag such as v0.1.0 (default: latest)
# TORVON_INSTALL_DIR   where to put the binary (default: $HOME/.local/bin)
set -eu

die() { echo "torvon install: $1" >&2; exit 1; }

# Everything runs from main, so a download cut in the middle executes nothing.
main() {
  releases=https://github.com/TorvonHQ/torvon/releases
  asset=torvon-x86_64-unknown-linux-musl.tar.gz

  [ "$(uname -s)" = Linux ] || die "this script installs on Linux; see the releases page: $releases"
  case "$(uname -m)" in
    x86_64 | amd64) ;;
    *) die "unsupported architecture: $(uname -m)" ;;
  esac
  for tool in curl tar sha256sum grep; do
    command -v "$tool" >/dev/null 2>&1 || die "missing required tool: $tool"
  done

  version=${TORVON_VERSION:-}
  case "$version" in *"
"*) die "TORVON_VERSION must look like v0.1.0" ;; esac
  if [ -z "$version" ]; then
    base=$releases/latest/download
  else
    printf '%s\n' "$version" | grep -Eqx 'v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?' ||
      die "TORVON_VERSION must look like v0.1.0"
    base=$releases/download/$version
  fi
  dir=${TORVON_INSTALL_DIR:-$HOME/.local/bin}

  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  for file in "$asset" SHA256SUMS; do
    curl --proto '=https' --tlsv1.2 -fsSL -o "$tmp/$file" "$base/$file" ||
      die "download failed: $base/$file"
  done

  grep -E "^[0-9a-f]{64} [ *]$asset\$" "$tmp/SHA256SUMS" > "$tmp/expected" ||
    die "SHA256SUMS has no entry for $asset"
  (cd "$tmp" && sha256sum -c expected >/dev/null 2>&1) || die "checksum mismatch; nothing was installed"

  tar -xzf "$tmp/$asset" -C "$tmp" torvon
  mkdir -p "$dir"
  [ ! -d "$dir/torvon" ] || die "$dir/torvon is a folder"
  new=$(mktemp "$dir/.torvon.XXXXXX")
  trap 'rm -rf "$tmp" "$new"' EXIT
  cp "$tmp/torvon" "$new"
  chmod 755 "$new"
  # Tried before it replaces the installed one.
  installed=$("$new" --version) || die "the downloaded binary does not run; nothing was changed"
  mv -f "$new" "$dir/torvon"

  echo "installed $installed in $dir"
  case ":$PATH:" in
    *":$dir:"*) ;;
    *) echo "add $dir to your PATH to run: torvon" ;;
  esac
}

main
