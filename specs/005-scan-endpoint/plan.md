# Implementation Plan: Scan TLS endpoints for post-quantum readiness

**Branch**: `feature/005-scan-endpoint` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/005-scan-endpoint/spec.md`

## Summary

Add `torvon scan endpoint`. Network code is confined to one new crate, `torvon-net`, behind traits defined in a second new crate, `torvon-endpoint`, which holds the target parser, the probe-result model, the key exchange taxonomy, the terminator table and the mapping to CBOM findings. Phase 1 uses complete rustls handshakes with `aws-lc-rs`, one group per handshake. Phase 2 adds a hand-built first-reply probe for drafts and old protocol versions, the `HEAD /` terminator probe, and HTML output. Taxonomy text, probed groups, default groups and providers are data, not code. See [research.md](research.md).

Before any code: the constitution and `CLAUDE.md` say Torvon never uses the network. The amendment (2026-12-16) is the first commit of the Phase 1 pull request, so its text is true on `main` the day it lands (research R0, `contracts/constitution-amendment.md`). Phase 0 of the spec (the build gate) comes first in time, because the provider choice can change the plan.

## Technical Context

**Language/Version**: Rust (workspace toolchain), `unsafe` forbidden

**Primary Dependencies** (new, `torvon-net` only unless noted): `rustls` with `aws-lc-rs` provider; `rustls-native-certs` (system trust store); `x509-parser` without `verify` and `sha2` (in `torvon-endpoint`, parsing only, no sockets); a KEM crate or `aws-lc-rs` KEM for Phase 2 key shares. No async runtime. Dev: `rcgen` (test certificates generated at test time). All **Verify** items are in research R1, R2, R3.

**Storage**: N/A. Targets file and `--ca-file` are read through `torvon-vfs`.

**Testing**: `cargo test -p <crate>`. Local rustls test servers per group (Phase 1); scripted byte servers for Phase 2 and for the large-ClientHello reset (R1b); metadata fixtures for terminators; golden files for `json`, `text`, `cbom` of endpoint output; `scan repo` goldens must not change (SC-005).

**Target Platform**: Linux x86_64 musl static, Windows x86_64, macOS from source (Phase 0 gate)

**Project Type**: command line tool (Rust workspace)

**Performance Goals**: 100 reachable targets in under 60 s at defaults (SC-003). Budget in research R1: 9 handshakes per target in Phase 1, at most ~34 s at 150 ms per handshake.

**Constraints**: no `unwrap`/`expect`/`panic`; 400 lines per `.rs` file; functions of at most 50 lines, 5 parameters; no `utils`/`helpers`/`common`/`manager`/`v2` names; no certificate bytes or key material in any output or fixture; nothing from a server printed unsanitised; no regulatory or timeline wording; `scan repo` output byte-identical.

**Scale/Scope**: up to 10,000 targets per run; 2 new crates; changes in `torvon-cbom`, `torvon-report`, `torvon-scan`, `torvon-arch-tests`; `deny.toml`; docs (Mintlify), README, constitution, `CLAUDE.md`.

## Constitution Check

*Gate before Phase 0, re-checked after Phase 1.*

| Principle | Result |
|---|---|
| I. Read-only, offline, no secrets | **Violation as written, resolved by amendment.** The scan still never writes to the target. `scan endpoint` uses the network, which principle I forbids and which `deny.toml` and the arch test enforce. Resolution: amend principle I and `CLAUDE.md` as the first commit of the Phase 1 pull request (research R0). The amended text keeps `scan repo`, `validate`, `rules`, `langs` offline  confines network code to `torvon-net`, keeps "no telemetry", and keeps "no key, certificate or secret material in output" (FR-014; certificates are inventoried as metadata). |
| II. Precision over recall | Pass with care. "Accepted" is exact because each group is offered alone. A group the running version cannot test is `not-measured`, never passed (FR-026). Terminator `unknown` is never guessed (FR-015). Provider matches say "matches", not "is". What endpoint scans do not measure (origin, other addresses, client-auth paths, groups not probed) is written in `corpus/README.md` and shown in every output. |
| III. Rules are data, with evidence | Pass. Taxonomy rows, fix sentences, probed groups, default groups and providers are TOML in `torvon-endpoint/data/`. Each taxonomy row, group and provider has a positive and a negative fixture under `corpus/endpoint/`; tests fail without them. |
| IV. Layered crates, one responsibility | Pass. `torvon-endpoint` has no sockets; `torvon-net` holds all of them; only `torvon-scan` depends on `torvon-net`; `torvon-report` depends on `torvon-endpoint`, not `torvon-net`. Both new crates are added to `ALLOWED` on purpose. Core logic depends on traits (`HandshakeProbe`, `Resolver`, `ProbeProgress`, `EndpointReporter`). One accepted exception: the system trust store is read by an OS-facing crate outside `torvon-vfs` (Complexity Tracking). |
| V. Tests first, gates green | Pass. Each step starts with the fixture or local server that states the behaviour. `scripts/check.sh` at the end of each step; docs steps use `scripts/check-docs.sh`. |
| VI. Honest claims | Pass with a rule. Fix sentences, terminator notes and docs state what the tool measured. Docs changes to "no network" wording go through `claim-checker`. No timelines or regulation. |
| VII. Stable contract | Pass. New `torvon:` properties and new command `scan endpoint` are additive: the contract version stays `1` (a bump would change every `scan repo` golden), and the release notes list the new properties. No existing property, exit code or flag changes. `scan repo` output unchanged (SC-005). |

Re-checked after design: the one violation is the same and is the reason this feature starts with the amendment. No others.

## Project Structure

### Documentation (this feature)

```text
specs/005-scan-endpoint/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── contracts/
    ├── cli.md                 # scan endpoint: arguments, output, exit codes, spinner
    ├── cbom-properties.md     # new torvon: properties, bom-refs
    ├── endpoint-data.md       # TOML formats: taxonomy, groups, providers, fixtures
    └── constitution-amendment.md  # text of the amendment, applied in the Phase 1 PR
