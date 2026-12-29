# Feature Specification: Judge the whole chain and the negotiated group of an endpoint

**Feature Branch**: `feature/013-p256-ca-chain`

**Created**: 2026-12-29

**Status**: Accepted

**Baseline**: `torvon 0.2.0 (7ca64f5) cyclonedx-1.6 rules-316`

**Input**: Browser and operating system vendors announced that they will stop trusting public certificate authorities (CAs) whose key is ECDSA P-256. `torvon scan endpoint` reads the whole chain and judges only the leaf. It must say when the chain depends on a P-256 CA. It must also give a finding for four things it already measures and leaves unjudged: an ML-KEM group that is accepted but not negotiated, an RSA key under 2048 bits, a certificate signed with MD5 or SHA-1, and a chain that does not validate.

## Baseline result

Two local servers, with chains made by OpenSSL. Both leaves carry the policy identifier of a public certificate.

| Chain | Sent by the server | Findings in 0.2.0 about the certificate |
|---|---|---|
| A: P-256 leaf, P-256 intermediate, P-384 root | leaf, intermediate | `cert-classical-key` (medium) |
| B: P-384 leaf, P-384 intermediate, P-256 root | leaf, intermediate | `cert-classical-key` (medium) |

- Nothing sets chain A apart from a chain with no P-256 CA. The text report shows the leaf only; `json` has the curve of the intermediate.
- In chain B the P-256 key is never sent. The output already has its trace: the intermediate is signed with `ecdsa-with-sha256`.

Three more local servers, each with one certificate:

| Certificate | Shown by 0.2.0 | Finding about the certificate |
|---|---|---|
| RSA-1024 key | `rsa 1024` | `cert-classical-key` (medium), as for RSA-4096 |
| Signed with SHA-1 | `rsa-pkcs1-sha1`, verdict `not-verifiable` with `--ca-file`, `untrusted-issuer` without it | `cert-classical-key` (medium) |
| Expired | verdict `invalid (expired)` | `cert-classical-key` (medium) |

By reading the code: a target that accepts a hybrid group and negotiates X25519 with the browser offer gets only `kx-hybrid-mlkem` (informational). `classify` does not look at the negotiated group.

## Terms

- **CA key**: the key that signed a certificate of the chain. The key of the leaf is not one.
- **Issuer key**: the CA key that signed the leaf.
- **Upper CA key**: any other CA key on the way from the leaf to a root.
- **Browser offer**: the handshake that offers the groups of current browsers (FR-008 of spec 005).
- **Chain verdict**: the result of the validation against the trust store in use (FR-013 of spec 005).
- **Public certificate**: one issued under the CA/Browser Forum Baseline Requirements (BR), the rules for CAs that browsers trust by default.

## Clarifications

### Session 2026-12-29

The maintainer accepted every answer below on 2026-12-29.

