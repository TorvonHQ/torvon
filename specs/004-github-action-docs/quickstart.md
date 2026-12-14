# Quickstart: validate the Action documentation

## Prerequisites

- The CLI built from the commit being documented: `cargo build -p torvon-scan` (`target/debug/torvon`).
- The Action's source at the documented release, from a clone of `TorvonHQ/scan-action` with its tags: `git -C <scan-action clone> show v1.1.1:action.yml`.
- Node.js 20.17+ for `npx mint`.

## 1. Repository checks

```sh
scripts/check-docs.sh          # navigation, frontmatter, forbidden claims, no key material
(cd docs && npx mint broken-links)
```

Expected: `docs checks passed`; no broken links, including `/guides/ci#sarif-and-code-scanning`, `/guides/ci#run-the-command-yourself` and `/guides/github-action#skip-paths`.

## 2. Inputs and outputs match the Action

```sh
git -C <scan-action clone> show v1.1.1:action.yml | awk '/^inputs:/{s=1;next} /^outputs:/{s=2;next} /^runs:/{s=0} s && /^  [a-z-]+:$/{gsub(/[ :]/,""); print}' |
  while read -r name; do grep -qF -- "\`$name\`" docs/guides/github-action.mdx || echo "missing: $name"; done
```

Expected: no output.

## 3. Pattern examples behave as stated

Run every pattern in the page's pattern table against the fixture in [research.md](research.md#r2) (folders `services/api/src/test`, `services/api/main`, `test`, `web/a.min.js`):

```sh
torvon scan repo . -x '<pattern>' --format json --out out
grep -o '"file": "[^"]*"' out/torvon.findings.json | sort -u
```

Expected: the files listed match the "Skips" column of [contracts/action-page.md](contracts/action-page.md#exclude-rules). For `path` + `exclude`, scan `services/api` with `-x src/test` (skips) and with `-x services/api/src/test` (skips nothing).

## 4. Examples run on GitHub (manual, once per release of the page)

In a throwaway public test repository containing the same fixture, paste each YAML block from the page, changing only folder names. Check for each:

| Example | Expected |
|---|---|
| Quick start | Job passes; summary lists counts; alerts in the Security tab |
| `fail-on: high` | Job fails with `Torvon reported findings at or above fail-on: high` |
| `exclude` | Files under `test` folders absent from annotations and alerts |
| `path` + `exclude` | Same, for the subfolder |
| `lang: java` | Only Java files in the alerts |
| `lang: go` | Job fails with `The scan failed (CLI exit code 2)` |
| Artifacts | Artifact with `torvon.sarif` and `torvon.cbom.json` |
| Monorepo matrix | Two jobs, two categories, both uploads accepted |
| Outputs | Later step prints the counts |

## 5. Claims

Run the `claim-checker` agent on `docs/guides/github-action.mdx`, `docs/guides/ci.mdx`, `docs/cli/flags-and-exit-codes.mdx` and `README.md`. Expected: no finding.
