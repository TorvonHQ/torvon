#!/usr/bin/env bash
# Writes the license texts of every crate in the binary: <out-file>. Needs cargo-about.
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: $0 <out-file>" >&2; exit 2; }
cd "$(dirname "$0")/.."
cargo fetch --locked --quiet
# Offline: license texts come from the downloaded crates only; no service is asked.
cargo about generate --offline --locked --manifest-path crates/torvon-scan/Cargo.toml about.hbs -o "$1"
