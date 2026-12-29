# Research: Judge the whole chain and the negotiated group of an endpoint

Checked against the code at `7a0b648`, x509-parser 0.18.1 and rcgen 0.14. The clarifications of the spec are taken as accepted.

## D-01: Where the chain is linked

- **Decision**: `torvon-endpoint` links the chain where it already reads the certificates (`probe_tally`, at most 16), in a new module `chain_path.rs`. `ProbeResult` gets `chain_path`: the positions reached from the leaf, leaf first, each with whether it is self-issued and whether its signer was sent.
- **Rationale**: FR-003 compares names as encoded. The DER is dropped after the tally, so the link must be made there. `X509Name::as_raw` gives the encoded name.
- **Rules of the walk**: from the leaf, follow every sent certificate whose subject equals the issuer of the current one. When the current certificate has an Authority Key Identifier and a candidate has a Subject Key Identifier, they must match, or the candidate is not followed (checked with 0.2.0: a same-named CA with another key gives a `valid` chain). Visit each position once. A certificate with the SHA-256 of the leaf is skipped. A certificate that is not self-issued, with no other sent certificate for its issuer, has a signer that was not sent.
- **Alternatives**: keeping the raw names in `CertificateInfo` (keeps server bytes longer and spreads the walk over three consumers); linking by the sanitised text (cut at 256 characters, two names could match).

## D-02: Public trust

- **Decision**: a module `public_trust.rs` reads the certificate policies of the leaf (`ParsedExtension::CertificatePolicies`) and compares the four identifiers of FR-002. A leaf that cannot be read is `not-indicated`.
- **Rationale**: no new dependency.
- **Checked**: the four identifiers against the Baseline Requirements 2.3.2 (3-Dec-2026), sections 7.1.6.1 and 7.1.2.7.9, on 2026-12-29. Section 7.1.2.7.9 requires exactly one of them in a subscriber certificate.
- **Accepted by the maintainer**: the leaf alone decides. A private CA that copies an identifier is a known limit, written in the docs and in `corpus/endpoint/README.md`.

## D-03: The P-256 result

- **Decision**: `p256_ca.rs` gives each CA key one of `p256(certificate)`, `p256(signature-algorithm)`, `other` or `unknown`, then folds them into the result of FR-005.

| CA key | State |
|---|---|
| Sent, ECDSA on P-256 | `p256(certificate)` |
| Sent, any other named key | `other` |
| Sent, elliptic curve without a named curve | `unknown` |
| Not sent, public, `ecdsa-with-sha256` | `p256(signature-algorithm)` |
| Not sent, RSA signature | `other` |
| Not sent, public, `ecdsa-with-sha384` or `-sha512` | `other` |
| Not sent, anything else | `unknown` |

The result is `issuer` when an issuer key is P-256; else `upper-ca` when another is; else `not-measured` when the issuer key, or the curve of a sent CA certificate, is `unknown`; else `not-found`. A self-issued leaf has no CA key: `not-found`. An empty or unreadable leaf: `not-measured`. When both evidences support the result, `certificate` is written.

## D-04: How `--ca-file` reaches the findings

- **Decision**: `Scanner` gets `trust: TrustSource`, set by `torvon-scan` from `TrustAnchors::source()`, and copied into `ProbeResult.trust_source`.
- **Rationale**: every consumer of findings already takes the `ProbeResult`; `findings_of` and `to_cbom` keep their signatures. No output records it.
- **Alternatives**: a parameter of `findings_of` (changes the report, CBOM and exit code callers); a field of the `Completed` outcome (the source is a fact of the run, not of one handshake).

## D-05: Shape of the certificate findings

- **Decision**: `TargetFindings.certificate` becomes a list. Each entry holds the class, the position of the certificate, the family that marks it vulnerable (or none) and the line it is about: `leaf-key`, `ca-key`, `leaf-signature` or `chain`.
- **Rationale**: FR-013 needs to mark one line per fact, and the CBOM needs the component. `torvon-endpoint` decides; `torvon-report` only renders.
- **Consequence in phase 1**: the `key` line takes today the first certificate finding. It must take `leaf-key` only, or `cert-p256-issuer` would mark it.

## D-06: Where the spec and the code did not meet

The spec now states each of these decisions.

| Point | Decision |
|---|---|
| FR-012 writes "seen in a signature" for `upper-ca`, but the root may have been sent | The words follow the evidence: `, seen in a signature` is added to either line only for `signature-algorithm` |
| FR-017 names a key exchange column in `html`, which has none | The `Negotiated group` cell of the HTML summary gets `, ML-KEM accepted and not negotiated` |
| FR-008 gives no `row` (the `class` field of `json`) | Given in [contracts/findings.md](contracts/findings.md) |
| SC-005 asked for a record of public sites in this file | Accepted by the maintainer: no file of the repository records it; SC-005 was rewritten |

## D-07: Tests

- **Parsing and linking**: certificates made at run time. rcgen writes the policy identifiers as a custom extension. RSA-1024 and SHA-1 signatures cannot be made by rcgen with `aws_lc_rs`, so those use hand-built DER, as `tests/it/der` does today.
- **Findings**: cases in `corpus/endpoint/certificate/`, at least one positive and one negative per rule. A case states facts (keys, sizes, signatures, path, public trust, verdict, server name, trust source), never certificate bytes.
- **End to end**: the test server gets the chains A and B, with and without the policy identifier, in a new file, and an expired leaf. Its existing chains have no identifier, so existing tests gain no finding.
- **ML-KEM not negotiated**: replayed answers in `corpus/endpoint/probe/`, as the spec's independent test says.
