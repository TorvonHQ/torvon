# Implementation Plan: Complete the GitHub Action documentation

**Branch**: `docs/004-github-action-docs` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/004-github-action-docs/spec.md`

## Summary

Add a docs page `guides/github-action.mdx` that carries everything a user needs to run the Torvon/Scan Action `v1`: quick start, every input (with `exclude` and `lang`), copyable examples, outputs, permissions, troubleshooting, versioning and privacy. The CI guide keeps the exit-code gate, the SARIF section, the manual download and GitLab, and replaces its Action section with a short quick start and a link. The flags page's `--exclude` section links to the Action's `exclude`. Facts come from the Action at `v1.1.1` and from the CLI as built at `45031cb`; every pattern example was run against that build (see [research.md](research.md)). No Rust code, CLI or Action change.

## Technical Context

**Language/Version**: MDX pages and the Mintlify `docs.json`

**Primary Dependencies**: Mintlify CLI (`npx mint`) for local preview and link checks only

**Storage**: Files under `docs/`

**Testing**: `scripts/check-docs.sh` (navigation, frontmatter, forbidden claims), `npx mint broken-links`, the `claim-checker` agent, and the validation runs in [quickstart.md](quickstart.md)

**Target Platform**: Mintlify site published from `docs/`

**Project Type**: Documentation inside the Rust CLI repository

**Performance Goals**: N/A

**Constraints**: Facts match the Action `v1.1.1` (`TorvonHQ/scan-action` at `aec5090`) and the CLI at `45031cb`; no regulatory, deadline, fine or quantum-timeline claim; no key material in examples; the Action's default `version` is not hard-coded

**Scale/Scope**: One new page, edits to `guides/ci.mdx`, `cli/flags-and-exit-codes.mdx`, `docs.json`, `README.md` (one link) and the fact-sources contract

## Constitution Check

*GATE: passed before research; re-checked after design, still passed.*

| Principle | Result |
|---|---|
| I. Read-only, offline, no secrets | Pass: the privacy text says what the Action sends to GitHub and that nothing goes to Torvon; examples hold no key material (checked by `check-docs.sh`) |
| II. Precision over recall | Pass: the page repeats that a scan with no findings is not proof of safety and that excluded files are not scanned |
| III. Rules are data | N/A: no rule changes |
| IV. Layered crates | N/A: no crate changes |
| V. Tests first, gates green | Pass: the pattern facts were run against the built CLI before writing; `scripts/check.sh --fast` (which runs `check-docs.sh`) stays green |
| VI. Honest claims | Pass: `claim-checker` runs on the changed pages; statements about the Action are taken from its `v1.1.1` source |
| VII. Stable contract | Pass: the docs describe, never change, flags, exit codes and Action inputs |

No violations; Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/004-github-action-docs/
├── plan.md
├── research.md
├── data-model.md        # page outline and where each section's facts come from
├── quickstart.md        # validation runs
├── contracts/
│   └── action-page.md   # what the Action page must state, fact by fact
└── tasks.md             # created by /speckit-tasks
```

### Source (repository root)

```text
docs/
├── docs.json                       # add guides/github-action to the Guides group, before guides/ci
├── guides/
│   ├── github-action.mdx           # new: the Action, in full
│   └── ci.mdx                      # Action section shortened to quick start + fail-on + link
└── cli/
    └── flags-and-exit-codes.mdx    # "Excluding paths" links to the Action's exclude section
README.md                           # Use in CI: one link to the Action page, no examples
specs/001-mintlify-docs/contracts/fact-sources.md   # rows for Action inputs, outputs, permissions, messages
```

**Structure Decision**: one page per topic, as in the rest of the site. `guides/ci` stays the entry point for "run it in a pipeline" and keeps its anchors (`#sarif-and-code-scanning` is linked from the flags page), so no inbound link breaks. The new page follows the Action README's order, because users already know it, but drops what the site has elsewhere (what is analyzed, CLI flags) in favor of links.

## Complexity Tracking

None.
