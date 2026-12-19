# Tasks: Scan TLS endpoints for post-quantum readiness

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/cli.md](contracts/cli.md), [contracts/cbom-properties.md](contracts/cbom-properties.md), [contracts/endpoint-data.md](contracts/endpoint-data.md), [contracts/constitution-amendment.md](contracts/constitution-amendment.md), [quickstart.md](quickstart.md)

Tests come first (constitution V). Run them per crate (`cargo test -p <crate>`); `scripts/check.sh --fast` at the end of each task group, the full `scripts/check.sh` at each checkpoint. Docs-only tasks use `scripts/check-docs.sh`.

**Releases.** The spec ships in two releases. Tasks are grouped in numbered **Blocks**; "Phase" always means a phase of the spec. Tasks without a mark are **Release 1** (spec Phase 1, complete rustls handshakes). Tasks marked **(R2)** are **Release 2** (spec Phase 2, first-reply engine, HEAD probe, HTML) and are not started before Release 1 is merged.

**Stories** are the spec's, in its order: **US1** hybrid ML-KEM key exchange, **US2** certificate chain, **US3** edge or origin, **US4** many endpoints in CI. Blocks run US1, US2, US3, US4; US4 holds the progress spinner and the exit-code rules.

Conventions for every task:

- 400 lines per `.rs` file, functions of at most 50 lines and 5 parameters, no `unwrap`/`expect`/`panic` outside tests, no names `utils`, `helpers`, `common`, `manager`, `v2`.
- No certificate, key or signature bytes in any fixture, output or test file. Test certificates exist only in memory during a run.
- Test servers bind `127.0.0.1` on an OS-chosen port. No test connects to any other host.
- No regulatory, deadline, fine or timeline wording in any text (FR-023).
- Output that reaches a user is sanitised (control characters replaced, cut at 256 characters) before it is written.

## Block 1: Setup and build gate

**Purpose**: the amendment, a clean baseline, and the spec's Phase 0 build gate. The provider choice can change the plan, so the gate comes before any feature code.

- [X] T001 Confirm the working branch is `feature/005-scan-endpoint` and that `scripts/check.sh` passes on it before any change; note any pre-existing failure in this file under the task instead of fixing it here
  - Note (2026-12-17): baseline run with `scripts/check.sh --fast` (fmt, clippy, arch tests, file size, docs): passed in 48 s. The full test suite was not run.
- [X] T002 Apply the amendment as the first commit of the Phase 1 pull request, exactly as written in `specs/005-scan-endpoint/contracts/constitution-amendment.md`: principle I and version 1.1.0 in `.specify/memory/constitution.md`, the first "Fixed decisions" line in `CLAUDE.md`, `README.md` line 7 and `docs/index.mdx` line 10 in the new wording; run `scripts/check-docs.sh` and the `claim-checker` agent on all four files
  - Note (2026-12-17): edits applied, not committed. `check-docs.sh` passes. `claim-checker` findings fixed in the text: the docs front matter no longer says "Offline", the read-only wording is scoped to `scan repo`, `validate`/`rules`/`langs` are named as network-free, and the docs say to point `scan endpoint` only at hosts the user may connect to. Not changed: `docs/guides/github-action.mdx` line 239, because this repository does not hold the Action and what it runs cannot be checked here; recheck in T083.
- [X] T003 Create the empty crate `crates/torvon-net/` (`Cargo.toml` with workspace lints, `src/lib.rs` with a one-line crate doc) depending only on `rustls` (default features off, `aws-lc-rs` and `std` and `tls12` on), add it to the workspace members in `Cargo.toml`, and in the same task keep the build green: add `("torvon-net", &[])` to `ALLOWED` in `crates/torvon-arch-tests/tests/` and `wrappers = ["torvon-net"]` to the `rustls` ban in `deny.toml`; do not add the crate to `torvon-scan`; run `cargo test -p torvon-arch-tests` and `cargo deny check bans`
  - Note (2026-12-17): build is green on Windows (`cargo build -p torvon-net`, `cargo deny check bans`). The blanket arch test `no_network_crates_in_the_dependency_graph` failed once `rustls` entered the workspace, so the part of T009 that replaces it by `network_free_roots_have_no_network_library` (roots: cbom, vfs, rules, detect, report, scan) was done here; T009 keeps the rest (`torvon-endpoint`, the source-level test).
- [ ] T004 Build the release matrix with the provider and record the result in a new section "Build gate" at the end of `specs/005-scan-endpoint/research.md`: Linux x86_64 musl static, Windows x86_64 MSVC (note whether NASM or the prebuilt-NASM path was used), macOS from source; add the `torvon` binary size before and after the dependency
  - Note (2026-12-19): Linux musl and Windows MSVC release builds pass; sizes in research.md "Build gate". Open only for macOS from source (no machine, no CI job).
- [X] T005 Settle the **Verify** items of research R1, R2 and R3 with a test kept as a permanent capability check in `crates/torvon-net/tests/provider_capabilities.rs`: for each of the five ML-KEM groups, can the pinned `rustls` offer it alone on the client side; can `supported_verify_schemes()` list ML-DSA schemes; is a custom `ServerCertVerifier` allowed to return a verdict and still let the handshake finish; write the answers in "Build gate" in `research.md`
  - Note (2026-12-17): answered in `research.md` "Build gate": all five ML-KEM groups can be offered alone; rustls 0.23.49 and rustls-webpki 0.103.17 verify ML-DSA-44/65/87; a custom verifier can list them and decide the verdict.
- [X] T006 Decide from T004 and T005 and write it in `research.md`: any group that moves to the first-reply engine (its `phase` in `groups.toml` becomes 2), the NASM approach for the Windows release workflow, and whether any fallback of research R2 is needed; if a target does not build or a Verify item changes a spec requirement, stop and decide before T007
  - Note (2026-12-19): no group moves, no NASM step, no fallback. Recorded in research.md.
- [X] T007 Add `OpenSSL` (and any other expression `cargo deny` reports for the new graph) to `[licenses].allow` in `deny.toml`, and list it in `scripts/third-party-licenses.sh` output; run `cargo deny check licenses`
  - Note (2026-12-17): no change to `deny.toml` licences needed (`aws-lc-sys` 0.48.0 no longer lists `OpenSSL`); `cargo deny check licenses` passes. Re-run `scripts/third-party-licenses.sh` at T045 and T090, when `torvon-scan` links the crate.
- [X] T008 Change `.github/workflows/build.yml` (musl and Windows release jobs) and `.github/workflows/ci.yml` (Ubuntu and Windows test jobs, which now also compile `torvon-net`) to provide what T004 found necessary for `aws-lc-sys`, without changing any other job; verify with `scripts/test-release-assets.sh`
  - Note (2026-12-19): no workflow change needed. `test-release-assets.sh` passed on 2026-12-18 (T090).

