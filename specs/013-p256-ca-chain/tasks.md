# Tasks: Judge the whole chain and the negotiated group of an endpoint

**Input**: `specs/013-p256-ca-chain/`: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md) (D-01 to D-07), [data-model.md](data-model.md), [contracts/findings.md](contracts/findings.md), [contracts/output.md](contracts/output.md), [quickstart.md](quickstart.md)

**Tests**: required. Constitution V: the test or corpus case comes first and fails before the code.

**One branch, one pull request**: Phases 1 to 6 (US1, US3, US2) and 7 to 9 (US4, US5) are built in `feature/013-p256-ca-chain`. T030 and T048 still name one commit for each phase.

## Rules for every task

- Never commit or push unless the maintainer asks in that message (`CLAUDE.md`).
- No `unwrap`, `expect` or `panic` outside tests; files at most 400 lines, functions at most 50, at most 5 parameters.
- No text gives a date of an end of trust, says a site is blocked today, or presents P-384 as quantum safe (FR-010).
- Server text reaches outputs only through `sanitise`; certificate bytes are never kept or written.
- Run tests crate by crate (`cargo test -p <crate>`). No certificate or key is committed.

## Phase 1: Setup

- [X] T001 Create branch `feature/013-p256-ca-chain` from `main`; `specs/013-p256-ca-chain/` is untracked and goes with it. Run `cargo test -p torvon-endpoint -p torvon-report` to see a green start.
- [X] T002 Extend `crates/torvon-endpoint/tests/it/der/mod.rs` with builders of signed chains made at run time: rcgen `Issuer`/`signed_by`, a CA curve of choice (P-256, P-384, RSA), and the certificate policies extension as `CustomExtension` for OID `2.5.29.32` (DER `SEQUENCE { SEQUENCE { OID } }`) with any identifier. Set `use_authority_key_identifier_extension` so that signed certificates carry the key identifier, and offer two CAs with one name and different keys. Add hand-built DER (like `with_oid`) for an elliptic curve key with explicit parameters.

## Phase 2: Foundational (blocks US1, US2, US3)

**Goal**: the chain is linked, public trust and the P-256 result are measured, and certificate findings are a list. No output changes yet.

### Tests first

- [X] T003 [P] Create `crates/torvon-endpoint/tests/it/chain_path.rs` and add it to `tests/it/main.rs`. Cases (D-01, spec "Edge Cases"): leaf and intermediate; intermediate not sent (`signer_sent` false); root sent (`self_issued`); leaf sent twice; unrelated certificate not reached; cross-sign with two certificates of the same subject and key; a sent CA with the signer's name and another key is not reached, and the signer counts as not sent (FR-003); without key identifiers the name links; a loop ends; self-signed leaf; unreadable leaf gives an empty path; names that differ only after 256 characters do not link. Test through `chain_path` (T006).
- [X] T004 [P] Create `crates/torvon-endpoint/tests/it/public_trust.rs` and add it to `main.rs`: `indicated` for each of `2.23.140.1.2.1`, `.2.2`, `.2.3` and `2.23.140.1.1`, also when it is not the first policy; `not-indicated` for no extension, `2.23.140.1.2`, `2.23.140.1.3`, a private OID and an unreadable leaf. Test through `public_trust` (T007).
- [X] T005 [P] Create `crates/torvon-endpoint/tests/it/p256_ca.rs` and add it to `main.rs`: one case per row of the state table of D-03 and per result, the precedence `issuer` over `upper-ca`, `certificate` over `signature-algorithm`, an intermediate sent with P-384 over an `ecdsa-with-sha256` signature (the sent key decides), and explicit parameters giving `not-measured`. Test through `p256_ca` (T008).

### Implementation

