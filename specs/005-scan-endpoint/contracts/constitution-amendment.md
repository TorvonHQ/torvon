# Contract: constitution and CLAUDE.md amendment

Applied on 2026-12-17 (constitution 1.1.0). The text in `.specify/memory/constitution.md` and `CLAUDE.md` is the one in force; the drafts below are kept as written and differ from it where they say what `scan repo` never writes to.

## Rules for the final text

- Both files use the same list of network-free commands and the same rule about dependencies.
- The list is `scan repo`, `validate`, `rules`, `langs`. A command added later joins the list in the pull request that adds it.
- `torvon-net` is named only in the pull request that creates it.
- "endpoint" in the findings sentence is added with the first endpoint finding.

## Constitution, principle I (Phase 1 text)

> ### I. Read-only, no secrets in output, network only where named
> The scan never writes to the target and never sends telemetry. `scan repo`, `validate`, `rules` and `langs` never use the network. `scan endpoint` connects only to the targets the user names, and all network code lives in one crate, `torvon-net`. A dependency that touches the network is refused in every other crate. No finding, report or error contains key, certificate or secret material: it names the file and the line, or the endpoint, and the kind of object only.

Principle IV also gets `torvon-net` and `torvon-endpoint` in the layer order. Version 1.0.0 to 1.1.0, `Last Amended` set to the merge date.

## CLAUDE.md

Fixed decisions, first line:

> - The scan is read-only on the target and sends no telemetry. `scan repo`, `validate`, `rules` and `langs` make no network call. `scan endpoint` connects only to the targets given, and no crate except `torvon-net` may use the network.

The Layout section gains the two crates in the same step.

## Same pull request

`README.md` line 7 and `docs/index.mdx` line 10 ("no network"), `deny.toml`, the `torvon-arch-tests` tables, `specs/001-mintlify-docs/contracts/fact-sources.md`; `claim-checker` runs on all of them.
