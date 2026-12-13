# Implementation Plan: JavaScript/TypeScript detection gaps

**Branch**: `feature/003-js-ts-detection-gaps` | **Date**: 2026-12-12 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-js-ts-detection-gaps/spec.md`

## Summary

Close five TS/JS gaps with one engine mechanism, one file condition, one manifest reader pair and rules written as data. Rules gain `[[rule.by_algorithm]]`, which sets track, status and primitive per matched algorithm name, and `imports`, which lets a rule run only in files that import a given npm package. On top of these: track and primitive for Node key types and WebCrypto names (R1), rules for ten third-party libraries (R2), post-quantum names in Node, WebCrypto and `@noble/post-quantum` (R3), `package.json` and `package-lock.json` readers (R4), and JWE key management names (R5). A WebCrypto query defect that drops algorithm objects with a second named value (W11) is fixed at its cause. See [research.md](research.md).

Decisions from `/speckit-clarify` (spec, Clarifications 2026-12-12): `crypto.encapsulate` is reported as not-flagged KEM use (D-07); WebCrypto post-quantum and hybrid names are in (D-09); `libsodium-wrappers` gets its own `crypto_*` rules, KEMs included (D-11); JWE findings keep the JOSE name (D-13); npm dev dependencies are not marked apart (D-12).

## Technical Context

**Language/Version**: Rust (workspace toolchain)

**Primary Dependencies**: no new crate. `tree-sitter` 0.27 with the TypeScript, JavaScript and JSON grammars already in `torvon-detect`; `regex`; `toml`.

**Storage**: N/A

**Testing**: `cargo test` per crate; corpus examples per rule; golden files in `corpus/golden/`. Current model only, covering the corrections (research D-14); no separate case tree

**Target Platform**: Linux x64 and Windows x64, as released

**Project Type**: command line tool

**Performance Goals**: no measurable change on the existing trees. One helper pattern (import sources) joins the combined TS/JS query; import-gated rules add no parse.

**Constraints**: offline and read-only; no key material in fixtures; 400 lines per `.rs` file (`file_matcher.rs` is at 372, so new logic goes to new modules); functions of at most 50 lines; existing rule files load unchanged; no change to exit codes, commands or flags

**Scale/Scope**: 32 new rules per language (64 rule entries), 5 changed rules per language, 22 npm library entries, roughly 300 corpus files, 2 new manifest formats. Crates touched: `torvon-rules`, `torvon-detect`, `torvon-scan` (tests only), docs.

## Constitution Check

*Gate before Phase 0, re-checked after Phase 1.*

| Principle | Result |
|---|---|
| I. Read-only, offline, no secrets | Pass. New readers parse JSON already in memory; no dependency added; fixtures hold names and placeholders only. Manifests under `node_modules` are never read. |
| II. Precision over recall | Pass. `crypto.encapsulate` is not marked `post-quantum` because it accepts classical keys (D-07, confirmed in the spec's clarifications). `status` is not added to `privateEncrypt`/`publicDecrypt` (D-05). Generic method names run only in files that import the library (D-10). Every gap that stays is written in `corpus/README.md` and the docs limits page. |
| III. Rules are data, with evidence | Pass. All detection is TOML; every new rule has positive and negative examples in both languages, plus a not-imported negative for library rules. The engine additions are generic (variants, import gate), not per-rule code. |
| IV. Layered crates, one responsibility | Pass. No new crate or dependency edge. New modules each do one thing: `algorithm_variant.rs`, `variant_resolver.rs`, `import_gate.rs`, `npm_manifest.rs`, `npm_lock.rs`. `torvon-scan` gets a test only. |
| V. Tests first, gates green | Pass. Order in each step: loader tests, then corpus examples and value assertions, then rule text. `scripts/check.sh` at the end of each step. |
| VI. Honest claims | Pass. Recommendations reuse existing wording; the post-quantum caveat (FR-021) is kept; docs and README changes go through `claim-checker`. |
| VII. Stable contract | Pass. No property, exit code, command or flag changes. New values (track on post-quantum findings, more statuses, npm libraries), new `bom-ref` values for assets whose primitive changes, and two rule-id moves are recorded in the changelog (D-15). |

Re-checked after design: no violations. Nothing for Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/003-js-ts-detection-gaps/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── rule-format.md      # by_algorithm, imports, query restriction
│   ├── rules-js-ts.md      # every changed and new rule, npm libraries
│   └── output.md           # what changes in findings, CBOM, libraries, docs
```