- Q: How is a public CA told from a private one? → A (accepted by the maintainer): By the leaf only, with the CA/Browser Forum reserved TLS policy identifiers (DV, OV, IV and EV). Without one there is no P-256 finding, and the output still shows the CA key algorithm and says that the CA was not identified as public. It never says "private". A private CA that copies an identifier gives a false alarm, documented as a known limit.
- Q: Why not use the chain verdict? → A (accepted by the maintainer): The system store may hold private roots, `--ca-file` replaces it, and a store that has dropped a P-256 root makes the affected chain `untrusted-issuer`. The verdict would hide the case this feature looks for.
- Q: Why not ship a list of public roots? → A (accepted by the maintainer): It would go out of date between releases, and fetching one breaks the rule that the command connects only to its targets.
- Q: How is a root found when the server does not send it? → A (accepted by the maintainer): By the signature. Under the BR a P-256 key signs with ECDSA and SHA-256, and a P-384 key with SHA-384 (7.1.3.2.2). This is used only when public trust is indicated and the signing certificate was not sent.
- Q: One finding or two? → A (accepted by the maintainer): Two rules, at most one per target. If the issuer key is P-256, every path has it and the leaf must be replaced. If only an upper CA key is, a client may find another path through a cross-signed certificate.
- Q: Which severity does a P-256 CA key get? → A (accepted by the maintainer): `high` for the issuer key and `medium` for an upper CA key, so `--fail-on high` fails for a P-256 issuer.
- Q: Where is the manual comparison on public sites recorded? → A (accepted by the maintainer): Nowhere in the repository. The outcome is told to the maintainer only; no spec or document holds it.
- Q: Which severity does an ML-KEM group that is accepted and not negotiated get? → A (accepted by the maintainer): `high`, the severity of `kx-classical-only`.
- Q: What if the leaf is P-256 too? → A (accepted by the maintainer): Its key plays no part. It keeps `cert-classical-key`, and the new finding is added when a CA key is P-256.
- Q: Can the text give the vendors' dates? → A (accepted by the maintainer): No. `CLAUDE.md` forbids deadlines in code, rules, reports and docs, dates change between releases, and the references lead to the current ones.
- Q: Does moving to P-384 solve the quantum risk? → A (accepted by the maintainer): No, and the recommendation says so. P-384 and RSA are quantum-vulnerable as well.
- Q: Is `kx-hybrid-mlkem` removed when the browser offer negotiates a classical group? → A (accepted by the maintainer): No. The group is accepted, and one condition does not hide another (FR-003 of spec 006). The new finding is added, with the severity of `kx-classical-only`, because the exposure of that connection is the same.
- Q: Why is a small RSA key a rule of its own, and critical? → A (accepted by the maintainer): A class of the endpoint taxonomy has one severity. `scan repo` gives critical to RSA under 2048 bits, and the same key must not look better on a server.
- Q: Are a weak key and a weak signature judged in a private chain? → A (accepted by the maintainer): Yes. They are weak whoever issued them.
- Q: Is the signature of a root judged? → A (accepted by the maintainer): No. A client trusts a root because it is in its store, not because of its signature.
- Q: When is an untrusted issuer a finding? → A (accepted by the maintainer): Only when public trust is indicated or `--ca-file` was given. Otherwise an internal CA that is not in the store of the scanning machine would raise a false alarm.
- Q: When is a name mismatch a finding? → A (accepted by the maintainer): Only when a server name was sent. An IP address scanned without `--sni` says nothing about the names clients use.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Learn that the issuer has a P-256 key (Priority: P1)

A platform engineer scans a public site and learns that its certificate was issued by a CA with a P-256 key, and that it needs a certificate from another CA key.

**Why this priority**: Clients that drop P-256 CAs reject the site, whatever its own key is. Only a new certificate fixes it.

**Independent Test**: Scan a local server with chain A and compare the findings with FR-006.

**Acceptance Scenarios**:

1. **Given** a leaf with a reserved policy identifier and a P-256 issuer that is sent, **When** it is scanned, **Then** there is one `cert-p256-issuer` finding, high, and its fix asks for a certificate from a chain without P-256 CA keys.
2. **Given** the same leaf sent alone, signed with ECDSA and SHA-256, **When** it is scanned, **Then** the finding is the same and the evidence is `signature-algorithm`.
3. **Given** an RSA or P-384 leaf under a P-256 issuer, **When** it is scanned, **Then** it has the finding.
4. **Given** a P-256 leaf under P-384 or RSA CAs only, **When** it is scanned, **Then** it has `cert-classical-key` and neither new finding.
5. **Given** any of these findings, **When** its recommendation is read, **Then** it says that P-384 and RSA are not post-quantum.

---

### User Story 2 - Learn that a CA above the issuer has a P-256 key (Priority: P2)

The same engineer scans a site whose issuer is P-384 and whose root is P-256, and learns that some clients may not find a trusted path.

**Why this priority**: The effect depends on the paths each client knows, so the result is less certain.

