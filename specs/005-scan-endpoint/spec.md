# Feature Specification: Scan TLS endpoints for post-quantum readiness

**Feature Branch**: `feature/005-scan-endpoint`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Add `torvon scan endpoint`, which connects to TLS endpoints the user names, reads what each one negotiates and accepts, and reports it in the same CBOM, JSON, HTML and text outputs as `torvon scan repo`.

## Clarifications

### Session 2026-12-16

- Q: How does the "no network" promise of the constitution change? → A: The constitution and `CLAUDE.md` are amended as the first commit of the Phase 1 pull request; `scan repo`, `validate`, `rules` and `langs` stay offline, and network code lives only in `torvon-net` (plan, research R0).
- Q: Does an invalid line in a targets file make the run fail? → A: No. The target gets status `invalid` with its line number and counts as not measured, so it changes the exit code only with `--strict`.
- Q: Should `scan repo` CBOMs carry `torvon:source`? → A: No. A component without `torvon:source` is a repo component; only `scan endpoint` writes `torvon:source` = `network`, which keeps SC-005 true.
- Q: Does a server with TLS 1.2 only get its own finding? → A: No. It is "Classical only" (high), because ML-KEM groups exist only in TLS 1.3. The fix names both steps (TLS 1.3 and a hybrid group) so it is true for every endpoint the row applies to, and the output records whether TLS 1.3 was accepted.
- Q: Does the CBOM contract version change? → A: No. `torvon:contract-version` stays `1`: the new properties and the endpoint place are additive and only `scan endpoint` writes them, and a bump would change every `scan repo` golden (SC-005).
- Q: Does the first release say whether TLS 1.2 is accepted? → A: No. TLS 1.3 accepted or not is inferred from the handshakes; whether TLS 1.2 is accepted needs its own offer and is `not-measured` until the second release.
- Q: Does the spinner of FR-028 already exist in `scan repo`? → A: No. This feature adds it; `scan repo` is not changed.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Check whether an endpoint accepts hybrid ML-KEM (Priority: P1)

A platform engineer runs `torvon scan endpoint api.example.com` and learns, from the first line of the result, whether the endpoint accepts a hybrid ML-KEM key exchange, which group a current client negotiates, and what to change if it is classical only.

**Why this priority**: Key exchange is the part of the handshake exposed to traffic recorded today and decrypted later. It is also the part that can be fixed now, usually in the TLS terminator configuration, without code changes.

**Independent Test**: Against a local test server set up for each group in the key exchange taxonomy, the scan reports the class and severity that the taxonomy gives for that group.

**Acceptance Scenarios**:

1. **Given** an endpoint that accepts `X25519MLKEM768`, **When** it is scanned, **Then** the key exchange is reported as hybrid ML-KEM with informational severity.
2. **Given** an endpoint that accepts only X25519, P-256 or P-384 key exchange, **When** it is scanned, **Then** a high finding says no hybrid ML-KEM group is accepted and gives a one-sentence fix.
3. **Given** an endpoint that accepts TLS 1.2 RSA key transport, **When** it is scanned, **Then** a critical finding says so, whatever else the endpoint accepts.
4. **Given** any endpoint, **When** it is scanned, **Then** the result names the group negotiated by a client that offers the default groups of current browsers, separately from the groups the endpoint accepts.

---

### User Story 2 - Inventory the certificate chain (Priority: P1)

A security engineer scans an endpoint and gets the leaf certificate's key algorithm and size, signature algorithm, validity dates and the algorithms of the rest of the chain, as CBOM entries next to the key exchange.

**Why this priority**: Authentication is the second half of the handshake. Its migration is slower, but the inventory is needed now, and certificates already signed with ML-DSA must be recognized as post-quantum.

**Independent Test**: Against test servers presenting RSA-2048, ECDSA P-256 and ML-DSA-44 leaf certificates, each chain is reported with the right algorithms, and the ML-DSA chain produces no quantum-vulnerable finding.

**Acceptance Scenarios**:

1. **Given** a leaf certificate with an RSA or ECDSA key, **When** the endpoint is scanned, **Then** a medium finding names the algorithm and key size or curve.
2. **Given** a leaf certificate with an ML-DSA key, **When** the endpoint is scanned, **Then** it is reported as post-quantum with informational severity.
3. **Given** a chain that does not validate against the trust store in use, **When** the endpoint is scanned, **Then** the chain is still inventoried and its validation status is recorded, with no failure of the scan.
4. **Given** any certificate, **When** it is written to any output, **Then** the output contains metadata only and never the certificate bytes or any key material.

---

### User Story 3 - Know what was measured: edge or origin (Priority: P1)

A user scans a domain served through a CDN or reverse proxy and is told that the result describes that provider's edge, not the origin behind it, and how to measure the origin.