The cases are those listed in the spec's tables, covered by the usual tests (research D-14).

### Source Code (repository root)

```text
crates/torvon-rules/
├── src/algorithm_variant.rs         # new: one by_algorithm entry, read and checked
├── src/rule.rs                      # Rule.by_algorithm, Rule.imports
├── src/rule_fields*.rs, rule_loader.rs, rule_consistency.rs, rule_limits.rs
├── src/builtin_catalogue.rs         # + libraries-npm.toml
└── rules/
    ├── ts.toml, js.toml             # changed and new rules
    ├── libraries-npm.toml           # new
    └── README.md

crates/torvon-detect/
├── src/engine/
│   ├── variant_resolver.rs          # new
│   ├── import_gate.rs               # new: import sources helper, allows()
│   ├── found.rs                     # RawFinding.track/status/primitive
│   ├── file_matcher.rs              # calls the resolver and the gate only
│   ├── site_dedup.rs                # same rule, same site: richer hit
│   ├── query_rule.rs                # refuses predicates on optional captures
│   └── language_engine.rs           # import helper pattern for ts/js
├── src/assembly/cbom_assembly.rs, library_assembly.rs
├── src/manifest/
│   ├── format.rs, reading.rs, declaration.rs, catalogue.rs
│   ├── npm_manifest.rs              # new
│   └── npm_lock.rs                  # new
└── src/scan/not_measured.rs

crates/torvon-rules/tests/loader_extended_*.rs, loader_pqc.rs        # format additions
crates/torvon-detect/tests/pqc.rs, library_rules_ts.rs             # values per case
crates/torvon-detect/tests/queries_compile.rs                       # query restrictions
crates/torvon-detect/tests/manifests_npm.rs, manifests_hostile.rs  # npm readers
crates/torvon-scan/tests/scan_manifests.rs, scan_manifests_incomplete.rs  # npm entries, not-measured list
crates/torvon-scan/tests/scan_pqc_line.rs                           # post-quantum count and coverage

corpus/
├── ts/<rule-id>/, js/<rule-id>/     # examples of new and changed rules
├── libraries/library-npm-*/         # package.json positives and negatives
├── trees/ts-coverage/                # one use of each newly supported API, package.json
├── golden/*                         # regenerated
└── README.md

README.md, CHANGELOG.md, docs/reference/{limits,cbom-format,detectors-and-rules}.mdx
```

**Structure Decision**: the existing six-crate workspace. Engine changes stay in `torvon-detect/src/engine` and `manifest`; rule data and its validation in `torvon-rules`. No crate is added, so `torvon-arch-tests` needs no change.

## Delivery order

Each step ends with `scripts/check.sh` green and can be its own commit.

1. **Engine: per-algorithm values.** `AlgorithmVariant`, loader checks, `VariantResolver`, `RawFinding` fields, assembly reads them. Track allowed on post-quantum/hybrid rules.
2. **Engine: import gate.** `imports` field, helper pattern, `ImportGate`, `@import_receiver`.
3. **Engine: WebCrypto fix.** Optional-capture refusal in `query_rule::check`; same-site preference; rewritten WebCrypto query (W11).
4. **R1 rules.** Key types, WebCrypto names, `ecdh-key-agreement`, `cipher-rsa` status and `rsa-private-key-operation`.
5. **R5 rules.** `jwe-key-management`.
6. **R3 rules.** Node post-quantum key types, WebCrypto post-quantum and hybrid names, `kem-operation`, `@noble/post-quantum`.
7. **R4.** npm formats, readers, `libraries-npm.toml` and its corpus.
8. **R2 rules.** One library per commit, with its not-imported negatives.
9. **Coverage tree and docs.** New uses in `ts-coverage`, golden regeneration, README, docs pages, `corpus/README.md`, changelog. Then the spec's Verification: `scripts/check.sh` and `torvon validate` on the golden CBOMs.

## Open questions

None. The questions raised by this plan were answered in the spec's Clarifications (2026-12-12).

## Complexity Tracking

No violations to justify.