**Independent Test**: Scan a local server with chain B and compare the findings with FR-006.

**Acceptance Scenarios**:

1. **Given** chain B, **When** it is scanned, **Then** there is one `cert-p256-upper-ca` finding, medium, with evidence `signature-algorithm`.
2. **Given** a chain with a P-256 issuer and a P-256 root, **When** it is scanned, **Then** there is only `cert-p256-issuer`.

---

### User Story 3 - Not be alarmed about an internal CA (Priority: P1)

An engineer scans an internal service whose certificate comes from the company's own P-256 CA. The report shows the key and gives no finding for it.

**Why this priority**: A false alarm here would make teams replace internal CAs for no reason. Chrome states that locally trusted private CAs are not affected.

**Independent Test**: Scan a local server with chain A made without the policy identifier.

**Acceptance Scenarios**:

1. **Given** a P-256 issuer and a leaf with no reserved policy identifier, **When** it is scanned, **Then** there is neither new finding, and the result says that the CA key is ECDSA P-256 and that the CA was not identified as public.
2. **Given** the same server and `--ca-file` with its root, **When** it is scanned, **Then** the result is the same.
3. **Given** a P-384 or RSA issuer and a leaf with no reserved policy identifier, **When** it is scanned, **Then** the result shows that key and says that the CA was not identified as public.

---

### User Story 4 - Learn that ML-KEM is accepted but not used (Priority: P1)

An engineer enabled a hybrid group and scans the endpoint. It accepts the group when it is the only one offered, but picks X25519 from the browser offer. The report says so.

**Why this priority**: The endpoint reads as ready while the traffic of browsers stays exposed to harvest-now-decrypt-later.

**Independent Test**: Replay the answers of a server that accepts `X25519MLKEM768` and negotiates X25519 with the browser offer.

**Acceptance Scenarios**:

1. **Given** that server, **When** it is scanned, **Then** it has `kx-hybrid-mlkem` and `kx-mlkem-not-negotiated` (high), and its summary line does not read only `hybrid`.
2. **Given** a server that accepts only `SecP256r1MLKEM768` among the ML-KEM groups, which the browser offer does not have, **When** it negotiates a classical group, **Then** it has the finding.
3. **Given** a server that negotiates `X25519MLKEM768`, or one whose browser offer did not complete, **When** it is scanned, **Then** it does not have the finding.

---

### User Story 5 - Learn that the chain is weak or not valid (Priority: P2)

An engineer scans an endpoint with a small RSA key, a SHA-1 signature or a chain that does not validate, and gets a finding that `--fail-on` can act on.

**Why this priority**: The facts are already in the output. What is missing is the judgment.

**Independent Test**: Scan local servers with each row of FR-018 and FR-020, and compare the findings.

**Acceptance Scenarios**:

1. **Given** an RSA-1024 leaf, **When** it is scanned, **Then** it has `cert-weak-key` (critical) and `cert-classical-key`.
2. **Given** a leaf signed with SHA-1, **When** it is scanned, **Then** it has `cert-weak-signature` (high).
3. **Given** a root signed with SHA-1 that the server sends, over a chain signed with SHA-256, **When** it is scanned, **Then** it does not have `cert-weak-signature`.
4. **Given** an expired leaf, **When** it is scanned, **Then** it has `cert-expired` (high).
5. **Given** an internal chain, the system store and no `--ca-file`, **When** its verdict is `untrusted-issuer`, **Then** there is no finding about it. **Given** `--ca-file` with another root, **Then** it has `cert-untrusted-issuer` (medium).
6. **Given** an IP address with no `--sni`, **When** the verdict is `name-mismatch`, **Then** there is no finding about it.

---

### Edge Cases