```

`tasks.md` is produced by `/speckit-tasks`.

### Source Code (repository root)

```text
crates/torvon-endpoint/                 # new: logic, no sockets
├── data/
│   ├── taxonomy.toml                   # classes, severity, fix sentence, note
│   ├── groups.toml                     # probed groups, wire ids, default list, phase
│   └── providers.toml                  # terminator evidence rules
└── src/
    ├── target.rs, target_sort.rs, target_file.rs  # parse, sort, targets file lines
    ├── sanitise.rs                     # control characters out, cut at 256
    ├── probe.rs                        # trait HandshakeProbe, Outcome, GroupAnswer
    ├── probe_plan.rs                   # which probes, in which order, for which phase
    ├── probe_result.rs                 # ProbeResult, TargetStatus
    ├── taxonomy.rs, taxonomy_load.rs, groups_load.rs   # classify a ProbeResult; embedded data
    ├── transport_failure.rs            # FR-027 classification
    ├── certificate_info.rs, certificate_findings.rs, oid_table.rs  # DER -> metadata only
    ├── terminator.rs, terminator_rules.rs
    ├── not_measured.rs                 # FR-026
    ├── to_cbom.rs, to_cbom_cert.rs, finding_text.rs  # ProbeResult -> components and findings
    ├── progress.rs                     # trait ProbeProgress
    └── resolver.rs, trust.rs           # trait Resolver, TrustSource

crates/torvon-net/                      # new: all sockets
└── src/
    ├── tcp_connect.rs, resolve.rs      # connect with timeout; DNS with timeout
    ├── rustls_probe.rs                 # one group per handshake
    ├── verifier.rs                     # records chain and result, never aborts
    ├── trust_store.rs                  # system store, --ca-file bytes
    ├── first_reply/                    # Phase 2
    │   ├── client_hello.rs, key_share.rs, reply.rs
    ├── head_probe.rs                   # Phase 2
    └── pool.rs                         # --concurrency, scoped threads

crates/torvon-cbom/src/
└── contract/place.rs                   # new: File | Endpoint

crates/torvon-report/src/endpoint/      # new: model, text, json (P1), html (P2)

crates/torvon-scan/src/
├── args/scan_endpoint.rs
├── commands/scan_endpoint.rs
├── commands/progress_choice.rs         # + spinner choice
└── tty_progress.rs                     # new: the spinner (research R8)

crates/torvon-arch-tests/               # ALLOWED + network-free roots + source test
deny.toml                               # wrappers = ["torvon-net"]; license allow
corpus/endpoint/                        # metadata fixtures, README of what is not measured
docs/ , README.md, CLAUDE.md, .specify/memory/constitution.md,
specs/001-mintlify-docs/contracts/fact-sources.md
```

**Structure Decision**: two crates, split so that everything testable without a socket is in `torvon-endpoint` and everything that opens a socket is in `torvon-net`. This makes the SC-006 proof a graph property.

## Order of work

0. **Amendment commit** (`docs` type), first commit of the Phase 1 pull request: constitution 1.1.0, `CLAUDE.md`, README and docs wording, in the same pull request as the code that makes them true. A standalone amendment was tried and rejected by `claim-checker`: it named a command and a crate that did not exist yet.
1. **Build gate** (spec Phase 0): add `torvon-net` with only rustls + aws-lc-rs, build the matrix, record binary size, settle the **Verify** items of R1, R2, R3. Output: a short note appended to `research.md`.
2. **Guards first** (tests before code): reshape the arch test, `deny.toml` wrappers, licence allow, source-level reachability test. `scan repo` goldens run unchanged.
3. **Phase 1**: `torvon-endpoint` model, parser, taxonomy, to-CBOM → `torvon-net` rustls probe and verifier → report json/text → `scan endpoint` command and spinner → corpus, docs.
4. **Phase 2**: first-reply engine, drafts and old versions, HEAD probe, html.

Each numbered group ends with `scripts/check.sh --fast`, the full suite crate by crate, and the reviewers: `security-reviewer`, `architecture-reviewer`, `claim-checker` (docs), `rules-reviewer` for the data files and fixtures.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| Principle I amended (network allowed in one command) | `scan endpoint` is the feature | A second binary breaks the command name and doubles releases; a feature flag leaves the documented default untrue (research R0) |
| Two new crates | Keeps sockets out of everything testable and makes SC-006 a graph check | One crate would put network code in the layer `torvon-report` depends on |
| System trust store read outside `torvon-vfs` | FR-013 asks for the system store; OS stores are not files Torvon can pass through `FileSource` | Bundling roots (`webpki-roots`) makes the result differ from the user's machine and goes stale |
| A spinner built here, not reused | FR-028 assumes one exists; none does (research R8) | Skipping it breaks FR-028; changing `scan repo` breaks SC-005 |