**Why this priority**: Without this, a domain behind a provider that already negotiates hybrid ML-KEM reports as ready while its origin connection stays classical. A false sense of readiness is worse than no scan.

**Independent Test**: For fixture certificates and response headers of each recognized provider, the terminator is identified with its evidence; for an unrecognized server, it is reported as unknown.

**Acceptance Scenarios**:

1. **Given** an endpoint whose certificate or response identifies a recognized CDN or proxy, **When** it is scanned, **Then** the result names the provider, the evidence, and a note that the origin was not measured.
2. **Given** an endpoint with no recognized provider evidence, **When** it is scanned, **Then** the terminator is reported as unknown, never guessed.
3. **Given** `--no-http-probe`, **When** an endpoint is scanned, **Then** no HTTP request is sent and the terminator is identified from the certificate only.

---

### User Story 4 - Scan many endpoints in CI (Priority: P2)

A team keeps a list of endpoints in a file and runs the scan after each deploy, failing the pipeline when an endpoint regresses to classical key exchange.

**Why this priority**: Turns a one-time check into a gate that keeps a migration from regressing.

**Independent Test**: A targets file with reachable, unreachable and invalid entries produces one result per valid target, the documented exit code, and the same output for the same server state.

**Acceptance Scenarios**:

1. **Given** `--targets file.txt`, **When** it is scanned, **Then** each line is one target, blank lines and `#` comments are ignored, and an invalid line is reported with its line number.
2. **Given** `--fail-on high` and an endpoint with a high finding, **When** the scan ends, **Then** the exit code is 1.
3. **Given** an unreachable target, **When** the scan ends, **Then** that target has status `unreachable` with the reason, the others are reported normally, and the exit code is 0 unless `--strict` is set.
4. **Given** two runs against servers in the same state, **When** their outputs are compared, **Then** they differ only in run metadata such as timestamps.

---

### Edge Cases

- A target given as a URL: scheme and path are ignored; the port is the URL's or 443.
- An IPv6 literal: accepted as `[addr]` or `[addr]:port`.
- An IP address target with no `--sni`: the handshake sends no SNI and the result says so.
- A host that resolves to several addresses: the addresses are sorted (IPv4 before IPv6, then by value), the first is probed and recorded, and the others are listed as not measured. The choice does not depend on the order the resolver returned.
- A server that closes the connection on an unknown group instead of answering: reported as not accepted, with the observed behaviour recorded.
- A server that requires a client certificate: the key exchange and server chain are still reported; the result notes that client authentication was requested.
- `--format sarif` with `scan endpoint`: refused with exit 2, because SARIF describes source files.
- More targets than the target limit: refused before any connection, naming the limit.
- A line of a targets file that cannot be parsed: reported with its line number, the target has status `invalid`, it is never probed, and it counts as not measured.
- An HTTP probe answered with a redirect or error: only the response headers are read; the redirect is not followed.

## Requirements *(mandatory)*

### Functional Requirements

**Targets and network behaviour**

- **FR-001**: `torvon scan endpoint` MUST accept one or more targets as arguments and/or `--targets FILE`. A target is a host name, IPv4 address or bracketed IPv6 address, with an optional port (default 443), or an `https://` URL.
- **FR-002**: The command MUST connect only to the targets given. It MUST NOT scan ports, expand address ranges, follow redirects to other hosts, or contact any other host, including for telemetry or updates.
- **FR-003**: `torvon scan repo`, `validate`, `rules` and `langs` MUST open no network connection. An automated test MUST fail if the repository scan code can reach the network code.
- **FR-004**: Each target MUST be probed with a bounded number of connections, sequentially, with a per-connection timeout (`--timeout`, default 5s). Targets MUST be probed in parallel up to `--concurrency` (default 4).
- **FR-005**: `--sni NAME` MUST set the server name for a single target. In a targets file, a line MAY carry `sni=NAME` after the target.
- **FR-006**: Unless `--no-http-probe` is set, the command MAY send one `HEAD /` request per target over an established connection, only to identify the terminator, and MUST read headers only.

**Key exchange**

- **FR-007**: The command MUST determine, for each target, whether it accepts each group in the probed set: `X25519MLKEM768`, `SecP256r1MLKEM768`, `SecP384r1MLKEM1024`, `MLKEM768`, `MLKEM1024`, `X25519`, `secp256r1`, `secp384r1`.
- **FR-008**: The command MUST record the group negotiated by a client offering the default groups of current browsers.
- **FR-009**: The command MUST determine which of TLS 1.0, 1.1, 1.2 and 1.3 the target accepts, and whether it accepts TLS 1.2 RSA key transport.
- **FR-010**: Each target MUST be classified by the taxonomy below. A target gets a key exchange finding for every row that applies; the conditions, which rows exclude one another and the order of the findings are FR-001 to FR-005 of spec 006.

