# Torvon Scan

Rust command line tool that scans source repositories for cryptographic assets (RSA, ECDSA, hardcoded keys, legacy TLS configuration, post-quantum use) and writes a CycloneDX 1.6 CBOM extended with `torvon:` properties. The command is `torvon`. Licensed under Apache 2.0.

## Fixed decisions

- `scan repo` is read-only on the scanned repository, and no command sends telemetry. `scan repo`, `validate`, `rules` and `langs` make no network call. `scan endpoint` connects only to the targets given, and no crate except `torvon-net` may use the network.
- Findings, reports and errors never contain key, certificate or secret material.
- Detectors: Java, Go, C#, TypeScript, JavaScript, Terraform. Parsing is tree-sitter plus rules written as data in `crates/torvon-rules/rules/*.toml`.
- Exit codes: 0 clean, 1 findings at or above `--fail-on`, 2 tool error.
- Do not state regulatory requirements, deadlines, fines or quantum timelines in code, rules, reports or docs.

## Layout

Crates under `crates/`, lowest layer first:
`torvon-cbom`, `torvon-vfs` -> `torvon-rules` -> `torvon-detect`; `torvon-cbom` -> `torvon-endpoint` -> `torvon-net`; `torvon-report` and `torvon-scan` on top.

- `torvon-scan` only composes the others and holds the command line. No business logic there.
- Filesystem access lives only in `torvon-vfs`. Network access lives only in `torvon-net`.
- Core logic depends on traits (`FileSource`, `Detector`, `RuleSet`, `Reporter`), not on concrete types.
- `torvon-arch-tests` fails the build on a layering violation. A new crate must be added to its `ALLOWED` table on purpose.
- One responsibility per crate, module, file and function. If describing it needs "and", split it. No `utils`, `helpers`, `common`, `manager` or `v2` names.
- A rule needs at least one positive and one negative example in `corpus/`. What the rules do not measure is listed in `corpus/README.md`, and every report states it; a report read on a screen may name the main limits, count the rest and say where to read them.

## Public docs

The public documentation of Torvon Scan is the Mintlify site in `docs/` (navigation in `docs/docs.json`). Document user-facing behavior there; `README.md` stays a short introduction. Where each documented fact comes from is listed in `specs/001-mintlify-docs/contracts/fact-sources.md`.

## Quality gates

Run `scripts/check.sh` before a commit (`--fast` skips the full test suite). It runs:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `scripts/check-file-size.sh` (at most 400 lines per `.rs` file outside tests)

Clippy also enforces: functions of at most 50 lines, at most 5 parameters, cognitive complexity of at most 15, no `unwrap`, `expect` or `panic` outside tests. `unsafe` is forbidden. Justify any `#[allow]` in a one-line comment.

The full test suite is slow in debug builds. Run it crate by crate (`cargo test -p <crate>`) while developing.

Golden files: `TORVON_BLESS=1 cargo test -p torvon-detect --test it golden::` and `-p torvon-scan --test it report_golden::` rewrite them. Review the diff by hand. Help screens use insta snapshots.

## Commits and pull requests

- Never commit or push unless the user asks for it in that message. An earlier approval does not carry over to the next change.
- Never presume a commit or push was asked for: the message must say to commit, or to push, in words. Anything else is not a request. A request to commit is not a request to push.
- Branch names: `<type>/NNN-short-name`, with type `feature`, `bugfix`, `hotfix`, `docs` or `chore`, and `NNN` the spec number (left out when there is no spec). Details in `CONTRIBUTING.md`.
- Conventional Commits: `<type>(<scope>): <description>`. Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `revert`. Use `feat` and `fix` only for behavior a user of the tool can see.
- Scope is the crate name without the `torvon-` prefix (`cbom`, `vfs`, `rules`, `detect`, `report`, `scan`, `arch-tests`). Omit it when a change spans crates.
- Description: imperative, lowercase, no trailing period, 72 characters or fewer. The body explains why.
- Mark breaking changes (CBOM contract, exit codes, command names, flags) with `!` and a `BREAKING CHANGE:` footer. A change is breaking when it breaks an existing use; an addition, such as a new flag, is not.
- One change per commit. Stage files by name. Never skip hooks.
- Pull requests are squash merged and the title must follow the same format: it decides the next version (release-plz).
- Contributors accept `CLA.md` in their first pull request.
- Never put key material, secrets or regulatory claims in commit text.

## Releases

release-plz keeps one release pull request and one tag `vX.Y.Z` for the whole workspace. Merging it creates a draft release; the build workflow attaches the binaries and publishes it. Do not edit versions by hand.