- The leaf sent twice, or sent certificates that do not lead from the leaf by issuer and subject: listed, and not a CA key of the chain.
- A sent CA with the name of the signer and another key identifier: not a CA key of the chain, and the signer counts as not sent.
- Two sent certificates with the subject and key of the same CA (a cross-sign): both ways are followed. Each certificate is visited once, so a loop ends.
- A self-signed certificate served as the leaf: no P-256 finding. FR-020 applies to it, and so does `cert-weak-key`. `cert-weak-signature` does not, because it is self-issued.
- A P-256 root sent by the server: evaluated as an upper CA key.
- An issuer that was sent with a P-384 key, over a certificate signed with ECDSA and SHA-256: the key that was sent decides.
- A leaf that cannot be read, or an elliptic curve key with explicit parameters: `not-measured`, with no finding.
- An expired chain, or one whose verdict is `untrusted-issuer`: its CA keys are evaluated as in any other.
- A chain with two problems of FR-020, such as an expired leaf with a wrong name: the verdict has one reason, so there is one finding. The docs say that fixing it may show another.
- A wrong clock on the scanning machine: the chain may read as expired. The docs say so.
- An RSA key whose size could not be read, or RSA-PSS with its hash in the parameters: no finding of FR-018.
- A name that leads to several servers: each offer may reach another one, so the negotiated group may come from a server that does not accept ML-KEM. The fix is true for both cases.
- A CDN in front: the finding is about the certificate at the edge, and the note on the origin applies as today.
- A server that holds an ECDSA and an RSA certificate: only the chain it served is evaluated.

## Requirements *(mandatory)*

### Functional Requirements

**What is measured**

- **FR-001**: The scan MUST open no new connection and contact no other host. It uses the chain it already reads.
- **FR-002**: Public trust MUST be `indicated` when the certificate policies of the leaf hold one of the reserved TLS identifiers of the CA/Browser Forum, matched exactly: DV `2.23.140.1.2.1`, OV `2.23.140.1.2.2`, IV `2.23.140.1.2.3` or EV `2.23.140.1.1`, and `not-indicated` otherwise. No other identifier, trust store or name counts.
- **FR-003**: The CA keys MUST be found by following issuer to subject from the leaf through the certificates sent. Names are compared as encoded in the certificate, before the text is cleaned and shortened for output. When a certificate has an Authority Key Identifier and a candidate has a Subject Key Identifier, the two key identifiers MUST also match; a CA with the same name and another key is not followed.
- **FR-004**: A CA key is P-256 when:
  1. the certificate of that CA was sent and its key is ECDSA on P-256 (evidence `certificate`); or
  2. it was not sent, public trust is `indicated`, and the certificate it signed has the signature algorithm `ecdsa-with-sha256` (evidence `signature-algorithm`).
- **FR-005**: The result MUST be one of: `issuer`; `upper-ca`, when the issuer key is not known to be P-256 and an upper one is; `not-found`; `not-measured`. When no P-256 key was found and the issuer key is unknown, or the curve of a sent CA certificate cannot be read, it is `not-measured`. A leaf that cannot be read is `not-measured`; a self-issued leaf has no CA key and is `not-found`. `not-found` means that none was seen, and no text may turn it into "no P-256 CA" or `OK`.

**Findings**

- **FR-006**: When public trust is `indicated`, a target MUST get at most one of:

  | Rule id | Condition | Severity |
  |---|---|---|
  | `cert-p256-issuer` | result `issuer` | high |
  | `cert-p256-upper-ca` | result `upper-ca` | medium |

- **FR-007**: The finding MUST NOT depend on the leaf key, the chain verdict, `--ca-file` or the dates of the certificate. `cert-classical-key` and `cert-post-quantum-key` MUST NOT change.
- **FR-008**: The texts MUST be data in the taxonomy, as those of the other classes:

  | | `cert-p256-issuer` | `cert-p256-upper-ca` |
  |---|---|---|
  | Title | Certificate issued by a P-256 CA | P-256 CA above the issuer |
  | Why | Several browser vendors have announced the end of trust in public CAs with ECDSA P-256 keys, and a browser that applies it rejects this certificate. | Browser and operating system vendors have announced the end of trust in public CAs with ECDSA P-256 keys, and a client that applies it needs another path to a trusted root. |
  | Fix | Ask the CA or the provider that manages the certificate for a new one from a chain with no P-256 CA key, and install it with the intermediates that come with it. | Ask the CA or the provider that manages the certificate for a chain with no P-256 CA key, and install it. |
  | Note | P-384 and RSA CA keys keep these clients connecting but are not post-quantum. | the same |

  Both have the references listed under Sources for Chrome, Microsoft and Apple.