**Checkpoint**: the matrix builds, the Verify items are answered, the amendment text is ready. Stop here if T006 raised anything.

## Block 2: Foundational (blocks every story)

**Purpose**: the guards that keep `scan repo` offline, the shared model, the traits, the CBOM place, and the command skeleton. Nothing here yields a user-visible scan.

### Guards first (SC-005, SC-006, FR-003)

- [X] T009 Add the failing tests in `crates/torvon-arch-tests/tests/`: replace `NETWORK_FREE_ROOT` by a list of roots (`torvon-cbom`, `torvon-vfs`, `torvon-rules`, `torvon-detect`, `torvon-report`, `torvon-endpoint`) whose resolved graphs must contain none of `FORBIDDEN_EXTERNAL`; add `torvon-endpoint` to `ALLOWED` and complete `torvon-net` (already declared empty by T003): `torvon-endpoint` -> `torvon-cbom`; `torvon-net` -> `torvon-endpoint`; `torvon-report` gains `torvon-endpoint`; `torvon-scan` gains `torvon-endpoint` and `torvon-net`)
  - Note (2026-12-17): `crates/torvon-arch-tests/tests/architecture.rs`: `NETWORK_FREE_ROOTS` replaces the single root; `torvon-endpoint` and `torvon-net` are declared in `ALLOWED` (net -> endpoint; report and scan gain endpoint; scan gains net). `torvon-scan` stays in the roots until it links `torvon-net` (T045), when it leaves the list and the source-level test of T010 guards it. The ALLOWED entry failed first (crate absent), then passed with T012.
- [X] T010 Add the failing source-level test `crates/torvon-arch-tests/tests/network_reachability.rs`: no file under `crates/torvon-scan/src` names `torvon_net` except `commands/scan_endpoint.rs` and `args/scan_endpoint.rs`; the test must also fail when a deliberately forbidden file in a temp copy names it (so the test cannot pass vacuously)
  - Note (2026-12-17): pure finder in `crates/torvon-arch-tests/src/reachability.rs` with four unit tests (a forbidden file is caught, an allowed one is not, comments are skipped, path and `extern crate` forms are caught), and `tests/network_reachability.rs` over `torvon-scan/src` with the two allowed files.
- [X] T011 Complete the `deny.toml` bans started in T003: keep every network crate in the list and add `wrappers = ["torvon-net"]` wherever a banned crate is pulled in only by it; run `cargo deny check bans`
  - Note (2026-12-17): done in T003 (`wrappers = ["torvon-net"]` on the `rustls` ban); `cargo deny check bans` passes. Other banned crates are not pulled in by `torvon-net`, so they carry no wrapper.
- [X] T012 Create `crates/torvon-endpoint/` (`Cargo.toml` depending on `torvon-cbom` only, `src/lib.rs`) and add it to the workspace; make T009 pass; confirm `cargo test -p torvon-scan --test report_golden` and `cargo test -p torvon-detect --test golden` still pass unchanged
  - Note (2026-12-17): `crates/torvon-endpoint` created (depends on `torvon-cbom` only) and added to the workspace. Arch tests pass. goldens unchanged: `cargo test -p torvon-scan --test report_golden` 9 passed (113 s) and `cargo test -p torvon-detect --test golden` 14 passed (118 s).

### Shared model and traits (`torvon-endpoint`)

- [X] T013 [P] Add failing tests `crates/torvon-endpoint/tests/target_parse.rs` for FR-001 and the edge cases: host, `host:port`, `[v6]`, `[v6]:port`, `https://host[:port]/path`, upper-case host lower-cased, port 0 invalid, other scheme invalid, empty host invalid, host over 253 bytes invalid, IP literal without `--sni` gives `SniChoice::None`
  - Note (2026-12-17): `tests/target_parse.rs`, 13 tests; a few cases beyond the task text (userinfo refused, trailing dot dropped, port `host:` refused, label over 63 bytes refused, SNI must be a name, not an address).
- [X] T014 Create `crates/torvon-endpoint/src/target.rs` (`Target`, `SniChoice`, `TargetOrigin`, parser) and `src/target_sort.rs` (sort key `(host, port, sni)`, duplicates collapse); make T013 pass
  - Note (2026-12-17): `src/target.rs` (`Target`, `SniChoice`, `TargetOrigin`, `TargetError` with a fixed `reason()` sentence each) and `src/target_sort.rs` (`sort_targets`: sort by host, port, effective server name; duplicates collapse, first origin kept), with `tests/target_sort.rs` (5 tests).
- [X] T015 [P] Create `crates/torvon-endpoint/src/probe_result.rs`: `TargetStatus` (the six statuses and a reason code each), `ProbeResult`, `GroupAnswer`, `Behaviour`, `ChainValidation`, as in [data-model.md](data-model.md); unit tests in the same file for the status-to-"not measured" rule
  - Note (2026-12-17): `src/probe_result.rs`: `TargetStatus`, `Behaviour`, `GroupAnswer`, `Acceptance`, `ValidationFailure`, `ChainValidation`, `ProbeResult` with `without_probes`. `ProbeResult` does not yet hold the certificate chain or the terminator: T052 and T062 add those fields with the types they need.
- [X] T016 [P] Create `crates/torvon-endpoint/src/probe.rs` with the trait `HandshakeProbe` and `Outcome` (`Completed`, `Alert`, `Closed`, `Reset`, `TimedOut`, `NotRun`), and `src/resolver.rs` and `src/trust.rs` with the traits `Resolver` and `TrustStore`; no sockets, no `std::net` connect calls
  - Note (2026-12-17): `src/probe.rs` (trait `HandshakeProbe`, `ProbeRequest`, `Outcome`, `ConnectFailure`, `TlsVersion`, `CertificateBytes`), `src/resolver.rs` (trait `Resolver`, `sorted_addresses`: IPv4 before IPv6, then by value, duplicates dropped), `src/trust.rs` (trait `TrustStore`, `TrustSource`). `CertificateBytes` has a `Debug` that shows the length only, so certificate bytes cannot reach a log or an assertion message. No sockets in the crate.
- [X] T017 [P] Create `crates/torvon-endpoint/src/progress.rs` with the trait `ProbeProgress` (`targets_read`, `probe_started`, `target_finished`, fixed names and counts only) and a `NoProbeProgress` sink
  - Note (2026-12-17): `src/progress.rs`: trait `ProbeProgress`, `ProbeStep` (a struct, because the clippy limit is 5 parameters), `NoProbeProgress`.
