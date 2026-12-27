# Implementation Plan: Name and classify CBOM assets correctly

**Branch**: `bugfix/009-cbom-asset-accuracy` | **Date**: 2026-12-26 | **Spec**: [spec.md](spec.md)

## Summary

The scan already finds the uses; the CBOM names or classifies them wrongly. Seven changes, one pull request each, in the order of the spec: join a key size to its algorithm (R2), take primitive and mode from the name (R1), name C# RSA signatures (R5), merge equivalent names (R4), report parameter classes as material (R3), raise small keys to `critical` (R6), and name Bouncy Castle classes after their algorithm (R7). Decisions and reasons are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust (workspace toolchain), `unsafe` forbidden

**Primary Dependencies**: tree-sitter, `regex`, `serde_json`, `toml`. No new dependency.

**Storage**: N/A

**Testing**: `cargo test` per crate, corpus examples, golden files, insta snapshots; `scripts/check.sh` before a commit

**Target Platform**: the platforms of the current release

**Project Type**: command line tool, multi-crate workspace

**Performance Goals**: no new pass over the file beyond local walks from a matched node; the existing speed tests stay green

**Constraints**: offline, read-only, no secret material in output, deterministic output, 400 lines per file, 50 lines per function, 5 parameters

**Scale/Scope**: Java, C#, TypeScript and JavaScript rules; no Go rules exist, so Go is unaffected

## Constitution Check

| Principle | Result |
|---|---|
| I. Read-only, no secrets, network where named | Pass. Material assets carry only the kind; written names pass the same text guard (FR-016). |
| II. Precision over recall | Pass. A size is joined only on proof (FR-007, FR-008); RSA is inferred only from a literal padding (FR-025). |
| III. Rules are data, with evidence | Pass with a note: two policies are code (size join, C# signature composition) because they relate two nodes, which a rule cannot express. Precedent: `hybrid_kem.rs`. Names, asset kinds, primitives and bands stay data. |
| IV. Layered crates, one responsibility | Pass. No new crate, no new dependency edge. |
| V. Tests first | Pass. See [quickstart.md](quickstart.md). |
| VI. Honest claims | Pass. The text of FR-033 states no date or timeline. |
| VII. Stable contract | Pass. New field, property and asset value are additions; R2 to R7 are marked breaking. |

Re-checked after design: same result.

## Project Structure

### Documentation (this feature)

```text
specs/009-cbom-asset-accuracy/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── cbom-output.md
│   ├── bouncycastle-names.md
│   └── rule-format.md
└── tasks.md          # /speckit-tasks
```

### Source Code by delivery item

```text
R2  crates/torvon-detect/src/engine/
      key_binding.rs              new: which findings of a file share one key
      key_binding/java_generator.rs  new: proof for getInstance + initialize/init
      key_binding/same_call.rs    new: proof for JS, TS, C# single calls
      file_matcher.rs, query_run.rs  keep the finding node; call the binding
R1  crates/torvon-cbom/src/contract/mode.rs          new
    crates/torvon-cbom/src/mapping/{to_document,from_document,ordering}.rs
    crates/torvon-detect/src/engine/cipher_mode.rs   new: mode stated by a name
    crates/torvon-rules/rules/{java,js,ts,csharp,libraries-*}.toml  by_algorithm primitives
    crates/torvon-report/src/{model/findings.rs,findings_json/finding_value.rs}
R5  crates/torvon-detect/src/engine/rsa_signature.rs new
R4  crates/torvon-rules/rules/algorithm-names.toml   new data
    crates/torvon-rules/src/name_catalogue.rs        new: load and look up
    crates/torvon-cbom/src/contract/finding.rs, property_names.rs, mapping/*
    crates/torvon-detect/src/assembly/cbom_assembly.rs
R3  crates/torvon-cbom/src/contract/material.rs      new
    crates/torvon-cbom/src/mapping/crypto_properties.rs  new, moved out of to_document.rs
    crates/torvon-rules/src/{algorithm_variant,rule_fields,rule_consistency}.rs
R6  crates/torvon-rules/src/rule_consistency.rs, rules/*.toml
    crates/torvon-detect/src/engine/found.rs
R7  crates/torvon-rules/rules/algorithm-names.toml
    crates/torvon-detect/src/assembly/cbom_assembly.rs  mode from the canonical name
    crates/torvon-detect/src/engine/cipher_mode.rs      siv is other
```

Every item also updates `corpus/`, golden files and the pages in `docs/reference/`.

**Structure Decision**: keep the current crates. New behavior goes in new modules so that `file_matcher.rs` and `to_document.rs` only call them.

## Complexity Tracking

No violation to justify.
