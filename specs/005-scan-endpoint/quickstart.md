# Quickstart: validating the feature

Runnable checks that prove it works end to end. Contracts: [cli](contracts/cli.md), [CBOM](contracts/cbom-properties.md), [data](contracts/endpoint-data.md). Types: [data-model](data-model.md).

## Prerequisites

- Branch `feature/005-scan-endpoint`; amendment commit present (plan step 0).
- Build gate passed (plan step 1).
- All endpoints below are local test servers started by the tests. Never point these checks at a host you are not allowed to connect to.

## 1. Guards (before any feature code)

```sh
cargo test -p torvon-arch-tests
cargo deny check bans licenses
cargo test -p torvon-scan --test report_golden     # scan repo goldens unchanged (SC-005)
```

Expected: pass. Adding a `torvon_net` use to a repo-scan file makes the arch test fail (SC-006).

## 2. Taxonomy against local servers (US1, SC-001, SC-002)

```sh
cargo test -p torvon-net --test kx_groups
cargo test -p torvon-endpoint --test taxonomy
```

Expected, per server: hybrid group → `kx-hybrid-mlkem` info; classical-only → `kx-classical-only` high; pure ML-KEM → `kx-pure-mlkem` info with the note; a classical-only server never yields a hybrid result. Phase 2 adds draft, RSA key transport and legacy protocol servers.

## 3. Certificates (US2)

```sh
cargo test -p torvon-endpoint --test certificate_info
cargo test -p torvon-net --test chain
```

Expected: RSA-2048, ECDSA P-256 → `cert-classical-key` medium naming algorithm and size or curve; ML-DSA-44 → `cert-post-quantum-key` info; an untrusted chain is inventoried with `torvon:validation` = `invalid`, exit unchanged; no output contains the DER or PEM markers.

## 4. Terminator (US3)

```sh
cargo test -p torvon-endpoint --test terminator
```

Expected: each provider fixture names the provider and its evidence plus `torvon:origin-not-measured`; the negative fixtures and unknown servers give `unknown`.

## 5. Many targets and exit codes (US4)

```sh
cargo test -p torvon-scan --test scan_endpoint_cli
```

Covers: a targets file with a reachable, an unreachable and an invalid line (line number reported), `--fail-on high` exit 1, `--strict` exit 1 for the unreachable one, exit 0 without it, `--format sarif` exit 2, 10,001 targets exit 2 with no connection, and two runs producing identical output.

## 6. Large ClientHello (FR-027)

```sh
cargo test -p torvon-net --test large_client_hello
```

Expected: a listener that resets large ClientHellos yields `kx-large-client-hello` high, not "classical only"; an alert yields a refusal.

## 7. Progress (FR-028)

```sh
cargo test -p torvon-scan --test tty_progress
```

Expected: frame sequences, erasure before output, monotonic `i`, hidden under `CI`, `GITHUB_ACTIONS`, `-q`, `-v`, redirected stderr; standard output identical with and without the spinner.

## 8. Gates

```sh
scripts/check.sh --fast      # per step
scripts/check.sh             # before the pull request
scripts/check-docs.sh        # docs and README steps
```

Then the reviewers: `security-reviewer`, `architecture-reviewer`, `claim-checker`, `rules-reviewer`.