- **FR-009**: In the CBOM, the finding MUST be on the component of the leaf, which is what gets replaced, marked `vulnerable` with family `elliptic-curve`.
- **FR-010**: No text MAY give a date for the end of trust, say that a site is blocked today, or present a change of curve as protection against a quantum computer.

**ML-KEM accepted and not negotiated**

- **FR-016**: A target MUST get `kx-mlkem-not-negotiated` (high) when it accepts a hybrid or pure ML-KEM group and the browser offer completed with a classical group. It does not remove another finding. In the CBOM it is on the TLS component, marked `vulnerable` with family `elliptic-curve`.
- **FR-017**: In `text`, the finding MUST mark the `negotiated` line. The summary MUST say that ML-KEM is accepted and not negotiated: in the key exchange column of `text` and in the `Negotiated group` column of `html`.

**Weak keys and signatures**

- **FR-018**: The certificates that the way of FR-003 reaches, leaf included, MUST be judged, whatever the public trust:

  | Rule id | Condition | Severity |
  |---|---|---|
  | `cert-weak-key` | the key of one of them is RSA under 2048 bits | critical |
  | `cert-weak-signature` | one of them, not self-issued, is signed with `rsa-pkcs1-md5`, `rsa-pkcs1-sha1` or `ecdsa-with-sha1` | high |

- **FR-019**: Each gives at most one finding per target, on the component of the first certificate that has the problem, leaf first. Both are marked `vulnerable`, with the family of the key, or of the algorithm that signed.

**Chain that does not validate**

- **FR-020**: The chain verdict MUST give at most one finding:

  | Rule id | Verdict reason | Also required | Severity |
  |---|---|---|---|
  | `cert-expired` | `expired` | nothing | high |
  | `cert-name-mismatch` | `name-mismatch` | a server name was sent | high |
  | `cert-bad-signature` | `bad-signature` | no certificate on the way of FR-003 has an RSA key under 2048 or over 8192 bits, because the verifier rejects correct signatures made with one | high |
  | `cert-untrusted-issuer` | `untrusted-issuer` | public trust `indicated`, or `--ca-file` given | medium |

  Any other verdict gives none. These findings are on the leaf component and marked `not-flagged`.

- **FR-021**: The texts of FR-016, FR-018 and FR-020 MUST be data in the taxonomy:

  | Rule id | Title | Why | Fix |
  |---|---|---|---|
  | `kx-mlkem-not-negotiated` | ML-KEM accepted but not negotiated | With an offer modelled on a browser's, the connection used a classical group, so recorded traffic is exposed to harvest-now-decrypt-later. | Enable X25519MLKEM768 on every server behind this name and put it before the classical groups in the TLS terminator configuration. |
  | `cert-weak-key` | RSA key under 2048 bits in the chain | A key of this size is weak today, apart from the quantum risk. | Replace the certificate that has this key with one of at least 2048 bits, and plan a move to a post-quantum signature key. |
  | `cert-weak-signature` | Certificate signed with MD5 or SHA-1 | Collisions are practical for these hashes, so a signature made with them is weak today, apart from the quantum risk. | Replace the certificate with one signed with SHA-256 or stronger. |
  | `cert-expired` | Certificate outside its validity period | Clients reject a chain with a certificate that is expired or not yet valid. | Renew the certificate of the chain that is outside its validity period, and check the renewal process. |
  | `cert-name-mismatch` | Certificate does not name the host | Clients reject a certificate that does not have the name they asked for. | Install a certificate that has the server name, or correct the server that answers for it. |
  | `cert-bad-signature` | Signature in the chain does not verify | Clients reject a chain with a signature that does not verify. | Install the certificate again with the intermediates its CA issued it with. |
  | `cert-untrusted-issuer` | Chain does not lead to a trusted root | No path was found from the certificates sent to a root of the trust store in use. | Install the intermediates that the CA supplied, and check that the trust store in use has the root. |