- [X] T006 Create `crates/torvon-endpoint/src/chain_path.rs`: `ChainPath` as in data-model.md, built by `pub fn chain_path(chain: &[CertificateBytes]) -> ChainPath` (the first 16), comparing `X509Name::as_raw()` of issuer and subject and, when both exist, the Authority and Subject Key Identifiers, visiting each position once and skipping a copy of the leaf by SHA-256. Export it in `src/lib.rs`.
- [X] T007 [P] Create `crates/torvon-endpoint/src/public_trust.rs`: `PublicTrust` (`as_str`: `indicated`, `not-indicated`) and `pub fn public_trust(chain: &[CertificateBytes]) -> PublicTrust`, read from `ParsedExtension::CertificatePolicies` of the leaf, exact OID match of the four identifiers of FR-002. Export it.
- [X] T008 Create `crates/torvon-endpoint/src/p256_ca.rs`: `P256Ca` with result (`issuer`, `upper-ca`, `not-found`, `not-measured`) and optional evidence (`certificate`, `signature-algorithm`), following D-03 exactly, built by `pub fn p256_ca(path: &ChainPath, chain: &[CertificateInfo], trust: PublicTrust) -> P256Ca`. Export it. Depends on T006, T007.
- [X] T009 Add `chain_path`, `public_trust` and `p256_ca` to `ProbeResult` in `crates/torvon-endpoint/src/probe_result.rs` (`without_probes`: empty, `not-indicated`, `not-measured`) and fill them in `into_result` of `src/probe_tally.rs`, where `read_chain` has the bytes. T003 to T005 pass. No new connection (FR-001): `tests/it/probe_plan.rs`, which counts the offers, passes unchanged.
- [X] T010 Refactor without behavior change (D-05): in `crates/torvon-endpoint/src/certificate_findings.rs` add `CertificateFinding { class, position, family, about }` with `about` in `LeafKey`, `CaKey`, `LeafSignature`, `Chain`, and `certificate_findings(result, taxonomy) -> Vec<CertificateFinding>` in taxonomy order; keep `certificate_class`. Make `TargetFindings.certificate` that list (`src/target_findings.rs`), and attach each CBOM finding by `position` and `family` in `src/to_cbom_cert.rs`. In `crates/torvon-report/src/endpoint/model.rs` replace `about_certificate` with `about: Option<About>`, and in `text/target.rs` mark the `key` line from `LeafKey` only. All existing tests and golden files pass unchanged.

**Checkpoint**: `cargo test -p torvon-endpoint -p torvon-report` is green with no golden change.

## Phase 3: User Story 1 - the issuer has a P-256 key (P1)

**Goal**: a public certificate from a P-256 issuer gets `cert-p256-issuer`, high, visible in every format.

**Independent test**: scan a local server with chain A (quickstart.md) and compare with FR-006.

### Tests first

- [X] T011 [P] [US1] Extend the case format in `crates/torvon-endpoint/tests/it/certificate_findings.rs` with optional `public_trust`, `p256_ca`, `p256_evidence` and `expect_findings` (all rule ids of the certificate), keeping the existing cases valid. Add in `corpus/endpoint/certificate/`: `p256-issuer-sent.toml`, `p256-issuer-signature.toml`, `p256-issuer-rsa-leaf.toml`, `p256-issuer-p256-leaf.toml` (both findings) and the negative `p384-issuer.toml`. Add optional `validation` and `not_after` fields too, and cases showing that the P-256 finding stays the same with an expired leaf and with an `untrusted-issuer` or `valid` verdict (FR-007; the trust source comes with T036).
- [X] T012 [P] [US1] Add to `crates/torvon-endpoint/tests/it/to_cbom_cert.rs`: the leaf component carries `torvon:public-trust`, `torvon:p256-ca` and, only when a P-256 key was found, `torvon:p256-ca-evidence`; the finding is on the leaf component, `vulnerable`, family `elliptic-curve`; other components carry none of the three; the document passes `torvon_cbom::validate_cbom`.
- [X] T013 [P] [US1] Create `crates/torvon-net/src/test_chain.rs` (feature `test-server`; `src/test_server.rs` is at 324 lines) with identities for chain A and chain B, each with and without the identifier `2.23.140.1.2.1`, sending leaf and intermediate, with the root as `ca_pem`; wire them into `Identity` in `test_server.rs`. Then add to `crates/torvon-scan/tests/it/scan_endpoint_cli.rs`: chain A public, on a server that negotiates `X25519MLKEM768` (so no key exchange finding is high), gives exit 1 with `--fail-on high`, `cert-p256-issuer` and `ca key         P-256, the issuer of the certificate` with `HIGH`; its `cbom` validates.

