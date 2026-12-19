# Research: Scan TLS endpoints

Phase 0 of `plan.md`. Each entry: decision, rationale, alternatives. Items marked **Verify** are claims taken from search results, not from reading the crate source; the Phase 0 build gate proves or disproves them before any other work.

## R0. The offline promise changes, and the constitution must change first

**Finding.** Four places state that Torvon never uses the network:

- Constitution principle I ("never uses the network", "A dependency that touches the network is refused") and `CLAUDE.md` "Fixed decisions".
- `deny.toml` bans `rustls`, `socket2`, `h2`, `quinn` and others.
- `crates/torvon-arch-tests` `FORBIDDEN_EXTERNAL` fails the build if any of them is in the `torvon-scan` graph, and `torvon-scan` is the binary.
- `README.md` line 7 and `docs/index.mdx` line 10 ("makes no network call").

`scan endpoint` cannot ship without changing all of them. The constitution's governance rule says a principle changes in a pull request that says why and updates the constitution and `CLAUDE.md` together.

**Decision.** Amend principle I to 1.1.0 as the first commit of the Phase 1 pull request (a standalone earlier PR was rejected by `claim-checker` because it described `scan endpoint`, `torvon-net` before they existed). Final text and rules in `contracts/constitution-amendment.md`. Draft wording:

> The repository scan (`scan repo`), `validate`, `rules`, `langs` never use the network. `scan endpoint` connects only to the targets the user names, sends no telemetry, and its network code lives in one crate, `torvon-net`. A network dependency is refused anywhere else.

Then `deny.toml` bans keep their names but gain `wrappers = ["torvon-net"]` so only that crate may pull them in; the arch test is reshaped (R4). README, docs and `fact-sources.md` change to the new wording and go through `claim-checker`.

**Rationale.** The promise is still true and checkable for every command except one, and the new promise is narrower and more precise than "no network anywhere", which would become false the day `torvon-net` merges. A constitution that disagrees with the code is the failure the governance section exists to prevent.

**Alternatives.** (a) A second binary `torvon-endpoint`: keeps `torvon` network-free in the strict sense, but breaks "the command is `torvon`" (spec calls it `torvon scan endpoint`) and doubles releases. (b) A cargo feature `endpoint`, off by default: the default binary would not do what the docs say; on by default is the same as no feature. Rejected; recorded so the choice is visible.

**Note.** This amends the constitution (see Complexity Tracking in `plan.md`).

## R1. Probe design: complete handshakes first, first-reply engine second

**Decision.** Two probe engines behind one trait `HandshakeProbe` (in `torvon-endpoint`):

- Phase 1, `RustlsProbe`: a real handshake with `ClientConfig` whose `kx_groups` is exactly one group. "Accepted" means the handshake completed and the negotiated group equals the offered one. For each target: one probe per rustls-supported group, one for the browser-default list (FR-008), and one X25519-only control (needed by FR-027).
- Phase 2, `FirstReplyProbe` (R1a): a hand-built ClientHello, reading only the server's first record.

**Phase 1 connections per target.** 5 ML-KEM groups + 3 classical + 1 browser-default = 9, plus 0 or 1 more for the FR-027 control when a hybrid-only offer fails with reset or timeout. Probes run sequentially within a target (FR-004). Control X25519 is reused from the classical set, so no extra connection is made in the normal case.

**SC-003 budget.** 100 targets × 9 handshakes ÷ concurrency 4 = 225 sequential handshakes per worker. At 150 ms each that is about 34 s; at 250 ms it is 56 s, which is the edge of the 60 s criterion. Mitigation without changing the spec: stop after the first probe when the target is `unreachable`, `refused` or `timeout` (that probe is the connectivity check), and offer all three classical groups in one handshake first only if a later task proves it keeps the answer exact (it does not, so it is not done: one group per handshake is what makes "accepted" exact).

**Verify (Phase 0).** Which of the five ML-KEM groups the pinned `rustls` + `aws-lc-rs` version can offer on the client side, one by one. The search results disagree: they show `X25519MLKEM768` in the default list, `SecP256r1MLKEM768` behind a `prefer-post-quantum` feature, and pure `MLKEM768`/`MLKEM1024` as present. `SecP384r1MLKEM1024` was not confirmed. FR-007 says "the groups rustls implements" for Phase 1, so a group that is missing moves to Phase 2 and is shown `not-measured` (FR-026); this is already the spec's rule, no spec change is needed.