**Output**

- **FR-011**: The leaf component MUST carry `torvon:public-trust`, `torvon:p256-ca` (the result of FR-005) and, when a P-256 key was found, `torvon:p256-ca-evidence`. `json` MUST have the same facts. They are additions: the contract version stays `1`.
- **FR-012**: In `text`, the Certificate group MUST have a `ca key` line after `chain`, and `html` MUST say the same under the chain table. The line has the severity of the finding when there is one, and never `OK`. `, seen in a signature` is added to the words for `issuer` and `upper-ca` only when the evidence is `signature-algorithm`. When public trust is `indicated`:

  ```text
      ca key         P-256, the issuer of the certificate                        HIGH
      ca key         P-256 above the issuer, seen in a signature                 MEDIUM
      ca key         no P-256 key seen in the chain that was sent
      ca key         not measured
  ```

  When public trust is `not-indicated`, the line shows the key of the issuer, whatever its algorithm, or of a P-256 CA above it, and has no marker:

  ```text
      ca key         ecdsa P-256 (issuer), CA not identified as public
      ca key         rsa 4096 (issuer), CA not identified as public
      ca key         ecdsa P-256 (above the issuer), CA not identified as public
      ca key         issuer not sent, CA not identified as public
      ca key         none (self-issued certificate), CA not identified as public
  ```

  A leaf that cannot be read gives `not measured`.

- **FR-013**: The marker of the `key` line MUST come only from findings about the leaf key: `cert-classical-key`, `cert-post-quantum-key`, and `cert-weak-key` when the leaf has the weak key. The most severe one is shown. The `signature` line is marked by `cert-weak-signature` when the leaf has the weak signature, and the `chain` line by a finding of FR-020 or by a weak key or signature above the leaf. Neither line ever reads `OK`.
- **FR-014**: The list of what is not measured MUST replace "Certificates other than the leaf, and leaf keys such as DSA, get no finding." by what is still true, and add: paths a client may build with certificates the server did not send, and a second certificate the server may hold for other clients.
- **FR-015**: `docs/reference/scan-endpoint.mdx` and `docs/reference/cbom-format.mdx` MUST describe every new rule, the properties, how public trust is decided and that it is evidence, not proof. The known limit MUST be stated there and in `corpus/endpoint/README.md`: a private CA that puts a reserved identifier in its certificates is taken as public and gets a false alarm. The sentence that says the rest of the chain is not judged MUST be corrected, and so must FR-012 of spec 005 where it defines the certificate findings, the rule ids in `specs/005-scan-endpoint/contracts/cbom-properties.md`, FR-001, FR-012 and FR-013 of spec 006, and what `docs/guides/endpoints-in-ci.mdx` says makes `--fail-on high` fail.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Each row of FR-006, FR-018 and FR-020, FR-016, each evidence of FR-004 and each result of FR-005 has a passing positive case, and each rule a passing negative one.
- **SC-002**: 0 P-256 findings on chains without a reserved policy identifier, and 0 `cert-untrusted-issuer` findings on them without `--ca-file`.
- **SC-003**: For every existing endpoint test, no present finding disappears or changes, and a new one appears only where its condition holds. In phase 1 the golden files change only by FR-011, FR-012 and FR-014; in phase 2, also by FR-013, FR-014 and FR-017, and by the new findings of the report fixtures.
- **SC-004**: 100% of the CBOMs pass `torvon validate`.
- **SC-005**: On at least five public sites with P-256 and P-384 issuers, a manual comparison with `openssl s_client -showcerts` finds no wrong result. No file of the repository records the sites or the results.

