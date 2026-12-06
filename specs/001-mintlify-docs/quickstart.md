# Validation guide: Mintlify documentation site

## Prerequisites
- Node.js 20.17 or newer (not 25) for the Mintlify CLI
- A built `torvon` binary (`cargo build --release -p torvon-scan`) to compare with the docs

## 1. Config and navigation
```sh
cd docs
npx mint validate
npx mint broken-links
```
Expected: no errors, no broken links (SC-002, SC-006).

## 2. Preview
```sh
npx mint dev
```
Open the printed local address; every page in the navigation opens (SC-006).

## 3. Facts and claims
```sh
scripts/check-docs.sh
```
Expected: exit 0. It confirms flags and values from the `scan repo` help snapshot appear in the flags page, navigation matches files, and no forbidden claim or key block is found (SC-003, SC-005).

## 4. First-scan path
Follow `docs/installation.mdx` and `docs/quickstart.mdx` on a clean machine or shell. Expected: a report is written within 10 minutes (SC-001).

## 5. Repository gates
```sh
scripts/check.sh --fast
```
Expected: pass; no Rust changed.

Contracts: [docs-config](contracts/docs-config.md), [fact-sources](contracts/fact-sources.md). Entities: [data-model](data-model.md).