## R1a. First-reply engine (Phase 2)

**Decision.** `torvon-net` builds a TLS 1.3 or 1.2 ClientHello as bytes, sends it, reads the first TLS record(s) and classifies it, then closes. It never completes a handshake and never sends application data (the `HEAD /` of FR-006 uses the rustls path, not this one).

- Group acceptance: offer a single `supported_groups` entry with a key share. A ServerHello or HelloRetryRequest naming that group means accepted; a `handshake_failure`/`illegal_parameter` alert, close or reset means not accepted (with the behaviour recorded).
- `X25519Kyber768Draft00` (0x6399): the key share must be a well-formed 1,216-byte value (32-byte X25519 + 1,184-byte Kyber-768 public key), because servers validate the encoding before replying. The key is generated with a KEM library at probe time and discarded. This is a **Verify** item: encoding validity is enough for the server to answer, since the probe never reads the ciphertext.
- Protocol versions: ClientHello with `legacy_version` 0x0301 / 0x0302 and no `supported_versions` for TLS 1.0/1.1; the version in the ServerHello is the answer.
- RSA key transport: ClientHello for TLS 1.2 with only `TLS_RSA_WITH_*` suites. A ServerHello selecting one of them proves acceptance. No key exchange message is sent, so no decryption or padding oracle is exercised: this keeps "no active vulnerability testing" (Out of Scope) true.

**Tests.** Phase 2 behaviour is tested against scripted byte servers (a listener that replays a canned first reply), because no available TLS server speaks Kyber draft 00 or TLS 1.0 by default. Each canned reply is a documented fixture.

## R1b. Large ClientHello failure (FR-027)

A hybrid-only offer carries about 1.2 KB of key share, so it spans packets. Some middleboxes reset or drop it. Classification, per target:

| Hybrid-only offer | X25519-only offer | Result |
|---|---|---|
| completes | any | accepted |
| TLS alert | any | not accepted (refusal) |
| reset or timeout | completes | **transport failure of the large ClientHello**, high, fix: check middleboxes (load balancer, WAF, TLS inspection) |
| reset or timeout | fails too | status `timeout` / `unreachable`, no FR-027 finding |

The distinction between "alert" and "reset or timeout" needs the probe to return the failure kind, not a boolean (data-model: `Outcome`).

Test: a local listener that resets after reading more than N bytes of ClientHello, in front of a rustls server.

## R2. TLS provider and build gate

**Decision.** `rustls` with the `aws-lc-rs` provider, no `tokio`: blocking sockets and `std::thread::scope`, one thread per in-flight target up to `--concurrency`.

**Why aws-lc-rs.** It is the provider that carries ML-KEM in rustls. `ring` has no ML-KEM, so the Phase 1 premise fails with it.

**Phase 0 gate.** Build the release matrix with the provider and record binary size, before any other task:

- Linux x86_64 musl static: search results say a default build needs only a C compiler (CMake not required for non-FIPS on Linux).
- Windows x86_64 MSVC: C compiler, CMake and NASM are required, unless the prebuilt-NASM path is used (`prebuilt-nasm` feature or `AWS_LC_SYS_PREBUILT_NASM=1`, only when no NASM is found). The release workflow needs one of the two. **Verify.**
- macOS: build from source.
- One search result describes linker errors in a static musl build involving `aws-lc-sys`, with CMake suspected. An anecdote, not a finding: the gate exists to see whether it applies here.

**Fallbacks if a target fails.** (1) `rustls` + `rustls-post-quantum` with a different provider, if one builds; (2) ship `scan endpoint` for the targets that build and say so in the docs, which would be a spec change. Not decided now.

**Licence.** `aws-lc-sys` carries `OpenSSL` and `ISC` terms. `deny.toml` `[licenses].allow` has neither `OpenSSL` nor, for this case, a clarification. Adding `OpenSSL` to the allow list is part of the Phase 0 task and `scripts/third-party-licenses.sh` must list it. **Verify** the exact expression with `cargo deny` once the crate is in the graph.

## R3. Certificate inventory is independent of rustls verification