| Class | Condition | Severity |
|---|---|---|
| RSA key transport | accepts TLS 1.2 (or lower) RSA key transport | critical |
| Classical only | accepts no ML-KEM group | high |
| Legacy protocol | accepts TLS 1.0 or 1.1 | medium |
| Hybrid ML-KEM | accepts a hybrid ML-KEM group | info |
| Pure ML-KEM | accepts `MLKEM768` or `MLKEM1024` and no hybrid group | info, with a note that some deployments require hybrid |

**Certificates**

- **FR-011**: The command MUST report, for the leaf and each chain certificate the server sends: subject, issuer, key algorithm and size or curve, signature algorithm, validity dates, and SHA-256 fingerprint.
- **FR-012**: An RSA, ECDSA or EdDSA leaf key MUST produce a medium finding. An ML-DSA or SLH-DSA key MUST be reported as post-quantum with informational severity. A publicly trusted leaf whose chain has a P-256 CA key MUST also get `cert-p256-issuer` (high) or `cert-p256-upper-ca` (medium), as FR-006 of spec 013 says. Weak keys and signatures in the chain and a chain that does not validate get the findings of FR-018 and FR-020 of spec 013.
- **FR-013**: Chain validation MUST use the system trust store, or `--ca-file` when given, and its result MUST be recorded without stopping the scan.
- **FR-014**: No output MAY contain certificate bytes, private or public key bytes, or any secret.

**Terminator**

- **FR-015**: The command MUST identify the TLS terminator as a recognized provider, or `unknown`, from certificate issuer and names and, when the HTTP probe runs, from response headers. Each identification MUST list its evidence.
- **FR-016**: When the terminator is a recognized CDN or reverse proxy, the result MUST state that the origin was not measured and how to scan it.
- **FR-016a**: When the provider is not identified, the result MUST say so, and that the origin may not have been measured if a CDN or load balancer is in front. It MUST NOT read as "no CDN".

**Output and exit**

- **FR-017**: Outputs MUST be `cbom` (default), `json`, `html` and `text`, with `--format` and `--out` as in `scan repo`. `sarif` MUST be refused with exit 2.
- **FR-018**: Every endpoint component MUST carry `torvon:source` = `network`, `torvon:endpoint` (host and port), and the address and SNI used.
- **FR-019**: Each target MUST have a status: `ok`, `unreachable`, `refused`, `timeout`, `tls-error` or `invalid`, with a reason.
- **FR-020**: Exit codes MUST be those of `scan repo`: 0 completed; 1 a finding at or above `--fail-on`, or, with `--strict`, a target not measured; 2 usage error, I/O error or internal failure.
- **FR-021**: For the same server state, output MUST be byte-identical except for run metadata. Targets are sorted by host, port and SNI.
- **FR-022**: Each finding MUST have a one-sentence fix that is true for every endpoint it applies to. The "Classical only" fix names both enabling TLS 1.3 and a hybrid ML-KEM group, since an endpoint without TLS 1.3 cannot accept any ML-KEM group.
- **FR-023**: No finding or output text MAY state regulatory requirements, deadlines, fines or quantum timelines.

### Key Entities

- **Target**: What the user asked to scan: host or address, port, SNI, origin line in the targets file.
- **Probe result**: For one target, the address used, protocol versions accepted, groups accepted, negotiated group, chain, terminator, status.
- **Key exchange finding**: The taxonomy class of a target, with severity and fix.
- **Certificate component**: One certificate's metadata, tied to its endpoint and position in the chain.
- **Terminator**: The provider identified as ending the TLS connection, with its evidence, or `unknown`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the taxonomy rows are reported with the right class and severity against the local test servers.
- **SC-002**: 0 false "hybrid ML-KEM" results against the test servers that accept only classical groups.
- **SC-003**: Scanning 100 reachable targets finishes in under 60 seconds with default settings on a typical connection.
- **SC-004**: 100% of CBOMs from `scan endpoint` validate with `torvon validate`.
- **SC-005**: 0 differences in the golden outputs of `scan repo` after this feature.
- **SC-006**: The architecture test proves `scan repo` cannot reach network code.

## Delivery Phases

The feature ships in two releases. Phase 1 is the smallest cut that answers the main question: does this endpoint accept hybrid ML-KEM, and what certificate does it present.

**Phase 0 — build gate (day 1).** Build the release matrix (Linux x86_64 musl static, Windows x86_64, plus a macOS build from source) with rustls and the aws-lc-rs provider, and measure the binary size increase. If a target does not build, decide the provider before any other work (see research R2).

**Phase 1 — complete handshake only (rustls).**