### Implementation

- [X] T014 [US1] Add the class `cert-p256-issuer` to `crates/torvon-endpoint/data/taxonomy.toml` (severity `high`, after `kx-large-client-hello`; texts from FR-008, `row` and references from contracts/findings.md and the spec's Sources, both Microsoft links) and update the header comment of the file. Emit it in `src/certificate_findings.rs` when public trust is `indicated` and the result is `issuer`: position 0, `CaKey`, family `EllipticCurve`. Include the CCADB post in the references. Add the rule to the list in `crates/torvon-endpoint/tests/it/taxonomy_load.rs`, and extend its test of dates and claims to `title` and `why` (FR-010).
- [X] T015 [US1] Add `PUBLIC_TRUST`, `P256_CA` and `P256_CA_EVIDENCE` to the `endpoint` module of `crates/torvon-cbom/src/property_names.rs` and write them on the leaf in `crates/torvon-endpoint/src/to_cbom_cert.rs`.
- [X] T016 [US1] In `crates/torvon-report/src/endpoint/model.rs` add to `EndpointView` an optional `ca` (public trust, result, evidence, the key words of the issuer certificate when sent, whether the leaf is self-issued), `None` without a certificate. In `json.rs` write `publicTrust`, `p256Ca`, `p256CaEvidence` as contracts/output.md says.
- [X] T017 [US1] In `crates/torvon-report/src/endpoint/overview/words.rs` add the words of the `ca key` line for public trust `indicated` (table in contracts/output.md, with `, seen in a signature` by evidence). Write the line after `chain` in `text/target.rs` with the severity of the P-256 finding and never `OK`, and the same words as a paragraph under the chain table in `html/chain.rs`.

**Checkpoint**: T011 to T013 pass.

## Phase 4: User Story 3 - no alarm about a CA not identified as public (P1)

**Goal**: without the identifier there is no finding, the CA key is shown and the line says the CA was not identified as public.

**Independent test**: scan chain A without the identifier, with and without `--ca-file`.

### Tests first

- [X] T018 [P] [US3] Add `corpus/endpoint/certificate/p256-issuer-not-public.toml` (negative: `expect_findings` has no `cert-p256-*`) and, in `crates/torvon-report/tests/it/endpoint_text.rs`, one case per row of the `not-indicated` table of contracts/output.md (self-issued, above the issuer, P-256, P-384 and RSA issuer sent, issuer not sent) plus `not measured` for an unreadable leaf; none carries a marker or `OK`.
- [X] T019 [P] [US3] Add to `crates/torvon-scan/tests/it/scan_endpoint_cli.rs`: chain A without the identifier, with and without `--ca-file`, has no `cert-p256-*`, shows `ecdsa P-256 (issuer), CA not identified as public`, and keeps its exit code with `--fail-on high` apart from the key exchange.

### Implementation

- [X] T020 [US3] In `crates/torvon-report/src/endpoint/overview/words.rs` add the `not-indicated` words of contracts/output.md (the key written by `key_words`), used by both `text/target.rs` and `html/chain.rs`. T018 and T019 pass.

## Phase 5: User Story 2 - a CA above the issuer has a P-256 key (P2)

**Goal**: `cert-p256-upper-ca`, medium.

**Independent test**: scan chain B and compare with FR-006.

### Tests first

- [X] T021 [P] [US2] Add `p256-upper-signature.toml`, `p256-upper-sent.toml`, `p256-issuer-and-root.toml` (only `cert-p256-issuer`) and `p256-upper-not-public.toml` (negative) to `corpus/endpoint/certificate/`, and a chain B case to `crates/torvon-scan/tests/it/scan_endpoint_cli.rs`: `cert-p256-upper-ca`, `MEDIUM`, `P-256 above the issuer, seen in a signature`, exit 0 with `--fail-on high` when the key exchange is hybrid.

### Implementation

- [X] T022 [US2] Add the class `cert-p256-upper-ca` to `crates/torvon-endpoint/data/taxonomy.toml` (severity `medium`, after `cert-classical-key`; texts from FR-008) and emit it in `src/certificate_findings.rs` for result `upper-ca` with public trust `indicated`. T021 passes. Update the list of classes in `crates/torvon-endpoint/tests/it/taxonomy_load.rs`.

## Phase 6: Close phase 1

- [X] T023 Replace the last sentence of `LIMITS` in `crates/torvon-endpoint/src/not_measured.rs` with the two phase 1 sentences of contracts/output.md, and update `tests/it/not_measured.rs` and the list in `corpus/endpoint/README.md`. Add there the known limit: a private CA with a reserved identifier is taken as public and gets a false alarm (FR-015).
- [X] T024 Set `chain_path`, `public_trust` and `p256_ca` in `crates/torvon-report/tests/it/endpoint_fixture.rs`, rewrite the goldens with `TORVON_BLESS=1 cargo test -p torvon-report --test it endpoint_golden`, and check by hand that `tests/golden/endpoint/*` differ only by FR-011, FR-012 and FR-014 (SC-003).
- [X] T025 [P] Update `docs/reference/scan-endpoint.mdx` (both rules, the `ca key` line, how public trust is decided, evidence and not proof, the known limit, correct "the rest of the chain is listed, not judged"), `docs/reference/cbom-format.mdx` (the three properties) and `docs/guides/endpoints-in-ci.mdx` (a P-256 issuer makes `--fail-on high` fail).
- [ ] T026 [P] Update the sample output in `docs/snippets/scan-endpoint-run.jsx` from a real run against a local server, and add the sources of the new facts to `specs/001-mintlify-docs/contracts/fact-sources.md`.
- [X] T027 [P] Amend FR-012 of `specs/005-scan-endpoint/spec.md` and FR-012 and FR-013 of `specs/006-scan-endpoint-report/spec.md` for the new findings and line, and add the two rule ids to `specs/005-scan-endpoint/contracts/cbom-properties.md`.
- [X] T028 Run `scripts/check-docs.sh` and `scripts/check.sh`; then the `security-reviewer`, `architecture-reviewer`, `rules-reviewer` and `claim-checker` agents, and fix what they find.
- [X] T029 Run the phase 1 table of quickstart.md and `torvon validate` on its CBOM. Then SC-005 on five or more public sites: tell the maintainer the outcome only; write it in no file, commit or pull request.
- [ ] T030 Report to the maintainer and ask before committing (`feat: judge p-256 ca keys of an endpoint chain`, no scope). The pull request body says that `--fail-on high` can start to fail for a P-256 issuer. Release notes are generated from commit titles, so when the release pull request is open, ask the maintainer to add the `--fail-on` warning to its notes.

## Phase 7: User Story 4 - ML-KEM accepted and not used (P1)

**Goal**: `kx-mlkem-not-negotiated`, high, and a summary that does not read only `hybrid`.

**Independent test**: replay a server that accepts `X25519MLKEM768` and negotiates X25519 with the browser offer.

- [X] T031 [US4] Continue on `feature/013-p256-ca-chain`; no second branch.

### Tests first

- [X] T032 [P] [US4] Add to `corpus/endpoint/probe/` `hybrid-not-negotiated.toml`, `secp256r1mlkem768-not-negotiated.toml` (positive); `pure-mlkem.toml`, which already is such a server, expects the finding too. The replay takes the first accepted group of the browser offer, which starts with `X25519MLKEM768`, so add an optional `negotiates` field to `Fixture` in `crates/torvon-endpoint/tests/it/scripted/mod.rs`: the group the browser offer (more than one group) completes with. Use it in `hybrid-not-negotiated.toml` (`X25519`); `hybrid.toml` and `classical-only.toml` gain `kx-mlkem-not-negotiated` in `absent_classes`. `crates/torvon-endpoint/tests/it/taxonomy_classify.rs` names its fixtures in the code: add the two new ones to the lists of `every_fixture_gets_the_classes_it_expects_and_none_it_forbids` and `the_most_severe_finding_of_each_fixture_is_unchanged`. Cover there too a browser offer that did not complete (no finding).
- [X] T033 [P] [US4] Add to `crates/torvon-endpoint/tests/it/to_cbom_kx.rs` (on the TLS component, `vulnerable`, `elliptic-curve`, `kx-hybrid-mlkem` kept) and to `crates/torvon-report/tests/it/endpoint_text.rs` and `endpoint_html.rs` the marker on `negotiated` and the summary words of contracts/output.md, with and without ` + RSA kt`.

### Implementation

- [X] T034 [US4] Add the class to `crates/torvon-endpoint/data/taxonomy.toml` (`high`, after `kx-classical-only`; texts from FR-021, references from contracts/findings.md) and its row in `src/taxonomy.rs`: a hybrid or pure group accepted, and `default_negotiated` a group of class classical. Map its family to `EllipticCurve` in `src/to_cbom.rs`. Update the list of classes in `crates/torvon-endpoint/tests/it/taxonomy_load.rs`.
- [X] T035 [US4] In `crates/torvon-report/src/endpoint/` mark the `negotiated` line (`text/target.rs`), write `hybrid, not negotiated` or `pure, not negotiated` in `overview/words.rs` (`key_exchange_kind`), and add `, ML-KEM accepted and not negotiated` to the `Negotiated group` cell in `html/summary.rs`. T032 and T033 pass.

## Phase 8: User Story 5 - weak or invalid chain (P2)

**Goal**: `cert-weak-key`, `cert-weak-signature`, `cert-expired`, `cert-name-mismatch`, `cert-bad-signature`, `cert-untrusted-issuer`.

**Independent test**: each row of FR-018 and FR-020, one positive and one negative.

### Tests first

- [X] T036 [US5] Extend the case format in `crates/torvon-endpoint/tests/it/certificate_findings.rs` with key sizes, signature algorithms, self-issued positions, verdict, server name and trust source, and add positive and negative cases to `corpus/endpoint/certificate/` for every row of FR-018 and FR-020, including: RSA-1024 leaf (with `cert-classical-key`), weak key above the leaf, weak signature on a sent root (negative), MD5, SHA-1 RSA and ECDSA, `rsa-pss` (negative), unknown key size (negative), internal `untrusted-issuer` with the system store (negative) and with `--ca-file`, `name-mismatch` without a server name (negative), `not-verifiable` (negative). Add a case showing that the P-256 finding is the same with either trust source (FR-007).
- [X] T037 [P] [US5] Add to `crates/torvon-endpoint/tests/it/to_cbom_cert.rs` the component, family and `pqc` of each new rule (contracts/findings.md), and to `tests/it/certificate_info.rs` hand-built DER for an RSA-1024 key and SHA-1 and MD5 signatures. Add to `crates/torvon-report/tests/it/endpoint_text.rs` the markers of `key`, `signature` and `chain` (FR-013); the last two never read `OK`.
- [X] T038 [P] [US5] Add an expired-leaf identity to `crates/torvon-net/src/test_chain.rs` and, in `crates/torvon-scan/tests/it/scan_endpoint_cli.rs`, `cert-expired` with `--ca-file`, and `cert-untrusted-issuer` only with another root in `--ca-file`.

### Implementation

- [X] T039 [US5] Add `trust: TrustSource` to `Scanner` (`crates/torvon-endpoint/src/probe_plan.rs`) and `trust_source` to `ProbeResult` (default `system`), copied in `scan` (D-04). Set it from `anchors.source()` in `crates/torvon-scan/src/commands/scan_endpoint.rs` and in the `Scanner` literals of `crates/torvon-endpoint/tests/it/` and `crates/torvon-net/tests/it/`. No output records it.
- [X] T040 [US5] Add the six classes of this story to `crates/torvon-endpoint/data/taxonomy.toml`, in the order and severities of contracts/findings.md, with the texts of FR-021. Update the list of classes in `crates/torvon-endpoint/tests/it/taxonomy_load.rs`.
- [X] T041 [P] [US5] Create `crates/torvon-endpoint/src/weak_certificate.rs`: over the positions of `ChainPath`, leaf first, at most one `cert-weak-key` (algorithm `rsa`, known size under 2048) and one `cert-weak-signature` (not self-issued, `rsa-pkcs1-md5`, `rsa-pkcs1-sha1` or `ecdsa-with-sha1`), with position, family and `about` (`LeafKey`/`LeafSignature` at 0, else `Chain`).
- [X] T042 [P] [US5] Create `crates/torvon-endpoint/src/chain_verdict.rs`: at most one finding from `ChainValidation::Invalid` as FR-020, using `target.effective_sni()`, `public_trust` and `trust_source`; position 0, no family, `Chain`.
- [X] T043 [US5] Compose T041 and T042 in `certificate_findings` (`src/certificate_findings.rs`), in taxonomy order, then in `crates/torvon-report/src/endpoint/text/target.rs` mark `signature` and `chain` by their `about`, showing the most severe. T036 to T038 pass.

## Phase 9: Close phase 2

- [X] T044 Replace the first phase 1 sentence of `LIMITS` with the phase 2 one of contracts/output.md in `crates/torvon-endpoint/src/not_measured.rs`, its test and `corpus/endpoint/README.md`; add there that a wrong clock may read as expired and that one verdict reason gives one finding.
- [X] T045 Update the report fixtures if needed, rewrite the goldens as in T024, and check that they differ only by FR-013, FR-014 and FR-017 (SC-003).
- [ ] T046 [P] Update `docs/reference/scan-endpoint.mdx` (the seven rules, markers, the two notes of T044) and `docs/reference/cbom-format.mdx` (the new findings and their marks), `docs/snippets/scan-endpoint-run.jsx` and `specs/001-mintlify-docs/contracts/fact-sources.md`; finish the amendments of specs 005 and 006, including FR-001 of spec 006 (`kx-mlkem-not-negotiated`) and the seven rule ids in `specs/005-scan-endpoint/contracts/cbom-properties.md`; update what `docs/guides/endpoints-in-ci.mdx` says makes `--fail-on high` fail.
- [X] T047 Run `scripts/check-docs.sh`, `scripts/check.sh` and the four reviewer agents of T028, and the phase 2 section of quickstart.md.
- [ ] T048 Report to the maintainer and ask before committing (`feat: judge weak and invalid endpoint chains`). The pull request body says which new findings are high or critical. Release notes are generated from commit titles, so when the release pull request is open, ask the maintainer to add the `--fail-on` warning to its notes.

## Dependencies

```text
Setup (T001-T002) -> Foundational (T003-T010) -> US1 (T011-T017) -> US3 (T018-T020)
                                                        └-> US2 (T021-T022)
US1, US3, US2 -> Close PR 1 (T023-T030) -> US4 (T031-T035) -> US5 (T036-T043) -> Close PR 2 (T044-T048)
```

- US3 and US2 both need US1 (the line and the view). US3 and US2 edit different parts and may be done in either order.
- US4 needs only Foundational; it is after PR 1 because the plan delivers it in PR 2. US5 needs `ChainPath` and the list of findings.
- `taxonomy.toml`, `certificate_findings.rs` and `text/target.rs` are touched by several tasks: do those in ID order.

## Parallel examples

| Where | Together |
|---|---|
| Foundational | T003, T004, T005 |
| US1 | T011, T012, T013 |
| US3 | T018, T019 |
| Close PR 1 | T025, T026, T027 |
| US4 | T032, T033 |
| US5 | T037, T038; then T041, T042 |

## Implementation strategy

The smallest releasable increment is Foundational, US1 and US3, both P1: the finding, and no alarm for a CA not identified as public. US2 is small and ships in the same pull request. Stop at each checkpoint and run the tests of the changed crates.