**Decision.** Certificates are read from the DER the server sent and parsed by `x509-parser` (no `verify` feature), with an OID table written as data for key and signature algorithms. Chain validation (FR-013) is a separate call and its result is one of the recorded fields; a failure never stops the parse.

**Rationale.** ML-DSA in rustls: a search result reports `rustls` 0.23.44 enabling ML-DSA certificates by default with `aws-lc-rs`, but no source I found says `rustls-webpki` can validate an ML-DSA chain. Tying the inventory to the verifier would make ML-DSA chains disappear exactly where US2 needs them. So inventory and validation are separate: an ML-DSA chain is always inventoried, and its validation status can be `not-verifiable` rather than `invalid`.

**The ClientHello must offer ML-DSA signature schemes**, or a server that holds both an RSA and an ML-DSA certificate will present the RSA one. With a custom `ServerCertVerifier` the offered schemes come from `supported_verify_schemes()`, so the verifier lists ML-DSA schemes even when it cannot verify them. **Verify** in Phase 0 that this is allowed by the pinned version.

**Also:** SLH-DSA OIDs and EdDSA OIDs are in the table; unknown OIDs are reported as `unknown:<dotted oid>`, never dropped and never guessed.

**Test certificates** are generated at test time (`rcgen` as dev-dependency, or `openssl` is not used) so no key or certificate is committed (Constitution I, `CLAUDE.md`). ML-DSA test certificates need a generator that supports them; if `rcgen` does not, the ML-DSA test uses a certificate built from a fixture DER with a placeholder public key, which is enough for OID classification. **Verify** at the first ML-DSA task.

**Alternatives.** `rustls-pki-types` + `webpki` only: no algorithm names, no unknown-OID path. `openssl` crate: banned.

## R4. Crates and layering

Two new crates and two changed ones. Layering, lowest first: `torvon-cbom`, `torvon-vfs` -> `torvon-rules` -> `torvon-detect`; `torvon-cbom` -> `torvon-endpoint` -> `torvon-net`; `torvon-report` and `torvon-scan` on top.

| Crate | Responsibility | Depends on |
|---|---|---|
| `torvon-endpoint` | Target parsing, probe-result model, taxonomy, terminator table, mapping to CBOM and findings. Defines the traits `HandshakeProbe`, `Resolver`, `ProbeProgress`. No sockets. | `torvon-cbom` |
| `torvon-net` | Sockets, DNS, rustls, first-reply engine, HEAD probe. Implements the traits. | `torvon-endpoint` |
| `torvon-report` | gains `endpoint/` renderers (json, text, html) over the endpoint model | + `torvon-endpoint` |
| `torvon-scan` | composes; the only crate that depends on `torvon-net` | + `torvon-endpoint`, `torvon-net` |


**Arch-test change (SC-006, FR-003).** `NETWORK_FREE_ROOT` today is the whole `torvon-scan` graph. It becomes a list of roots whose graphs must be network-free: `torvon-cbom`, `torvon-vfs`, `torvon-rules`, `torvon-detect`, `torvon-report`, `torvon-endpoint`. `torvon-net` is the single allowed network crate and only `torvon-scan` may depend on it (`ALLOWED` entry on purpose). A second test scans `torvon-scan/src` and fails if any file outside `commands/scan_endpoint*.rs`, and `args/scan_endpoint.rs` names `torvon_net` (the spinner and the progress choice depend on `ProbeProgress` from `torvon-endpoint`, not on `torvon-net`). Together these prove the repo scan path cannot reach network code, which is stronger than today's whole-binary check.

**Honesty note.** The `torvon` binary contains the network code. "Cannot reach" is a property of the call graph and the crate graph, not of the binary; docs and README say "`scan repo` opens no network connection", not "the binary has no network code".

**Filesystem access.** `--ca-file` is read through `torvon-vfs` (`BoundedInput`) by `torvon-scan`, and passed to `torvon-net` as bytes. The system trust store is loaded by `torvon-net` through `rustls-native-certs`, which reads OS locations on Linux and honors `SSL_CERT_FILE` and `SSL_CERT_DIR` on every platform it supports them. That is a filesystem access outside `torvon-vfs`; it is accepted because it is an OS API, kept inside `torvon-net` (`deny.toml` wraps `rustls-native-certs` to it), and recorded in the plan's Complexity Tracking so the arch reviewer sees it.

