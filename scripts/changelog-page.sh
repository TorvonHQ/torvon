#!/usr/bin/env bash
# Writes the docs changelog page from CHANGELOG.md.
#   scripts/changelog-page.sh            rewrite docs/changelog.mdx
#   scripts/changelog-page.sh --check    fail if the page is out of date
set -euo pipefail
cd "$(dirname "$0")/.."

page=docs/changelog.mdx

render() {
  cat <<'EOF'
---
title: "Changelog"
sidebarTitle: "Changelog"
description: "Torvon Scan release notes: new detection rules, TLS endpoint checks, report formats and fixes in each version, with links to the binaries."
---

{/* Generated from CHANGELOG.md by scripts/changelog-page.sh. Do not edit. */}

The binaries of each release are on [GitHub Releases](https://github.com/TorvonHQ/torvon/releases).
EOF
  awk '
    # MDX reads < and { as markup, so they are escaped outside code spans.
    function escape(line,   parts, n, i, out) {
      n = split(line, parts, "`")
      for (i = 1; i <= n; i++) {
        if (i % 2 == 1) { gsub(/[<{}]/, "\\\\&", parts[i]) }
        out = out (i > 1 ? "`" : "") parts[i]
      }
      return out
    }
    function close_release() {
      if (open) print "</Update>"
      open = 0
    }
    BEGIN { split("January February March April May June July August September October November December", month, " ") }
    { sub(/\r$/, "") }
    /^## / {
      close_release()
      if ($0 !~ /[0-9]{4}-[0-9]{2}-[0-9]{2}$/) next
      version = $0; sub(/^## \[?/, "", version); sub(/[] ].*$/, "", version)
      split($NF, date, "-")
      printf "\n<Update label=\"%s\" description=\"%s %d, %d\">\n", version, month[date[2] + 0], date[3], date[1]
      open = 1; started = 0
      next
    }
    !open { next }
    /^$/ { blank = 1; next }
    {
      if (blank && started) print ""
      print "  " escape($0)
      blank = 0; started = 1
    }
    END { close_release() }
  ' CHANGELOG.md
}

case ${1:-} in
  "") render > "$page" ;;
  --check)
    if ! diff <(render) <(tr -d '\r' < "$page") >/dev/null; then
      echo "changelog-page: $page is out of date; run scripts/changelog-page.sh" >&2
      exit 1
    fi
    ;;
  *) echo "usage: scripts/changelog-page.sh [--check]" >&2; exit 2 ;;
esac
