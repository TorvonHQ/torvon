# Quickstart: validate the JavaScript/TypeScript detection gaps

How to check that the feature works. Everything runs with `cargo`. Expected values are in [contracts/rules-js-ts.md](contracts/rules-js-ts.md) and [contracts/output.md](contracts/output.md).

Steps 1 and 2 run during development, after each delivery step of the plan. Steps 3 to 5 run once, after the last step.

## Prerequisites

- The workspace builds: `cargo build -p torvon-scan`.

## 1. Rule format (FR-001)

```sh
cargo test -p torvon-rules
```

Expect: every existing rule file still loads; the new loader tests refuse each condition in [contracts/rule-format.md](contracts/rule-format.md) (variant without values, status without track, track on a not-flagged rule, `imports` on a Java rule); the engine test `tests/queries_compile.rs` refuses a predicate on a quantified capture.

## 2. Rules against their corpus examples

```sh
cargo test -p torvon-detect
```

Expect: every positive example of every new or changed rule fires with the values in the contract; every negative example does not, including the "same call, library not imported" negatives.

## 3. Golden files

```sh
TORVON_BLESS=1 cargo test -p torvon-detect --test golden
TORVON_BLESS=1 cargo test -p torvon-scan --test report_golden
git diff --stat corpus/golden
```

Expect: changes only in TS/JS assets (primitive, track, status, `bom-ref`) and the coverage block. Review the diff by hand.

## 4. Acceptance

The spec's Verification section, run after every requirement is implemented. Tests follow the current model and cover the corrections only (research D-14).

```sh
scripts/check.sh
cargo run -p torvon-scan -- scan repo corpus/trees/ts-coverage --format json,cbom --out target/ts-coverage-report
cargo run -p torvon-scan -- validate target/ts-coverage-report/torvon.cbom.json
```

Expect: all tests pass, including the value assertions for each case named in R1 to R5 and the existing tests that hold the "must not regress" list; `manifests_npm.rs` finds 16 entries in a `package.json` declaring 16 listed packages; P03 matches the decision of research D-07; `validate` exits 0.

Spot checks in `target/ts-coverage-report/torvon.findings.json`:

- `generateKeyPairSync("x25519")`: `track` `A`, `status` `collectable-today`, `primitive` `key-agree`.
- `subtle.deriveBits({ name: "ECDH", public }, …)`: one finding, `webcrypto-key-quantum-vulnerable-*`.
- `generateKeyPairSync("ml-kem-768")`: `pqc` `post-quantum`, `track` `A`, `primitive` `kem`.
- The summary's `pqc.post_quantum` is above 0 and `coverage.no_post_quantum_detection` lists neither `ts` nor `js`.
- `libraries` has npm entries with the manifest path and the manifest's context.

## 5. Reviews

Run `rules-reviewer`, `architecture-reviewer`, `security-reviewer` and `claim-checker` on the change, as the constitution requires.