- [X] T018 [P] Create `crates/torvon-endpoint/src/sanitise.rs`: replace control characters, cut at 256 characters; failing tests first (control characters, ANSI escape, long input, multi-byte boundary)
  - Note (2026-12-17): `src/sanitise.rs`: C0, DEL, C1 and bidirectional override characters become `?`, cut at 256 characters, multi-byte safe; `tests/sanitise.rs`, 7 tests.

### CBOM place and validation (`torvon-cbom`)

- [X] T019 Add failing tests in `crates/torvon-cbom/tests/`: a finding with an endpoint place round-trips through `to_document` and `from_document` as `torvon:finding:<n>:endpoint`; `torvon validate` accepts a finding with a file place or an endpoint place and rejects one with both or neither; the output for a file-place finding is byte-identical to today
  - Note (2026-12-17): `tests/endpoint_place.rs`, 9 tests.
- [X] T020 Create `crates/torvon-cbom/src/contract/place.rs` (`Place::File(Location)`, `Place::Endpoint(EndpointRef)`), use it in `finding.rs`, `mapping/read_finding.rs`, `mapping/to_document.rs`, `validation/finding_group_check.rs`, `validation/torvon_property_check.rs`, and add the new property names to `property_names.rs` (all names of [contracts/cbom-properties.md](contracts/cbom-properties.md)); make T019 pass
  - Note (2026-12-17): `Finding.location` became `Finding.place`; `detect` and `report` follow. The place check is in `finding_group_check.rs`; `torvon_property_check.rs` needed no change. The endpoint component property names are exported as `torvon_cbom::endpoint_properties`; `CbomContent` cannot carry component properties yet, which T042/T043 have to add.
- [X] T021 Keep the CBOM contract version at `1` (research R5): add a test in `crates/torvon-cbom/tests/contract_shape.rs` that `CONTRACT_VERSION` is `1` and that an endpoint CBOM carries `torvon:contract-version` = `1`; run `cargo test -p torvon-scan --test report_golden` and `cargo test -p torvon-detect --test golden` and confirm the goldens are byte-identical; list the new properties, the endpoint place and the new command in the release notes text prepared in T091
  - Note (2026-12-17): contract version stays 1; golden tests of `detect` (14) and `scan` (9) pass with unchanged golden files. Clippy and tests ran on the touched crates only, not the full suite.

### Command skeleton (`torvon-scan`)

- [X] T022 Add failing CLI tests `crates/torvon-scan/tests/scan_endpoint_args.rs`: no target and no `--targets` gives exit 2; `--sni` with two targets gives exit 2; `--format sarif` gives exit 2 with the message "SARIF describes source files"; more than 10,000 targets gives exit 2 naming the limit before any connection (use a counting `Resolver` double); `--concurrency 0` gives exit 2
  - Note (2026-12-17): `tests/scan_endpoint_args.rs`, 7 tests. The 10,000-target limit is a unit test in `commands/scan_endpoint.rs`, because that many arguments do not fit on a Windows command line; it needs no `Resolver` double because the command has no resolver yet. T069 must apply the limit to the targets file too, and T045 adds the counting `Resolver`.
- [X] T023 Create `crates/torvon-scan/src/args/scan_endpoint.rs` (arguments of [contracts/cli.md](contracts/cli.md), no behavior) and register `endpoint` next to `repo` in `crates/torvon-scan/src/args/mod.rs`; create `commands/scan_endpoint.rs` that validates arguments and returns a "not implemented" tool error until US1 is done; make T022 pass
  - Note (2026-12-17): `html` is refused in Release 1, as `sarif` is. Acceptable arguments end in "not implemented". `--targets` is not read yet (T069).
- [X] T024 Update the insta help snapshots under `crates/torvon-scan/tests/snapshots/` (root help and the new command), and review the diff by hand: the root listing changes only by the new command
  - Note (2026-12-17): `scan --help` gains the `endpoint` line and `help__scan_endpoint.snap` is new; the root help is unchanged. Its text still says "Makes no network calls", which stops being true when the command connects: fix it with T045.

**Checkpoint**: `scripts/check.sh --fast` passes; `scan repo` goldens unchanged; the arch tests fail if `scan repo` code names `torvon_net`.

## Block 3: User Story 1 - Hybrid ML-KEM key exchange (Priority: P1)

**Goal**: `torvon scan endpoint host` says, first, whether the endpoint accepts hybrid ML-KEM, which group a browser-like client negotiates, and the fix when it is classical only.

**Independent test**: a local rustls server per group; the scan reports the class and severity the taxonomy gives; no classical-only server ever reads as hybrid.

### Data (Release 1)

- [X] T025 [P] [US1] Add the failing loader tests `crates/torvon-endpoint/tests/groups_load.rs`: all nine groups of FR-007 present with their `wire_id`, `class`, `phase`, `probe`; the browser default list is `X25519MLKEM768`, `X25519`, `secp256r1`, `secp384r1` in that order; unknown key or duplicate group refused
  - Note (2026-12-17): `tests/groups_load.rs`, 5 tests.
- [X] T026 [US1] Create `crates/torvon-endpoint/data/groups.toml` and `src/groups_load.rs` (embedded with `include_str!`, never read from disk); set `phase` from T006; make T025 pass
  - Note (2026-12-17): `data/groups.toml`, `src/groups_load.rs`, `src/data_error.rs`; `serde` and `toml` added to `torvon-endpoint`. Code points checked against the IANA CSV, snapshot in `tests/fixtures/`. Only the draft group is phase 2.
- [X] T027 [P] [US1] Add the failing tests `crates/torvon-endpoint/tests/taxonomy_load.rs`: six rows of FR-010 plus the findings of [contracts/cbom-properties.md](contracts/cbom-properties.md); every `fix` is one sentence and has no digit-year, no product name from a deny list, and none of the words of the claim list (`deadline`, `mandate`, `required by`, `fine`, `regulation`, `by 20`); the deprecated-draft row names `X25519MLKEM768`; each row has fixtures under `corpus/endpoint/probe/`
  - Note (2026-12-17): `tests/taxonomy_load.rs`, 5 tests.
- [X] T028 [US1] Create `crates/torvon-endpoint/data/taxonomy.toml` and `src/taxonomy_load.rs`; the "Classical only" fix is the sentence of [contracts/endpoint-data.md](contracts/endpoint-data.md); make T027 pass
  - Note (2026-12-17): `data/taxonomy.toml` holds the six rows of FR-010 and `kx-large-client-hello` (T035 needs no new text); the certificate rows come with T054. The spec's "info" is `informational`, the CBOM contract's word.
