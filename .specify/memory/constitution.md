# Torvon Scan Constitution

## Core Principles

### I. Read-only, no secrets in output, network only where named
`scan repo` never writes to the scanned repository, and no command sends telemetry. `scan repo`, `validate`, `rules` and `langs` never use the network. `scan endpoint` connects only to the targets the user names, and all network code lives in one crate, `torvon-net`. A dependency that touches the network is refused in every other crate. No finding, report or error contains key, certificate or secret material: it names the file and the line, or the endpoint, and the kind of object only.

### II. Precision over recall
A rule reports only what its match proves. A pattern that cannot tell a real use from a lookalike does not ship. What the rules do not measure is written down (`corpus/README.md`) and every report states it, so a clean result is never read as a proof of safety. A report meant to be read on a screen may name the main limits, provided it counts the rest and says where to read them.

### III. Rules are data, with evidence
Detection rules are TOML files, embedded in the binary and never read from the scanned target. Every rule has at least one positive and one negative example in `corpus/`, and the tests fail without them.

### IV. Layered crates, one responsibility
Dependencies run one way: `torvon-cbom`, `torvon-vfs` -> `torvon-rules` -> `torvon-detect`; `torvon-cbom` -> `torvon-endpoint` -> `torvon-net`; `torvon-report` and `torvon-scan` on top. Network access lives only in `torvon-net`. Core logic depends on traits, not on concrete types. `torvon-scan` only composes. Filesystem access lives only in `torvon-vfs`. `torvon-arch-tests` enforces this. If describing a crate, module, file or function needs "and", split it.

### V. Tests first, gates green
The test or fixture that states the behavior comes first. A change is done when `scripts/check.sh` passes: format, clippy with warnings denied, tests, and the 400-line file limit.

### VI. Honest claims
No regulatory requirement, deadline, fine or quantum timeline is stated in code, rules, reports or documents. A statement about what the tool does is true of the tool as released.

### VII. Stable contract
The CBOM follows CycloneDX 1.6, and the `torvon:` properties, exit codes, command names and flags are the public contract. A change that breaks an existing use of them is marked as breaking; an addition, such as a new flag or property, is not.

## Constraints

- Language: Rust, `unsafe` forbidden, no `unwrap`, `expect` or `panic` outside tests.
- Detectors: Java, Go, C#, TypeScript, JavaScript and Terraform, parsed with tree-sitter. Terraform was added with spec 008, because keys and TLS policies are declared there and not in application code.
- License: Apache 2.0. Contributions are accepted under `CLA.md`.
- Third-party catalogues (for example sonar-cryptography) are references and test oracles, never dependencies. Their attribution is kept in `corpus/ATTRIBUTION.md`.

## Workflow

- One feature per `specs/NNN-name/` folder: spec, plan, tasks. Read the spec before writing code; if none covers the task, write it first.
- One change per commit, in Conventional Commits form. Pull requests are squash merged.
- Before a commit, run the reviewers that apply: `security-reviewer`, `architecture-reviewer`, and `rules-reviewer` when rules or detectors change.

## Governance

This constitution and `CLAUDE.md` must agree. A change to a principle is made in a pull request that says why, and updates both files.

**Version**: 1.4.0 | **Ratified**: 2026-12-06 | **Last Amended**: 2026-12-27