- In: FR-001 to FR-005, FR-007 for the groups rustls implements (each tested by offering that group alone and checking whether the handshake completes), FR-008, FR-010 for the rows "Classical only", "Hybrid ML-KEM" and "Pure ML-KEM", FR-011 to FR-014, FR-015 and FR-016 from certificate evidence only (issuer and names, no HTTP request), FR-017 with `cbom`, `json` and `text`, FR-018 to FR-023, FR-026, FR-027 and FR-028.
- User stories: US1 scenarios 1, 2 and 4; US2 complete; US3 scenarios 1 and 2 from the certificate; US4 complete.
- US3 stays in Phase 1 because a CDN edge that negotiates hybrid ML-KEM would otherwise read as ready while the origin is not measured. Issuer-based detection is a data table, not a new engine.
- The hybrid offer already carries a key share of about 1.2 KB, so the ClientHello spans more than one packet. Phase 1 therefore tests the large-ClientHello path without the hand-built engine (FR-027).

**Phase 2 — first-reply engine and terminator.**

- In: the hand-built ClientHello probe (research R1a), FR-009 (TLS 1.0/1.1 and TLS 1.2 RSA key transport), the taxonomy rows "RSA key transport" and "Legacy protocol", FR-006 (the `HEAD /` probe, adding header evidence to FR-015), and `html` output.
- User stories: US1 scenario 3; US3 scenario 3 and header evidence.

**Requirements added for the phased delivery**

- **FR-026**: A check the running version does not perform MUST appear in every output as `not-measured` for that target, never as passed or absent. In Phase 1 this covers TLS 1.0/1.1, whether TLS 1.2 is accepted (whether TLS 1.3 is accepted is inferred from the handshakes), TLS 1.2 RSA key transport. `X25519Kyber768Draft00` is never probed and is always listed as not measured. The text output MUST list the checks not measured.
- **FR-027**: When an offer containing only a hybrid ML-KEM group ends in a connection reset or timeout, while an offer of X25519 alone completes, the result MUST record this as a transport failure of the large ClientHello, distinct from a refusal by TLS alert, with severity high and a fix pointing at middleboxes in the path (load balancer, WAF, TLS inspection).
- **FR-028**: The command MUST show progress with a spinner. `scan repo` has none today, so this feature adds it (module `tty_progress.rs`, chosen in `commands/progress_choice.rs`) and leaves `scan repo` unchanged. It is fed by progress events of the endpoint scan, which carry counts and fixed names only. `scan endpoint` has its own `-v/--verbose` flag with the same meaning as in `scan repo`:
  - One line on standard error, redrawn in place with `\r` and padded with spaces, with no ANSI sequences. Frames are braille (`⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`) on Linux, macOS and Windows Terminal, and `| / - \` on the classic Windows console, updated about every 80 ms on its own thread.
  - The first frame is drawn at once, before targets are resolved. Stage texts: `reading N targets`, then `[i/N] host:port · probe k/K: <probe> · 1.2s`, with the count never going backwards when targets finish out of order.
  - The line is erased before any other output (report on standard output, summary or error on standard error), so no spinner remains in the scrollback.
  - Shown only when standard error is a terminal. Hidden with the global `-q/--quiet`, with `-v/--verbose` (which prints the same events as plain lines through the existing stderr sink), when `CI` or `GITHUB_ACTIONS` is set, or when standard error is redirected.
  - Standard output and the exit code stay byte-identical with and without the spinner (FR-021).

## Out of Scope

- Probing `X25519Kyber768Draft00`: a draft group replaced by `X25519MLKEM768`. It is listed as not measured.
- STARTTLS (SMTP, IMAP, LDAP, PostgreSQL) and non-TLS protocols such as SSH and IPsec.
- Cipher suite enumeration beyond what the key exchange taxonomy needs.
- Client certificate authentication, proxies (HTTP CONNECT) and custom trust per target.
- Address ranges, probing every address behind a name, and target discovery from Kubernetes or cloud APIs.
- Active vulnerability testing of any kind.
- Fix hints specific to a CDN, load balancer or web server.
- Correlating endpoints with source findings.

## Assumptions

- The TLS stack used for complete handshakes supports `X25519MLKEM768`, `SecP256r1MLKEM768`, `SecP384r1MLKEM1024`, `MLKEM768`, `MLKEM1024`; this is checked group by group in the build gate, and any group it cannot offer moves to the first-reply probe. ML-DSA certificates are inventoried from the bytes the server sends, whether or not the stack can validate them. Protocol versions below TLS 1.2 are detected from the server's first reply, without completing a handshake.
- "Default groups of current browsers" means `X25519MLKEM768`, `X25519`, `secp256r1`, `secp384r1`, in that order. The list is data and is updated in releases.
- The recognized providers list starts with large CDNs and cloud load balancers, and is data, updated in releases.
- The target limit is 10,000 per run.
- `scan endpoint` is useful only where the user is allowed to connect to the targets; the docs say so.