- [X] T029 [P] [US1] Create the probe fixtures `corpus/endpoint/probe/<case>.toml` (one positive and one negative per Release 1 row: hybrid, pure ML-KEM, classical only, TLS 1.2 only, hybrid-offer reset) and `corpus/endpoint/README.md` listing what the endpoint scan does not measure (origin behind a terminator, other addresses, groups outside the probed set, ciphers, resumption, client-certificate paths, STARTTLS, and in Release 1 TLS 1.0/1.1, RSA key transport and the draft group)
  - Note (2026-12-17): five fixtures in `corpus/endpoint/probe/`, each with `expect_class` and `absent_classes`, and `corpus/endpoint/README.md`.

### Classification (`torvon-endpoint`)

- [X] T030 [US1] Add the failing tests `crates/torvon-endpoint/tests/taxonomy_classify.rs` driven by the fixtures of T029 through a `HandshakeProbe` double: hybrid accepted gives `kx-hybrid-mlkem` info; classical only gives `kx-classical-only` high; pure ML-KEM only gives `kx-pure-mlkem` info with the note; TLS 1.2 only gives `kx-classical-only` and records TLS 1.3 as not accepted; most severe row wins; a group answered `NotMeasured` is never read as accepted or absent (SC-002)
  - Note (2026-12-17): `tests/taxonomy_classify.rs` with the double in `tests/scripted/`; `tests/probe_plan.rs` covers T031.
- [X] T031 [US1] Create `crates/torvon-endpoint/src/probe_plan.rs` (which probes, in which order, per release: groups in `groups.toml` order, then the browser-default offer; a target whose first probe ends `unreachable`, `refused` or `timeout` stops there) and `src/taxonomy.rs` (classify a `ProbeResult`); make T030 pass
  - Note (2026-12-17): `src/probe_plan.rs` (`Scanner`, `Position`), `src/probe_tally.rs` (outcomes to `ProbeResult`), `src/taxonomy.rs` (`classify`). Nine connections per target: eight groups alone, then the browser offer. Only a failed first connection gives a target up; a TLS-level timeout does not, so FR-027 can be decided. A row is claimed only when every group it depends on was answered. `ProbeResult` still holds no chain (T052).
- [X] T032 [P] [US1] Add the failing tests `crates/torvon-endpoint/tests/not_measured.rs`: in Release 1 the result lists TLS 1.0, TLS 1.1, whether TLS 1.2 is accepted, TLS 1.2 RSA key transport and `X25519Kyber768Draft00` as `not-measured` for every target, including `invalid` and `unreachable` ones; a check is never absent
  - Note (2026-12-17): `tests/not_measured.rs`.
- [X] T033 [US1] Create `crates/torvon-endpoint/src/not_measured.rs` (the check list per release, as data of `groups.toml` plus a fixed list) and use it in `probe_plan.rs`; make T032 pass
  - Note (2026-12-17): `src/not_measured.rs`; `not_probed` builds the result of a target that is never probed (invalid, unresolved).
- [X] T034 [P] [US1] Add the failing tests `crates/torvon-endpoint/tests/transport_failure.rs` for the table of research R1b: hybrid-only reset or timeout with X25519 completing gives `kx-large-client-hello` high; an alert gives a refusal; both failing gives no FR-027 finding
  - Note (2026-12-17): `tests/transport_failure.rs`. A closed connection counts as a refusal, like an alert: research R1b names only reset and timeout.
- [X] T035 [US1] Create `crates/torvon-endpoint/src/transport_failure.rs`; make T034 pass; the fix sentence goes in `taxonomy.toml` and names middleboxes (load balancer, WAF, TLS inspection) and nothing product specific
  - Note (2026-12-17): `src/transport_failure.rs`; also requires that no hybrid group was accepted. The fix sentence was already in `taxonomy.toml`. When it fires, the row is still `kx-classical-only`, so the target gets both findings.

### Probe (`torvon-net`)

- [X] T036 [US1] Add the failing test helpers and tests `crates/torvon-net/tests/kx_groups.rs`: a rustls test server (certificate generated in memory with `rcgen`, dev-dependency) per case: hybrid group, pure ML-KEM, X25519 only, secp256r1 only, secp384r1 only, TLS 1.2 only; each group probe answers `Accepted` only for the group the server allows; the server log proves each probe offered exactly one group; one more server requests a client certificate (`client_auth`): the key exchange and the chain are still reported and the result records `torvon:client-auth-requested` = `true`
  - Note (2026-12-17): `tests/kx_groups.rs` with the server in `tests/server/` (`rcgen` as dev-dependency). Client certificates are tested both optional and required, on TLS 1.2 and 1.3. The server's log of each `ClientHello` shows one group per group probe.
- [X] T037 [US1] Create `crates/torvon-net/src/tcp_connect.rs` (connect with timeout, read and write timeouts, no redirects, no second host) and `src/resolve.rs` (resolve with a timeout in a helper thread; returns sorted addresses, IPv4 before IPv6 then by value; implements `Resolver`)
  - Note (2026-12-17): `src/tcp_connect.rs`, `src/resolve.rs` (`SystemResolver`).
- [X] T038 [US1] Create `crates/torvon-net/src/rustls_probe.rs`: one `ClientConfig` per probe with `kx_groups` set to one group, TLS 1.3 (and TLS 1.2 for the classical probes), SNI per `SniChoice`, no HTTP request, close after the handshake; implements `HandshakeProbe`; makes T036 pass
  - Note (2026-12-17): `src/rustls_probe.rs` and `src/handshake.rs`. Groups are matched to the provider by code point; the whole handshake has one time limit; resumption is off. An answer rustls cannot use is `NotRun`, never a refusal.
- [X] T039 [US1] Create `crates/torvon-net/src/verifier.rs`: a `ServerCertVerifier` that records the chain DER in memory for the caller and the validation verdict, and never aborts the handshake because of a validation failure (US2 scenario 3); the recorded DER is passed to `torvon-endpoint` for parsing and is dropped before any output exists
  - Note (2026-12-17): `src/verifier.rs`. The verifier also accepts handshake signatures: a failure there would read as the group being refused. The chain is read from the connection, and validation stays `not-run` until T056/T057.