## R5. Reporting and CBOM mapping

**Findings today are file-based** (`Location { file, line }`, `torvon-report` `Report` built from `torvon-detect`). Endpoint results have no file.

**Decision.**
- `torvon-cbom`: add a `Place` enum (`File(Location)` | `Endpoint(EndpointRef)`) used by findings; `Location` stays. Serialisation of file places is unchanged, so repo CBOMs and goldens are byte-identical (SC-005).
- `torvon-report`: a separate `EndpointReport` model and `EndpointReporter` trait, not a change to `Reporter`/`Report`. `Report` is built from `torvon-detect` types; making it generic would touch every golden.
- SARIF is refused at argument parsing.

**`torvon:source`.** Spec FR-018 requires `torvon:source=network`. Repo CBOMs do not carry `torvon:source` today, and SC-005 forbids changing their output. **Decision:** a component without `torvon:source` is a repo component; `scan endpoint` writes `network`. The contract page says so.

**Contract version.** `CONTRACT_VERSION` is a single integer (`1`) written into every CBOM, so any bump changes every `scan repo` golden and breaks SC-005. The endpoint properties and the endpoint finding place are additive and only `scan endpoint` writes them, no existing name or meaning changes (principle VII): the version stays `1` and the release notes list the additions. A future change that does alter an existing meaning bumps it, on purpose.

## R6. Determinism (FR-021)

- Targets sorted by (host, port, sni) before output; hosts compared lower-case.
- A host with several addresses: the spec says "the first address is probed". DNS order changes between runs (round robin). **Decision:** sort the resolved addresses (IPv4 before IPv6, then numerically) and probe the first; the others are listed as `not-measured`. Same server state gives the same address choice.
- No timing values, RTTs or random values in any output. The spinner shows elapsed time on standard error only.
- Probe order within a target is fixed (the order of FR-007, then the default list).
- Generated key shares are never written.

## R7. Terminator table (FR-015, FR-016)

Data in `crates/torvon-endpoint/data/providers.toml`, embedded like rules. Entry: provider name, kind (`cdn`, `reverse-proxy`, `cloud-load-balancer`), evidence rules: issuer organisation or CN pattern, SAN suffix pattern, and (Phase 2) response header name/value patterns. A match lists the rule that matched as the evidence; no match gives `unknown`. A header or issuer on its own is not proof of the provider (a CDN issuer can sign an origin certificate): the evidence wording says "matches", and the origin note is shown for every `cdn` or `reverse-proxy` match.

**Fixtures** for each entry are metadata files (`issuer`, `sans`, `headers`) under `corpus/endpoint/terminator/`, one positive and one negative per entry (Constitution III). They contain no certificate bytes.

**Fix text for the origin note** is one sentence true for every provider: "Run `torvon scan endpoint` against the origin address from inside the network, using `--sni` for the host name." Provider-specific hints are Out of Scope.

## R8. Progress and the spinner (FR-028)

**Spec problem.** FR-028 assumes `scan repo` has a spinner. It has none: `crates/torvon-scan/src` has `stderr_progress.rs` (plain lines under `-v`) and `commands/progress_choice.rs` chooses between that and `NoProgress`. `ScanProgress` lives in `torvon-detect` and its events are file counts. There is no global `-v`: `--verbose` is a flag of `scan repo` only; the global flags are `--no-color` and `--quiet`.

**Decision.** This feature builds the spinner and the plumbing, so FR-028 is satisfied as written in behaviour but not by reuse:

- `torvon-endpoint` defines `ProbeProgress` (events: `targets_read(n)`, `probe_started(i, n, host_port, k, K, probe_name)`, `target_finished(i)`), carrying fixed names and counts only (same rule as `ScanProgress`: nothing from the target's responses).
- `torvon-scan/src/tty_progress.rs`: the spinner as specified (one line on stderr, `\r`, padding, braille or ASCII frames, 80 ms thread, erased before other output, never goes backwards). It is written against a small `Tick` sink so it can later be used by `scan repo` too, but this feature does not change `scan repo` (SC-005).
- `commands/progress_choice.rs` gains the choice: spinner, plain lines (`-v`), or none, from stderr-is-terminal, `CI`, `GITHUB_ACTIONS`, `--quiet`, `--verbose`.
- `scan endpoint` gets its own `--verbose` flag with the same meaning as in `scan repo`.
- "Classic Windows console" vs "Windows Terminal": detected by the `WT_SESSION` environment variable; no console API call. **Verify** on a real Windows console.

The contract in `contracts/cli.md` defines the spinner.

## R9. Limits and safety

- Target limit 10,000, checked before any connection (spec edge case).
- Targets file read through `torvon-vfs` with the bounded-input limit; a line over 1,024 bytes is `invalid`.
- Reads from the network are bounded: first-reply reads at most 16,384 + 5 bytes per record and at most 3 records; HEAD response reads at most 16 KiB of headers and stops at the blank line.
- Nothing from a server reply is printed raw: subject, issuer, SANs and header values are sanitised (control characters replaced) and truncated to 256 characters before they reach any output.
- Redirects are never followed: HEAD is sent once and only the status line and headers are read.
- No target is contacted that was not named: the resolver is asked for the target's name only; a CNAME chain is resolved by the OS resolver, which is not a contact with another host chosen by Torvon.

## Spec issues found while planning

| # | Issue | Handling |
|---|---|---|
| S1 | FR-028 assumes a spinner that does not exist; `--verbose` is not global | R8: this feature adds it |
| S2 | Constitution, `CLAUDE.md`, `deny.toml`, arch test, README and docs say "no network" | R0; amendment is the first commit of the Phase 1 PR |
| S3 | FR-018 vs SC-005: repo CBOMs carry no `torvon:source`, and goldens must not change | R5: absence means repo |
| S4 | "First address" is not deterministic across runs (FR-021) | R6: sort, then take first |
| S5 | FR-019/FR-020: an `invalid` targets-file line is a status, but exit 2 is for usage errors | **Decision:** an invalid line makes the target `invalid`, counts as not measured (exit 1 only with `--strict`), and is always reported with its line number. A typo in a CI file passes silently without `--strict` |
| S6 | Assumption says the TLS stack supports ML-DSA certificates; not confirmed for chain validation | R3: inventory is independent |
| S7 | FR-013 "system trust store" reads files outside `torvon-vfs` | R4: trait, documented exception |
| S8 | SC-003 is tight at 9 handshakes per target | R1: budget stated, no spec change |

## Build gate (T004 to T006), 2026-12-17

Results of the first run, on Windows. Items marked **open** need another platform.

**Pinned versions.** `rustls` 0.23.49 with `aws-lc-rs` 1.20.0 (features `aws-lc-rs`, `std`, `tls12`, default features off), `rustls-webpki` 0.103.17.

**R1 (Verify) answered.** `rustls::crypto::aws_lc_rs::kx_group` exports all five ML-KEM groups: `X25519MLKEM768`, `SECP256R1MLKEM768`, `SECP384R1MLKEM1024`, `MLKEM768`, `MLKEM1024`, and `ALL_KX_GROUPS` lists them with the classical groups. Each one, and each classical group, can be the only group of a `ClientConfig` (tests `each_mlkem_group_can_be_offered_alone_in_tls_13`, `the_classical_groups_can_be_offered_alone`). Nothing moves to the first-reply probe for lack of a group: in Release 1 every group of FR-007 except `X25519Kyber768Draft00` is probed by a complete handshake, so `groups.toml` sets `phase = 1`, `probe = "rustls"` for them. The default list of the provider is `X25519MLKEM768`, `SECP384R1`, `X25519`, `SECP256R1`; the browser-default offer of the spec (`X25519MLKEM768`, `X25519`, `secp256r1`, `secp384r1`) is a different order and is built as a custom `kx_groups` list.

**R3 (Verify) answered.** `rustls` and `rustls-webpki` carry `ML_DSA_44/65/87` (schemes `0x0904` to `0x0906`) in the aws-lc-rs provider, so the stack can verify ML-DSA signatures, not only parse their OIDs (test `the_provider_can_verify_ml_dsa_signatures`). A custom `ServerCertVerifier` may list them in `supported_verify_schemes` and always return a verdict of its own (test `a_custom_verifier_can_list_ml_dsa_among_the_offered_schemes`). The inventory still does not depend on the verifier (R3 stands); what changes is that an ML-DSA chain may be `valid` or `invalid`, and `not-verifiable` is for algorithms outside the provider's list. Whether a server presents an ML-DSA certificate only when the ClientHello offers the scheme is a property of the server, and is tested end to end in T057.

**R2, Windows.** `cargo build -p torvon-net` succeeds on Windows x86_64 MSVC with no NASM installed: the `aws-lc-rs` feature of `rustls` turns on `aws-lc-rs/prebuilt-nasm`, so the release workflow does not need to install NASM. CMake is installed here, and was not needed to be checked as a requirement.

**Open.**
- **T004 Linux x86_64 musl and macOS.** Not built in this first run. The musl build needs the `x86_64-unknown-linux-musl` target and `musl-tools` (the release workflow already installs `musl-tools`); the first real answer will come from `ci.yml` and `build.yml` once the branch is pushed, or from a local musl toolchain.
- **T004 binary size.** Not measurable until `torvon-scan` links `torvon-net` (T045); the crate is not linked into the binary before that. Measure the release binary then, against the current release size.
- **T007 licences, answered.** `cargo deny check licenses` passes for the new graph with no change to `[licenses].allow`: `aws-lc-sys` 0.48.0 declares `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND ...`, all already allowed. The `OpenSSL` expression expected in R2 is no longer there; R2's licence paragraph is superseded by this line. `scripts/third-party-licenses.sh` reads the `torvon-scan` manifest and must be re-run once `torvon-scan` links `torvon-net` (T045, T090).

### Release targets, 2026-12-19

Release builds of `torvon-scan` with `--locked`, as `build.yml` does them, against `main` (`03ec2fd`). Both branch binaries ran `--version`, `scan repo corpus/trees/java-mixed` and `validate`. This section supersedes the Linux and size items under "Open".

| Target | `main` bytes | Branch bytes | Growth |
|---|---|---|---|
| `x86_64-unknown-linux-musl` | 21,512,600 | 26,877,432 | +5,364,832 (24.9%) |
| `x86_64-pc-windows-msvc`, static CRT | 19,074,560 | 22,480,896 | +3,406,336 (17.9%) |

- Linux: built on Ubuntu with `musl` 1.2.5, only a C compiler, no CMake. The binary is statically linked. `cargo test` for `torvon-net`, `torvon-endpoint` and `torvon-scan --test scan_endpoint_cli` passed on this target. The linker errors mentioned in R2 did not appear.
- Windows: no NASM on the path, so the prebuilt-NASM path was used.
- **T006.** No group moves to the first-reply engine, no fallback of R2 is needed, and the release workflow needs no NASM step.
- **T008.** No change to `build.yml` or `ci.yml`. The hosted runners have not run this branch yet.
- **Still open.** macOS from source: not built, and neither workflow has a macOS job.

## Response headers per provider (for T065), read 2026-12-18

Only what the provider's own documentation states. A header is evidence, not proof: it can be set or rewritten by another proxy.

| Provider | Header and value | On every response | Source |
|---|---|---|---|
| Cloudflare | `cf-ray` (present) | not stated | https://developers.cloudflare.com/fundamentals/reference/http-headers/ |
| Amazon CloudFront | `via` containing `.cloudfront.net (CloudFront)` | not stated | https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/RequestAndResponseBehaviorCustomOrigin.html |
| Azure Front Door | `x-azure-ref` (present) | yes | https://learn.microsoft.com/en-us/azure/frontdoor/front-door-http-headers-protocol |
| Fastly | `x-served-by` starting `cache-` | yes, as processed by Fastly | https://www.fastly.com/documentation/reference/http/http-headers/X-Served-By/ |
| Vercel | `server: Vercel`, `x-vercel-id` (present) | not stated | https://vercel.com/docs/headers/response-headers |
| Google Cloud load balancer | `via: 1.1 google` | not stated | https://docs.cloud.google.com/load-balancing/docs/https |

**Open, no source read yet** (not to be added without one): AWS Application Load Balancer, Netlify, Akamai, `server: cloudflare`, and the CloudFront `x-amz-cf-*` headers as response headers (the page read documents `x-amz-cf-id` as a request header). `x-served-by` and `cf-ray` need a check that they are specific enough on their own.
