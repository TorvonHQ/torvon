#!/usr/bin/env bash
# Checks the Mintlify docs folder against the tool's own text and the claims it must not make.
#   scripts/check-docs.sh
set -euo pipefail
cd "$(dirname "$0")/.."

docs=docs
snap=crates/torvon-scan/tests/it/snapshots/it__help__scan_repo.snap
fail=0
bad() { echo "check-docs: $1" >&2; fail=1; }

[ -f "$docs/docs.json" ] || { bad "$docs/docs.json is missing"; exit 1; }
[ -f "$snap" ] || { bad "$snap is missing"; exit 1; }

# Page paths listed in the navigation: only the strings inside "pages" arrays.
nav_pages=$(awk '
  /"pages"[[:space:]]*:/ { inpages = 1 }
  inpages { while (match($0, /"[A-Za-z0-9\/_-]+"/)) { print substr($0, RSTART + 1, RLENGTH - 2); $0 = substr($0, RSTART + RLENGTH) } }
  inpages && /\]/ { inpages = 0 }
' "$docs/docs.json" | grep -vx 'pages' | sort -u)
[ -n "$nav_pages" ] || bad "$docs/docs.json lists no pages"

# Navigation and files agree.
for p in $nav_pages; do
  [ -f "$docs/$p.mdx" ] || bad "navigation lists $p but $docs/$p.mdx does not exist"
done
while IFS= read -r -d '' file; do
  page=${file#"$docs"/}; page=${page%.mdx}
  echo "$nav_pages" | grep -qxF -- "$page" || bad "$file is not in the navigation"
done < <(find "$docs" -name '*.mdx' -print0)

# Every page has a title and a description.
while IFS= read -r -d '' file; do
  head -1 "$file" | grep -qx -- '---' || bad "$file has no frontmatter"
  grep -qE '^title: .+' "$file" || bad "$file has no title"
  grep -qE '^description: .+' "$file" || bad "$file has no description"
done < <(find "$docs" -name '*.mdx' -print0)

# Every option and value of `scan repo` appears on the flags page.
flags=$docs/cli/flags-and-exit-codes.mdx
[ -f "$flags" ] || bad "$flags is missing"
options=$(grep -E '^[[:space:]]+(-[a-z], )?--[a-z-]+' "$snap" | grep -oE -- '--[a-z-]+' | sort -u)
values=$(grep -oE 'possible values: [^]]+' "$snap" | sed 's/possible values: //; s/,/ /g')
[ -n "$options" ] || bad "no options found in $snap"
[ -n "$values" ] || bad "no possible values found in $snap"
if [ -f "$flags" ]; then
  for opt in $options; do
    grep -qF -- "$opt" "$flags" || bad "$flags does not mention $opt"
  done
  for val in $values; do
    grep -qF -- "$val" "$flags" || bad "$flags does not mention the value $val"
  done
fi

# Claims the docs must not make (see specs/001-mintlify-docs/contracts/forbidden-claims.md).
if grep -rniIE '\b(GDPR|HIPAA|DORA|NIS2|FIPS|PCI)\b|compliance with|\bdeadlines?\b|by 20[0-9]{2}\b|within [0-9]+ years|years until|\bfines?\b|\bpenalt(y|ies)\b|q-day|\bcertified\b' "$docs" >&2; then
  bad "a forbidden claim was found"
fi
if grep -rnIE -- '-----BEGIN|ssh-(rsa|ed25519) AAAA' "$docs" >&2; then
  bad "key or certificate material was found"
fi

# Statements the home page must make.
home=$docs/index.mdx
if [ -f "$home" ]; then
  for w in "No findings does not mean" "read-only" "offline" "telemetry"; do
    grep -qi -- "$w" "$home" || bad "$home does not say: $w"
  done
else
  bad "$home is missing"
fi

# Release file names on the install page are the ones a release publishes: the archives are named
# by the packaging script and SHA256SUMS by the release workflow.
install=$docs/installation.mdx
if [ -f "$install" ]; then
  for name in $(grep -oE 'torvon-[a-z0-9_-]+(-musl|-msvc)\.(tar\.gz|zip)|SHA256SUMS' "$install" | sort -u); do
    if [ "$name" = SHA256SUMS ]; then
      grep -qF -- "$name" .github/workflows/build.yml || bad "$name is not written by build.yml"
    else
      target=${name#torvon-}
      extension=zip
      case $name in *.tar.gz) extension=tar.gz ;; esac
      target=${target%".$extension"}
      grep -qF -- "$target) " scripts/release-assets.sh &&
        grep -F -- "$target) " scripts/release-assets.sh | grep -qF -- "archive=torvon-\$target.$extension " ||
        bad "$name is not packaged by release-assets.sh"
    fi
  done
else
  bad "$install is missing"
fi

# The changelog page and the version in the navigation follow CHANGELOG.md. The release pull request is exempt: release-plz writes
# CHANGELOG.md there and does not run the script.
case ${GITHUB_HEAD_REF:-} in
  release-plz-*) ;;
  *)
    bash scripts/changelog-page.sh --check || fail=1
    bash scripts/docs-version.sh --check || fail=1
    ;;
esac

# The published schemas of the JSON reports are exact copies of the ones the tests use.
for report in findings endpoint; do
  source=crates/torvon-report/schemas/$report-v1.schema.json
  copy=$docs/schemas/$report/v1.json
  cmp -s "$source" "$copy" || bad "$copy differs from $source"
done

if [ "$fail" -eq 0 ]; then echo "docs checks passed"; fi
exit "$fail"