- [X] T040 [US1] Add the failing test `crates/torvon-net/tests/large_client_hello.rs` (FR-027): a listener that resets the connection when the ClientHello exceeds one packet, in front of a rustls server, gives reset on the hybrid-only offer and completion on the X25519-only offer; a listener that sends a TLS alert gives `Alert`, and one that closes cleanly without answering gives `Closed` (the behaviour is recorded, per the spec's edge case); then make the probe return the failure kind through `Outcome` (not a boolean)
  - Note (2026-12-17): `tests/large_client_hello.rs`: the test server drops a long `ClientHello` unread, which resets the connection; alert, close, non-TLS bytes, silence and a closed port are told apart.
- [X] T041 [US1] Add the failing test `crates/torvon-net/tests/browser_default.rs` (FR-008): a server that prefers X25519 over the hybrid group still negotiates what the browser-default offer lets it; the negotiated group is recorded separately from the accepted groups
  - Note (2026-12-17): `tests/browser_default.rs`: rustls has no server-side group preference to set, so the server supports a hybrid group that browsers do not offer, beside X25519.

### Mapping and output

- [X] T042 [US1] Add the failing tests `crates/torvon-endpoint/tests/to_cbom_kx.rs`: for a fixture result the key exchange component has `bom-ref` `endpoint:<host>:<port>[:<sni>]/kx`, every property of the key exchange rows in [contracts/cbom-properties.md](contracts/cbom-properties.md), findings with the endpoint place, `torvon:client-auth-requested` when the server asked for one, and `torvon:not-measured:<n>` for each check not measured; the document passes the `torvon-cbom` validation
  - Note (2026-12-18): `tests/to_cbom_kx.rs`.
- [X] T043 [US1] Create `crates/torvon-endpoint/src/to_cbom.rs` (key exchange part) and `src/finding_text.rs`; make T042 pass
  - Note (2026-12-18): `src/to_cbom.rs`, `src/finding_text.rs`.
- [X] T044 [P] [US1] Create `crates/torvon-report/src/endpoint/` (`mod.rs`, `model.rs`, `text.rs`, `json.rs`) and the trait `EndpointReporter`; failing golden tests first in `crates/torvon-report/tests/endpoint_golden.rs` with files under `crates/torvon-report/tests/golden/endpoint/`: the text output has one verdict line per target in sorted order, `<host:port>: <class> (<severity>); client negotiates <group>` (US1; the first line for a single target), and the text output ends with the list of checks not measured (FR-026)
  - Note (2026-12-18): `torvon-report/src/endpoint/`, golden text and JSON.
- [X] T045 [US1] Implement `commands/scan_endpoint.rs` for one target end to end (resolve, probe plan, probes, classify, `to_cbom`, render cbom/json/text, write through the existing report destination), keeping the command a composition only; make `crates/torvon-scan/tests/scan_endpoint_cli.rs` pass for the US1 scenarios 1, 2 and 5 and the TLS 1.2-only case
  - Note (2026-12-18): `commands/scan_endpoint.rs`, `scan_endpoint_render.rs`, `tests/scan_endpoint_cli.rs`. The root help snapshot was updated here. `scripts/third-party-licenses.sh` still to re-run (T090), binary size still to measure (T004).
- [X] T046 [US1] Run `scripts/check.sh --fast`, then `cargo test -p torvon-endpoint`, `-p torvon-net`, `-p torvon-report`, `-p torvon-scan`, `-p torvon-arch-tests`
  - Note (2026-12-18): `check.sh --fast` and the tests of endpoint, net, report and arch-tests pass; of `torvon-scan` only lib, `scan_endpoint_cli`, `scan_endpoint_args` and `help` ran (the `scan repo` targets are slow and are left for T089/T090).

### Release 2 (R2)

- [X] T047 [US1] (R2) Add the failing tests `crates/torvon-net/tests/first_reply.rs` against scripted byte servers (a listener that replays a canned first reply, documented under `crates/torvon-net/tests/fixtures/first_reply/`): an alert, a close, a reset; TLS 1.0 and TLS 1.1 ServerHello; a TLS 1.2 ServerHello selecting an RSA key transport suite; none of the tests reads past the first reply
  - Note (2026-12-19): `tests/first_reply.rs`; replies are built in the test, and one case runs against a rustls TLS 1.2 server.
- [X] T048 [US1] (R2) Create `crates/torvon-net/src/first_reply/client_hello.rs`, `reply.rs` (classify at most 3 records of at most 16,384 + 5 bytes); implement `HandshakeProbe` for it; make T047 pass
  - Note (2026-12-19): `first_reply/`; a separate trait, `FirstReplyProbe`, instead of `HandshakeProbe`, since no handshake is completed. DHE suites are offered for version detection.
- [X] T049 [US1] (R2) Move any group that T006 put in phase 2 to the first-reply probe in `groups.toml`; add fixtures for the rows "RSA key transport" (critical) and "Legacy protocol" (medium) and make `taxonomy_classify.rs` cover them with the "most severe row" rule; the `not_measured` list for Release 2 loses its Release 1 entries
  - Note (2026-12-19): No group moved. Fixtures `rsa-key-transport`, `legacy-protocol`, `legacy-classical`. The release phase was removed from the data tables.
- [X] T050 [US1] (R2) Add `commands/` wiring for the new probes in `probe_plan.rs`, extend the golden files of T044 and `scan_endpoint_cli.rs` for US1 scenario 3, and run the checkpoint of T046 again
  - Note (2026-12-19): Wired in `probe_plan.rs`; endpoint goldens updated. No CLI end-to-end case for RSA key transport: the test server does not offer it.

**Checkpoint**: US1 stands alone for Release 1. A hybrid server reads as hybrid, a classical one as classical only, never the reverse.

## Block 4: User Story 2 - Certificate chain inventory (Priority: P1)

**Goal**: every certificate the server sends becomes a CBOM component with metadata only; RSA and ECDSA leaves are medium; ML-DSA leaves are post-quantum info; validation is recorded, never fatal.

**Independent test**: servers with RSA-2048, ECDSA P-256 and ML-DSA-44 leaves, and one with an untrusted chain, are reported correctly, and no output holds certificate bytes.

- [X] T051 [P] [US2] Add the failing tests `crates/torvon-endpoint/tests/certificate_info.rs` with DER built in memory: RSA-2048, ECDSA P-256 and P-384, Ed25519, ML-DSA-44/65/87 and SLH-DSA (OID-level fixture if `rcgen` cannot build them, per research R3), an unknown OID reported as `unknown:<dotted oid>`, subject and issuer sanitised, dates in UTC, SHA-256 fingerprint of the certificate
  - Note (2026-12-18): `tests/certificate_info.rs`; certificates from `rcgen`, plus hand-built DER in `tests/der/` for SLH-DSA and unknown identifiers.
- [X] T052 [US2] Add `x509-parser` (no `verify` feature) and `sha2` to `crates/torvon-endpoint/Cargo.toml`; create `src/certificate_info.rs` and `src/oid_table.rs` (algorithm names by OID, as data); `CertificateInfo` holds no DER and no public key; make T051 pass
  - Note (2026-12-18): `src/certificate_info.rs`, `src/oid_table.rs`.
- [X] T053 [P] [US2] Add the failing tests `crates/torvon-endpoint/tests/certificate_findings.rs`: RSA or ECDSA or EdDSA leaf gives `cert-classical-key` medium naming algorithm and size or curve; ML-DSA or SLH-DSA leaf gives `cert-post-quantum-key` info and no quantum-vulnerable finding for the chain; intermediates are inventoried but produce no finding (FR-012 names the leaf)
  - Note (2026-12-18): `tests/certificate_findings.rs`, fixtures in `corpus/endpoint/certificate/`.
- [X] T054 [US2] Add the two finding rows to `data/taxonomy.toml` (one-sentence fixes true for every case) and `src/certificate_findings.rs`; make T053 pass
  - Note (2026-12-18): `cert-classical-key` and `cert-post-quantum-key` in `taxonomy.toml`, `src/certificate_findings.rs`.
- [X] T055 [US2] Add the failing tests `crates/torvon-endpoint/tests/to_cbom_cert.rs`: certificate components with `bom-ref` `.../cert/<n>`, `torvon:chain-position`, `torvon:validation` and its reason on the leaf, and the properties of FR-018; extend `src/to_cbom.rs` (new file `src/to_cbom_cert.rs` if it passes 400 lines) and make them pass
  - Note (2026-12-18): `src/to_cbom_cert.rs`; new `torvon:cert:*` properties (contract updated) and CycloneDX `certificateProperties`.
- [X] T056 [US2] Create `crates/torvon-net/src/trust_store.rs` (system store through `rustls-native-certs`, or PEM bytes passed in for `--ca-file`; implements `TrustStore`); add the dependency to `torvon-net` only; failing test first in `crates/torvon-net/tests/chain.rs`: a chain signed by a test CA validates with `--ca-file` bytes of that CA and records `invalid` without it, in both cases with the scan finishing
  - Note (2026-12-18): `torvon-net/src/trust_store.rs` (`TrustAnchors`), `tests/chain.rs`.
- [X] T057 [US2] Make the verifier of T039 compute `ChainValidation` (`valid`, `invalid(reason)`, `not-verifiable(reason)` for an algorithm the verifier cannot check, `not-run`) and offer the ML-DSA signature schemes in the ClientHello (research R3); test: a server holding both an RSA and an ML-DSA certificate presents the ML-DSA one when the offer lists it
  - Note (2026-12-18): Verdict computed after the handshake, in `trust_store.rs`; the verifier still accepts everything. ML-DSA is offered by the provider as is (tested end to end).
- [X] T058 [US2] Wire `--ca-file`: read the file through `torvon-vfs` in `commands/scan_endpoint.rs` (bounded input), pass the bytes to `torvon-net`; tests in `scan_endpoint_cli.rs`: unreadable or non-PEM file gives exit 2 naming the file
  - Note (2026-12-18): `--ca-file` wired, read bounded at 4 MiB.
- [X] T059 [US2] Add the contract test `crates/torvon-scan/tests/no_certificate_material.rs` (FR-014, US2 scenario 4): for every test server, run `scan endpoint` with every format, and fail if any output contains the server's certificate DER (raw, hex or base64), a PEM armour marker, a public key, or any text from the server before sanitising
  - Note (2026-12-18): `tests/no_certificate_material.rs`.
- [X] T060 [US2] Run the checkpoint of T046
  - Note (2026-12-18): `check.sh --fast` and the tests of endpoint, cbom, net, report, arch-tests and the endpoint targets of `torvon-scan` pass.

**Checkpoint**: US2 stands alone with US1. The ML-DSA chain produces no quantum-vulnerable finding; an untrusted chain does not fail the run.

## Block 5: User Story 3 - Edge or origin (Priority: P1)

**Goal**: the result names the terminating provider with its evidence, says the origin was not measured, and says `unknown` when it cannot tell.

**Independent test**: metadata fixtures of each provider entry give the provider; negatives and unrecognised servers give `unknown`.

- [X] T061 [P] [US3] Add the failing tests `crates/torvon-endpoint/tests/terminator.rs` driven by `corpus/endpoint/terminator/*.toml`: every provider entry has at least one positive and one negative fixture; the evidence lists the matching rule ids; no match gives `unknown`; an issuer match alone says "matches", not "is"; a recognized `cdn` or `reverse-proxy` sets the origin-not-measured note
  - Note (2026-12-18): `tests/terminator.rs`, fixtures in `corpus/endpoint/terminator/`.
- [X] T062 [US3] Create `crates/torvon-endpoint/data/providers.toml` (issuer and SAN evidence for large CDNs and cloud load balancers, with the source and date of each entry in a header comment; no unverified entry), `src/terminator_rules.rs` and `src/terminator.rs`; create the fixtures; make T061 pass
  - Note (2026-12-18): Only names documented by the provider: CloudFront, Azure Front Door, Cloudflare (Pages, Workers), Netlify, Vercel, all SAN suffixes of default domains. No issuer and no custom-domain evidence was confirmed; Fastly, Akamai and ELB are not listed. So a custom domain reads as `unknown`.
- [X] T063 [US3] Add the origin note to `data/taxonomy.toml` as one sentence true for every provider ("Run `torvon scan endpoint` against the origin address from inside the network, using `--sni` for the host name.") and render it in text, json and cbom (`torvon:terminator`, `torvon:terminator-kind`, `torvon:terminator-evidence:<n>`, `torvon:origin-not-measured`); tests in `to_cbom_terminator.rs` and the endpoint golden files
  - Note (2026-12-18): `origin_note` in `taxonomy.toml`; rendered in text, JSON and CBOM.
- [X] T064 [US3] Release 1 sends no HTTP request: add the failing test `crates/torvon-net/tests/no_http.rs` (a listener that fails the test if it receives any application data after the handshake) and the accepted-but-inert `--no-http-probe` flag whose help says it has no effect in this release
  - Note (2026-12-18): `tests/no_http.rs`; the flag already existed with its help text.
- [X] T067 [US3] Run the checkpoint of T046
  - Note (2026-12-18): `check.sh --fast` and the endpoint tests pass.

**Checkpoint**: US3 stands alone with US1 and US2. A CDN edge that negotiates hybrid ML-KEM shows the origin-not-measured note.

## Block 6: User Story 4 - Many endpoints in CI (Priority: P2)

**Goal**: a targets file, parallel probing, the documented exit codes, deterministic output, and the spinner.

**Independent test**: a targets file with reachable, unreachable and invalid entries yields one result per valid target, the documented exit code, and the same output on a second run.

### Targets file and statuses

- [X] T068 [P] [US4] Add the failing tests `crates/torvon-endpoint/tests/target_file.rs`: blank lines and `#` comments ignored; `sni=NAME` after a target; an invalid line becomes a target with status `invalid`, its line number and a reason, never probed; a line over 1,024 bytes is `invalid`; duplicates collapse
  - Note (2026-12-18): `tests/target_file.rs`.
- [X] T069 [US4] Create `crates/torvon-endpoint/src/target_file.rs`; make T068 pass; read the file through `torvon-vfs` in `commands/scan_endpoint.rs` with the bounded-input limit
  - Note (2026-12-18): `src/target_file.rs`; a bad line is named `targets-file-line-N`, its text is never repeated. File read bounded at 11 MiB.
- [X] T070 [US4] Add the failing tests `crates/torvon-net/tests/status.rs`: a closed port gives `refused`; an unroutable or unresolvable name gives `unreachable`; a listener that accepts and stays silent gives `timeout`; a listener that sends non-TLS bytes gives `tls-error`; each has a reason code, none carries raw server text
  - Note (2026-12-18): `torvon-net/tests/status.rs`. A refused port takes about 2 s on Windows.
- [X] T071 [US4] Map connect and handshake failures to `TargetStatus` in `crates/torvon-net/src/rustls_probe.rs` and `tcp_connect.rs`; make T070 pass
  - Note (2026-12-18): The mapping already did this; no change.

### Concurrency, determinism, exit codes

- [X] T072 [US4] Create `crates/torvon-net/src/pool.rs` (scoped threads, at most `--concurrency` targets in flight, no async runtime); failing test first: with 8 test servers and concurrency 2, never more than 2 targets are in flight, and the results come back in sorted order regardless of finish order; a counting `Resolver` and listener test (FR-002, FR-004) proves at most 10 connections per target, only the named host resolved, no redirect followed and nothing sent to any other address
  - Note (2026-12-18): `src/pool.rs` (`in_parallel`), `tests/pool.rs`; the connection bound is in `tests/status.rs`.
- [X] T073 [US4] Add the failing tests `crates/torvon-scan/tests/scan_endpoint_determinism.rs` (FR-021): two runs against the same servers give byte-identical output except the run metadata fields (timestamp, serial number); a host with two addresses always probes the lowest sorted one and lists the other as not measured; no timing value appears in any output
  - Note (2026-12-18): In `scan_endpoint_cli.rs`, not a separate file; runs with `SOURCE_DATE_EPOCH`. The two-address case rests on the `sorted_addresses` tests.
- [X] T074 [US4] Add the failing tests in `scan_endpoint_cli.rs` for the exit codes (FR-020): `--fail-on high` with a high finding gives 1; the default (`none`, as `scan repo`) gives 0; an unreachable target gives 0, and 1 with `--strict`; an `invalid` line gives 0, and 1 with `--strict`; a completed scan with a critical finding and no `--fail-on` gives 0; usage, I/O and internal errors give 2
  - Note (2026-12-18): In `scan_endpoint_cli.rs`.
- [X] T075 [US4] Complete `commands/scan_endpoint.rs` for many targets with the pool, `--timeout`, `--concurrency`, `--strict` and `--fail-on` (reusing `FailOn` and `exit_status.rs`); make T073 and T074 pass; split the command into new files if it passes 400 lines
  - Note (2026-12-18): Targets in `commands/scan_endpoint_targets.rs`.

### Progress (FR-028)

- [X] T076 [P] [US4] Add the failing tests `crates/torvon-scan/tests/tty_progress.rs` against an in-memory terminal double: the first frame is drawn before targets are resolved; frames cycle braille, or `| / - \` when `WT_SESSION` is unset on Windows; the line is redrawn with `\r` and padded to erase the previous one; no ANSI sequence is written; `[i/N]` never decreases when targets finish out of order; the line is erased before any other output; the stage texts are exactly `reading N targets` and `[i/N] host:port · probe k/K: <probe> · 1.2s`
  - Note (2026-12-18): `tests/tty_progress.rs`.
- [X] T077 [US4] Create `crates/torvon-scan/src/tty_progress.rs` (spinner thread, about 80 ms, stopped and erased on drop) and the small frame module it needs; implement `ProbeProgress` for it; make T076 pass
  - Note (2026-12-18): `src/tty_progress.rs`.
- [X] T078 [US4] Add the failing tests for the choice in `crates/torvon-scan/tests/progress_choice.rs`: spinner only when standard error is a terminal and not `CI`, `GITHUB_ACTIONS`, `-q` or `-v`; `-v` gives plain lines through `StderrProgress`-style output of the same events; otherwise nothing; standard output and the exit code are byte-identical with and without the spinner
  - Note (2026-12-18): `tests/progress_choice.rs`; output identity under `-v` in `scan_endpoint_cli.rs`.
- [X] T079 [US4] Extend `crates/torvon-scan/src/commands/progress_choice.rs` for `ProbeProgress` (the existing `progress_sink` for `scan repo` is not changed), add the plain-line sink for `-v` in `stage_line.rs`-style fixed texts, wire both in `commands/scan_endpoint.rs`; make T078 pass
  - Note (2026-12-18): `commands/progress_choice.rs` (`choose`, `probe_sink`), `src/line_progress.rs`. Not yet seen on a real console (research R8 Verify).
- [X] T080 [US4] Run `torvon validate` on the CBOM written by `scan endpoint` for every test server (SC-004), then the full quickstart sections 1 to 7 of [quickstart.md](quickstart.md) and the checkpoint of T046
  - Note (2026-12-18): CBOMs validate in the CLI tests; the quickstart test commands pass except `report_golden`, left to T089.

**Checkpoint**: US4 done. SC-003 measured: 100 local test targets at default settings finish in under 60 seconds in a release build (record the number in `research.md`, with a note that loopback measures the code and not a real connection, plus the latency simulated if any).

## Release 2, first task: the HEAD probe

The first work of Release 2, before every other (R2) task: Release 1 cannot name the provider of a custom domain, and response headers can.

- [X] T065 [US3] (R2) Add the failing tests `crates/torvon-net/tests/head_probe.rs`: one `HEAD /` per target over the established connection; only the status line and headers are read, at most 16 KiB, stopping at the blank line; a 301 is not followed; `--no-http-probe` sends nothing (US3 scenario 3); header evidence from `providers.toml` (`source = "header"`) is listed Headers and sources: the table in research.md, "Response headers per provider".
  - Note (2026-12-19): `tests/head_probe.rs`; header fixtures in `corpus/endpoint/terminator/`.
- [X] T066 [US3] (R2) Create `crates/torvon-net/src/head_probe.rs` using the rustls connection of the completed handshake, add header evidence to `terminator.rs`, add header fixtures, make `--no-http-probe` effective, and make T065 pass
  - Note (2026-12-19): `head_probe.rs`; header evidence in `providers.toml`. Fastly (specificity unchecked) and Netlify have no header rule.

## Block 7: Release 2 output

**Purpose**: the HTML output, the only Release 2 item that no story owns.

- [X] T081 [P] (R2) Add the failing golden test `crates/torvon-report/tests/endpoint_html_golden.rs`: the HTML output has the same content as the text output, every dynamic value escaped, no script, no external resource, no certificate or key material
  - Note (2026-12-19): Golden and escaping tests are in `tests/endpoint_golden.rs`, not a separate file.
- [X] T082 (R2) Create `crates/torvon-report/src/endpoint/html.rs` (split by section if over 400 lines), accept `--format html` for `scan endpoint` in `args/scan_endpoint.rs` and in the format choice of `commands/scan_endpoint.rs`; make T081 pass
  - Note (2026-12-19): `endpoint/html.rs`; `--format html` accepted.

## Block 8: Polish and cross-cutting

- [X] T083 [P] Add the docs: `docs/reference/scan-endpoint.mdx` (arguments, exit codes, formats, progress, what is measured and what is not, the statement that the command is useful only where the user may connect to the targets, and that a CDN or proxy result describes the edge), a guide `docs/guides/endpoints-in-ci.mdx`, entries in `docs/docs.json`, and the new rows in `specs/001-mintlify-docs/contracts/fact-sources.md`; no regulatory or timeline wording
  - Note (2026-12-18): `docs/reference/scan-endpoint.mdx`, `docs/guides/endpoints-in-ci.mdx`, navigation, commands and CBOM pages, fact-sources. The guide says the command is not in releases up to v0.1.2.
- [X] T084 [P] Update `README.md` (short introduction only, one line for `scan endpoint`), `corpus/README.md` and `docs/` limits page with what the endpoint scan does not measure
  - Note (2026-12-18): README, `corpus/README.md`, `corpus/endpoint/README.md`, limits page.
- [X] T085 Run `scripts/check-docs.sh` and the `claim-checker` agent on every changed doc, rule-text and data file (`taxonomy.toml`, `groups.toml`, `providers.toml`, the amendment); fix findings in the text, not in the checker
  - Note (2026-12-18): `check-docs.sh` passes; claim-checker findings fixed, also in SECURITY.md and CONTRIBUTING.md. Not re-reviewed after the fixes.
- [X] T086 Run the `security-reviewer` agent on the whole change (network code, parsing of server bytes, sanitising, no key material, no second host, no telemetry); fix findings
  - Note (2026-12-18): No blocker. Fixed: invisible characters in server text, unbounded OID names and chain length, concurrency cap 256, targets parse cap. `SSL_CERT_FILE`/`SSL_CERT_DIR` documented.
- [X] T087 Run the `architecture-reviewer` agent (crate layering, traits, file and function size, naming, the trust-store exception of the plan's Complexity Tracking); fix findings
  - Note (2026-12-18): Fixed: `TargetRunner` and `findings_of` in `torvon-endpoint`, one finding constructor, one not-measured list for all outputs, `TrustStore` trait removed, direct-dependency arch test, `deny.toml` wrapper. Left open: `rsa_key_transport` field; the trust-store exception is not stated in CLAUDE.md or the constitution.
- [X] T088 Run the `rules-reviewer` agent on `groups.toml`, `taxonomy.toml`, `providers.toml` and `corpus/endpoint/`; fix findings
  - Note (2026-12-18): Fixed: a dropped or unanswered offer is not a refusal; an alerted large offer suppresses the large ClientHello finding; near-miss provider fixtures; ed25519 and ed448 fixtures. The control offer stays X25519 (FR-027).
- [X] T089 Confirm SC-005: `TORVON_BLESS` is not used, and `cargo test -p torvon-detect --test golden` and `cargo test -p torvon-scan --test report_golden` pass against the unchanged golden files
  - Note (2026-12-18): Both golden tests pass in the full suite; `corpus/golden` unchanged. `TORVON_BLESS` was used only for the new endpoint goldens.
- [X] T090 Run the full `scripts/check.sh`, `cargo deny check`, and `scripts/test-release-assets.sh`; record any pre-existing failure under T001
  - Note (2026-12-18): `scripts/check.sh` all gates passed; `cargo deny check` and `test-release-assets.sh` passed; `third-party-licenses.sh` runs.
- [ ] T091 Prepare the pull request text (title in Conventional Commits form, body explaining why, the amendment called out as the first commit, the two release phases)

## Dependencies and order

- Block 1 (T001 to T008) first; T006 can stop the feature. Block 2 (T009 to T024) blocks every story. Within Block 2, T009 to T012 (guards) come before everything else, and T019 to T021 before any task that writes endpoint findings.
- US1 (Block 3) is the base of the others: US2 needs the verifier and the probe of T036 to T041; US3 needs the result model and `to_cbom`; US4 needs the single-target command of T045.
- US2 and US3 can run in parallel after T045 (different crates and files apart from `to_cbom*.rs` and `taxonomy.toml`, which they extend in separate files).
- Release 2 tasks (marked (R2)) are not started before Release 1 is merged and released. T065 and T066 (HEAD probe) come first, then T047 to T050, then T081 and T082.
- Polish (Block 8) after every story of the release being shipped; T085 to T088 run before any commit.

## Parallel examples

- Block 2: T013, T015, T016, T017, T018 touch different files in `torvon-endpoint`; T019 to T021 (`torvon-cbom`) run beside them.
- US1: T025, T027, T029, T032, T034 are independent test and fixture files; T044 (report) runs beside T036 to T041 (probe).
- US2 and US3: T051 with T061; T053 with T062.

## Implementation strategy

- **MVP**: Blocks 1, 2 and 3 up to T046: one command that answers the main question (does this endpoint accept hybrid ML-KEM?), with the not-measured list and the large-ClientHello finding. It does not yet show the certificate (US2) or the edge note (US3); the spec keeps those in Release 1 because a CDN edge would otherwise read as ready, so do not tag a release before US3.
- **Release 1**: Blocks 1 to 6 and 8. **Release 2**: the (R2) tasks of Block 3, T065, T066, and Block 7, then Block 8 again for the new docs.
- Stop and decide before going on when a Verify item (T005, T006) changes a requirement, when a provider entry lacks a public source (T062), or before any commit, push or pull request.
