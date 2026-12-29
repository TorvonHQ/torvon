# Implementation Plan: Judge the whole chain and the negotiated group of an endpoint

**Branch**: `feature/013-p256-ca-chain` | **Date**: 2026-12-29 | **Spec**: [spec.md](spec.md)

## Summary

`scan endpoint` links the chain it already reads, decides from the leaf whether public trust is indicated, and reports a P-256 CA key (phase 1). It then judges four facts it already measures: ML-KEM accepted and not negotiated, weak RSA keys, weak certificate signatures and a chain that does not validate (phase 2). All of it is in `torvon-endpoint` and `torvon-report`; no new connection, crate or dependency. Both phases ship in one pull request.

## Technical Context

**Language/Version**: Rust, the workspace toolchain; `unsafe` forbidden

**Primary Dependencies**: x509-parser 0.18 (already in `torvon-endpoint`), rcgen 0.14 (tests)

**Storage**: N/A

**Testing**: `cargo test` per crate; corpus cases; golden files; end to end against the local test server

**Target Platform**: Linux, macOS, Windows

**Project Type**: command line tool

**Performance Goals**: none new; a chain has at most 16 certificates

**Constraints**: no new connection (FR-001); no date of an end of trust (FR-010); files of at most 400 lines, functions of at most 50

**Scale/Scope**: nine rules, three properties, one pull request

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Read-only, no secrets, network where named | Pass | Pass: uses the certificates already received; new output is fixed words |
| II. Precision over recall | Pass | Pass: P-256 judged only with public trust indicated; `not-found` is never `OK`; limits listed in every report |
| III. Rules are data, with evidence | Pass | Pass: texts in `taxonomy.toml`, cases per rule in `corpus/endpoint/` |
| IV. Layered crates, one responsibility | Pass | Pass: judgment in `torvon-endpoint`, rendering in `torvon-report`, one line of wiring in `torvon-scan` |
| V. Tests first, gates green | Pass | Pass |
| VI. Honest claims | Pass | Pass: no date in any text; `claim-checker` before each commit |
| VII. Stable contract | Pass | Pass: additions only; contract version `1` |

No violation to track.

## Project Structure

### Documentation

```text
specs/013-p256-ca-chain/
├── spec.md, checklists/requirements.md
├── plan.md, research.md, data-model.md, quickstart.md
├── contracts/findings.md, contracts/output.md
└── tasks.md            # /speckit-tasks
```

### Source code

**Phase 1: P-256 CA keys**

```text
crates/torvon-endpoint/
├── src/chain_path.rs        # new: the walk from the leaf (D-01)
├── src/public_trust.rs      # new: the policy identifiers (D-02)
├── src/p256_ca.rs           # new: result and evidence (D-03)
├── src/probe_tally.rs, probe_result.rs
├── src/certificate_findings.rs, target_findings.rs   # a list of findings (D-05)
├── src/to_cbom_cert.rs      # properties; finding by position
├── src/not_measured.rs
└── data/taxonomy.toml
crates/torvon-cbom/src/property_names.rs
crates/torvon-report/src/endpoint/
├── model.rs, json.rs
├── text/target.rs           # `ca key`; `key` marked by leaf-key only
├── html/chain.rs
└── overview/words.rs        # the words of the `ca key` line
crates/torvon-net/src/       # test server only: chains A and B, in a new file
```

**Phase 2: the other findings**

```text
crates/torvon-endpoint/src/
├── weak_certificate.rs      # new: FR-018
├── chain_verdict.rs         # new: FR-020
├── taxonomy.rs              # FR-016
├── probe_plan.rs, probe_result.rs   # `trust_source` (D-04)
└── data/taxonomy.toml
crates/torvon-report/src/endpoint/     # line markers, summary words
crates/torvon-scan/src/commands/scan_endpoint.rs   # passes the trust source
```

**Structure Decision**: the existing crates; `torvon-arch-tests` does not change.

## Work of each phase

In test-first order: corpus cases and certificate tests, then the measure, the findings, the CBOM, the reports, the golden files and the docs. Then `security-reviewer`, `architecture-reviewer`, `rules-reviewer`, `claim-checker` and `scripts/check.sh`.

Documents of each phase:

- `docs/reference/scan-endpoint.mdx`, `docs/reference/cbom-format.mdx`, the sample in `docs/snippets/scan-endpoint-run.jsx`.
- `corpus/endpoint/README.md`, and the header comment of `taxonomy.toml`.
- `specs/001-mintlify-docs/contracts/fact-sources.md`.
- FR-012 of spec 005 and its `contracts/cbom-properties.md` (the stable rule ids), FR-001, FR-012 and FR-013 of spec 006.
- `docs/guides/endpoints-in-ci.mdx` (what makes `--fail-on high` fail).

## Risks

| Risk | Handling |
|---|---|
| A pipeline with `--fail-on high` starts to fail | Stated in the pull request and release notes (spec, Assumptions) |
| A private CA copies a public policy identifier | A false alarm, not a miss; documented (FR-015) |
| Golden files change widely | Phase 1 diffs only FR-011, FR-012 and FR-014 (SC-003), reviewed by hand |

## Complexity Tracking

None.