## Delivery Phases

The phases are built in this order, each with its documentation, and ship together in one pull request.

1. **P-256 CA keys**: User Stories 1 to 3, FR-001 to FR-012, and FR-013 to FR-015 for what it adds.
2. **The other findings**: User Stories 4 and 5, FR-016 to FR-021, and FR-013 to FR-015 for the rest.

FR-001 and FR-010 apply to both.

## Out of Scope

- Looking up the root in the trust store, or building every path a client could.
- A list of affected CAs, and asking a CA, a CT log or a vendor about a certificate.
- Revocation, and a warning for a certificate that is about to expire.
- Every reason why a chain does not validate: the verdict has the first one.
- Certificate files in a repository, and the code or Terraform that requests a certificate.
- Client certificates and protocols other than TLS.

## Assumptions

- The policy identifier is evidence, not proof: a private CA can copy it. That gives a false alarm, not a missed case.
- A public certificate without the identifier breaks the BR. It would be shown as a fact without a finding.
- Names and key identifiers link the certificates, and no signature is checked. A valid chain verdict does not say which sent certificate signed which: a server may send a CA with the same name and another key and still be `valid`. Without both key identifiers the name alone links, which can report the key of a CA that did not sign.
- `x509-parser`, already a dependency, reads certificate policies. No new dependency is needed.
- The findings of FR-020 need to know whether `--ca-file` was given. `TrustSource` exists and no output records it, so the plan decides how it reaches the findings.
- Tests make their certificates at run time. None is committed.
- Seven of the new rules are high or critical, so a pipeline with `--fail-on high` can start to fail after an update. The release notes say so.

## Sources

Read on 2026-12-29, except where noted.

- Chrome: [Keeping HTTPS connections safe in Chrome](https://blog.google/security/keeping-https-connections-safe-in-chrome/). Covers chains to a root of the Chrome Root Store, and leaves out P-256 roots and intermediates of locally trusted private PKIs. Read from a copy of 2026-12-28.
- Chrome Root Program: [post to the CCADB public list](https://groups.google.com/a/ccadb.org/g/public/c/E4M_IG6VT_o) on certificate chains with P-256 CA keys. Covers every CA certificate of a chain to a Chrome Root Store root, cross-certificates included, and not the subscriber key. Only the opening message was read.
- Microsoft: [Trusted Root Program announcements](https://github.com/TrustedRootProgram/Program-Requirements/blob/main/Announcements.md). Covers P-256 root certificates, in Windows and in Edge. It does not mention intermediates, so a P-256 issuer under a P-384 root is not covered by that text alone. The [Edge announcement](https://blogs.windows.com/msedgedev/2026/12/04/post-quantum-certificate-changes-coming-to-microsoft-edge/) covers any CA of the chain (read from a copy of 2026-12-28).
- Apple: [Root Program policy](https://github.com/apple/apple-root-program/blob/main/policy.md), section 1.7.1. Covers every P-256 CA certificate in the program, whatever the key of the subscriber certificate.
- CA/Browser Forum: [TLS Baseline Requirements](https://github.com/cabforum/servercert/blob/main/docs/BR.md) 2.3.2 (3-Dec-2026), sections 7.1.2.7.9, 7.1.3.2.2 and 7.1.6.1. The four identifiers of FR-002 were checked against this version on 2026-12-29.
- The servers of the baseline: made with OpenSSL and scanned with the baseline version.
- Severity of a small RSA key and of a weak signature hash: the rules `rsa-key-size-java` and `signature-weak-hash-java`.
- Collisions: [SHAttered](https://shattered.io/) for SHA-1, and [RFC 6151](https://www.rfc-editor.org/rfc/rfc6151) for MD5.
