# Implementation Plan: Mintlify documentation site

**Branch**: `001-mintlify-docs` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-mintlify-docs/spec.md`

## Summary

Add a `docs/` folder at the repository root that Mintlify publishes as is: `docs.json` plus MDX pages for the topics in the spec. Facts come from the released tool (help snapshots, README, rule files), never from memory. A small script checks the folder against those sources and against the claims Torvon must not make, so the docs cannot drift silently. No Rust crate changes.

## Technical Context

**Language/Version**: MDX pages and one JSON config; one POSIX shell check script (as in `scripts/`)

**Primary Dependencies**: Mintlify CLI (`mint`, npm, Node.js 20.17+) for local preview and validation only; not a build dependency of the Rust workspace

**Storage**: Files under `docs/`

**Testing**: `mint validate`, `mint broken-links`, plus `scripts/check-docs.sh` (facts in sync, forbidden claims, nav matches files)

**Target Platform**: Mintlify hosted site, connected to the GitHub repository with the docs subdirectory set to `docs`

**Project Type**: Documentation site inside an existing Rust CLI repository

**Performance Goals**: N/A

**Constraints**: Facts must match the released tool; no regulatory, deadline, fine or quantum-timeline statements; no key material; read-only, offline, no telemetry stated truthfully

**Scale/Scope**: About 9 pages and one config file

## Constitution Check

*GATE: passed before research; re-checked after design, still passed.*

| Principle | Result |
|---|---|
| I. Read-only, offline, no secrets | Pass: pages state it; samples contain no key material (FR-012, checked by script) |
| II. Precision over recall | Pass: docs repeat the limits from `corpus/README.md` and the README, and say no findings is not proof of safety |
| III. Rules are data | Pass: the rules page describes the TOML data model and links to the source; no new rules |
| IV. Layered crates | Pass: no crate added, no Rust changed |
| V. Tests first, gates green | Pass with note: the check script is written before the pages (see tasks); `scripts/check.sh` stays green |
| VI. Honest claims | Pass: `claim-checker` agent is run on `docs/`; script greps a forbidden-terms list |
| VII. Stable contract | Pass: docs describe, never change, commands, flags, exit codes and `torvon:` properties |

No violations; Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/001-mintlify-docs/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── docs-config.md
│   └── fact-sources.md
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
docs/
├── docs.json
├── index.mdx                  # introduction
├── quickstart.mdx
├── installation.mdx
├── cli/
│   ├── commands.mdx           # scan repo, validate, rules list, langs list
│   └── flags-and-exit-codes.mdx
├── reference/
│   ├── cbom-format.mdx        # CycloneDX 1.6 and torvon: properties
│   ├── detectors-and-rules.mdx
│   └── limits.mdx             # what is not analyzed
├── guides/
│   └── ci.mdx
└── logo/                      # light.svg, dark.svg, favicon-light.svg, favicon-dark.svg

scripts/
└── check-docs.sh              # new: facts in sync, forbidden claims, nav vs files
```

**Structure Decision**: One folder `docs/` at the repository root, with the Mintlify config at its root. Two navigation groups to start (Get started, Reference) plus Guides. A `limits` page keeps the "not analyzed" list in one place so other pages link to it instead of copying it. `scripts/check-docs.sh` is called from `scripts/check.sh` so the gates cover the docs.

## Complexity Tracking

None.
