# Implementation Plan: Scan Terraform

**Branch**: `feature/008-terraform` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Scope**: Terraform: User Story 1 and the functional requirements of the spec.

## Summary

`scan repo` parses `*.tf` and `*.tofu` with `tree-sitter-hcl` and reports the AWS and TLS
provider declarations of the spec. A tree-sitter query cannot express a default, a sibling
argument or "not determined", so Terraform rules use a new pattern kind, `declaration`, which
is data: the arguments to read, their defaults, and what each value means. A small evaluator in
`torvon-detect` applies it. The AWS listener policies are a data table generated from the AWS
documentation. The private key rule is an ordinary regex rule.

## Technical Context

**Language/Version**: Rust 2021, the toolchain of the workspace

**Primary Dependencies**: tree-sitter 0.27 (present), `tree-sitter-hcl` 1.1.0 (new, Apache-2.0)

**Storage**: N/A. Rules and tables are TOML embedded in the binary

**Testing**: `cargo test` per crate, corpus oracle, golden files, insta snapshots for help

**Target Platform**: Linux, macOS, Windows, as today

**Project Type**: command line tool

**Performance Goals**: SC-008, a tree with no `.tf` file takes at most 5% longer than before

**Constraints**: read-only, no network, no source text in any output, existing limits per file
(2 MiB, 5 s, 10,000 matches), and 512 KiB or 16 nested templates for a file to be parsed

**Scale/Scope**: repositories of thousands of `.tf` files; 7 declaration rules, 1 regex rule,
5 policy rules, 56 policy entries

No item is left as NEEDS CLARIFICATION. See [research.md](research.md).

## Constitution Check

| Principle | Result |
|---|---|
| I. Read-only, no secrets, no network | Pass. Algorithm and policy names written to outputs come from embedded tables, never from the source. The private key rule is redacted |
| II. Precision over recall | Pass. Anything not literal is `unresolved-value-terraform`; an unknown value or policy name is never taken as safe |
| III. Rules are data, with evidence | Pass. Declarations, values and policies are TOML; every rule has corpus examples |
| IV. Layered crates | Pass. No new crate and no new edge between crates |
| V. Tests first | Pass. Corpus and tests come before the evaluator |
| VI. Honest claims | Pass. Findings say what a file declares, never what is deployed |
| VII. Stable contract | Pass with a note. New language id, rule ids and property values are additions. An older `torvon validate` refuses a CBOM that lists `terraform` (research R8) |

**Amendment needed**: the constitution and `CLAUDE.md` list the detector languages. Both gain
Terraform in the same pull request (constitution 1.2.0 to 1.3.0).

Re-checked after Phase 1 design: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/008-terraform/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── rule-format.md
│   └── findings.md
├── checklists/requirements.md
└── tasks.md            # /speckit-tasks
```

### Source Code (repository root)

```text
crates/torvon-rules/
├── rules/terraform.toml                 # new: rules and mappings, no provider in ids
├── rules/terraform-aws.toml             # new: AWS declarations
├── rules/terraform-tls.toml             # new: tls provider declarations
├── rules/terraform-tls-policies-aws.toml  # new: AWS policy table
└── src/
    ├── rule_declaration.rs              # new: the `declaration` pattern, values, usage
    ├── declaration.rs                   # new: [[declaration]] entries
    └── tls_policy.rs                    # new: [[tls_policy]] entries
crates/torvon-detect/src/
├── language/                            # Terraform: extensions, grammar, comment helper
└── engine/terraform/                    # new
    ├── blocks.rs                        # tree to resources and attributes
    ├── value.rs                         # literal, local, default, unresolved
    ├── evaluate.rs                      # declaration rules to findings
    └── listener.rs                      # protocol and policy lookup
crates/torvon-cbom/src/contract/coverage.rs    # language id `terraform`
crates/torvon-vfs/src/directory/exclude_set.rs # `.terraform`
crates/torvon-report/src/model/groups.rs, sarif/rule_value.rs   # research R7
crates/torvon-scan/src/args/             # --lang terraform, help text
corpus/terraform/<rule-id>/              # positive and negative examples
```

**Structure Decision**: the existing crates and the existing `LanguageEngine`. Terraform is one
more language with a third kind of matcher. The evaluator names no provider, resource type,
argument or value: all of them come from the data files (FR-029).

**Documents updated in the same change** (FR-027): `docs/reference/limits.mdx`,
`detectors-and-rules.mdx`, `cbom-format.mdx`, the CLI reference, `README.md`,
`corpus/README.md`, the list of what is not measured, `CLAUDE.md`, the constitution, and
`specs/001-mintlify-docs/contracts/fact-sources.md`.

## Order of work

1. Language `terraform`: grammar, extensions, `--lang`, `.terraform` skipped. No finding yet.
2. The private key rule (regex), with corpus. First visible result on a `.tf` file.
3. Declaration format in `torvon-rules`, then blocks and values in `torvon-detect`.
4. KMS, ACM, private CA and `tls_private_key` rules.
5. Listener rules and the policy table.
6. Reports, documents, golden files and the SC-008 measurement.

## Risks

- **Policy table out of date**: a new policy name gives `unresolved-value-terraform`, never silence.
- **C scanner in the grammar**: a failed assertion would abort the process. Hostile input was
  probed without a failure (research R2); a mutation test goes into the test suite.

## Complexity Tracking

No violation to justify.
