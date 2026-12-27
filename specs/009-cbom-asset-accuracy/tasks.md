# Tasks: Name and classify CBOM assets correctly

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: required. Write each test first and see it fail (spec "Verification", constitution V).

## Rules for every task

- Run tests crate by crate: `cargo test -p <crate>`.
- No `unwrap`, `expect` or `panic` outside tests; 400 lines per file, 50 per function, 5 parameters.
- Each story is one pull request. US1 to US7 are items R2, R1, R5, R4, R3, R6, R7 of the spec.
- All seven titles have `!` (for example `fix(detect)!: …`) and a `BREAKING CHANGE:` footer. Do not edit `CHANGELOG.md`: release-plz writes it from the commits.
- Commit or push only when the user asks.
- One gate at the end (T011), not one per story: all four reviewers must pass before the commit. While developing, run only the tests of what changed.
- Every changed rule keeps at least one positive and one negative example in `corpus/<language>/<rule-id>/`. Every JS change has its TS twin.
- A golden rewrite is reviewed by hand: no pqc mark or line changes; no severity changes outside US6; findings are removed only under FR-024.

## Phase 1: Setup

- [X] T001 Create `corpus/trees/cbom-assets/` with the code of issue #55 (`gh issue view 55`) in Java, JS, TS and C# files under `src/`, plus the code of every acceptance scenario of `specs/009-cbom-asset-accuracy/spec.md`. Use no real key, password or certificate.
- [X] T002 Register the tree as `cbom-assets` in `crates/torvon-detect/tests/it/golden.rs` and `crates/torvon-scan/tests/it/report_golden.rs`, then write the baseline golden files with `TORVON_BLESS=1`. They record today's wrong output, so each later diff shows one story's effect.

## Phase 2: Foundational

No shared prerequisite. Each story adds only what it needs, in order of delivery.

---

## Phase 3: User Story 1 - A key size belongs to its algorithm (R2, P1) 🎯 MVP

**Goal**: a proven size sits on the asset that names its algorithm.

**Independent Test**: scan the key generation code of the issue; check assets and locations.

- [X] T003 [US1] Write `crates/torvon-detect/tests/it/key_binding.rs` (register in `tests/it/main.rs`, helpers as in `engine_java.rs`) with scenarios 1 to 6 of US1: Java `getInstance("RSA")` + `initialize(1024)`; `KeyGenerator` AES `init(128)`; JS and TS `generateKeyPairSync("rsa",{modulusLength:1024})`; C# `RSA.Create(1024)` and `new RSACryptoServiceProvider(1024)`; 1024 and 2048 in one file; two methods that both use `g` (RSA 2048, EC 256). Also assert that the same files in another order give the same output (FR-029).
- [X] T004 [US1] In the same file add the refusal cases of FR-008 and FR-009, each asserting the baseline output: `getInstance(name)` with `name` a parameter (the size finding stays, on `unspecified`); generator as parameter and as field; variable assigned again; two different sizes, one of them inside an `if`; a second size that cannot be resolved; C# `KeySize = 1024`; only `divisorLength`; `divisorLength` and `modulusLength` in both orders (one finding, size = `modulusLength`); chained calls that start at the same byte.
- [X] T005 [US1] In `crates/torvon-detect/src/engine/query_run.rs`, keep the finding node in `Hit` (start and end byte and the node), and adapt `file_matcher.rs`.
- [X] T006 [P] [US1] Create `crates/torvon-detect/src/engine/key_binding/same_call.rs`: pair a size hit and an algorithm hit of JS, TS or C# whose finding node has the same start and end. Refuse when the node has two different algorithm names. For JS and TS take the size from the `modulusLength` property of the options object; with none, do not join.
- [X] T007 [P] [US1] Create `crates/torvon-detect/src/engine/key_binding/java_generator.rs`: from the `initialize`/`init` node, find in the enclosing block the local declaration of the receiver with a `getInstance` initializer, which must be the node of an algorithm hit. Walk all descendants of the block and refuse on a reassignment, a different size or an unresolved size. Do not use the file-wide `Constants::lookup` for the variable.
- [X] T008 [US1] Create `crates/torvon-detect/src/engine/key_binding.rs`: apply the pairs to the findings before `FileAnalysis::settle`. The size finding takes the partner's algorithm and primitive; the algorithm finding takes the size. Rule id, severity, line, pqc, family, track and status do not change (FR-010). Add `size_is_own` (false for a received size) and `key_family` to `RawFinding` in `engine/found.rs`, and call the module from `file_matcher.rs`.
- [X] T009 [US1] Add corpus examples for a joined and a refused case under `corpus/{java,js,ts,csharp}/hardcoded-key-length-*/`, update `crates/torvon-detect/tests/it/ts_js_twins.rs` if it lists cases, then rewrite the golden files and review the diff.
- [X] T010 [US1] Update `docs/reference/cbom-format.mdx`, `docs/reference/limits.mdx` (the cases of FR-008) and the line of `corpus/README.md` that says the C# size is reported apart.

---

## Phase 4: User Story 2 - Primitive and mode follow the name (R1, P2)

**Goal**: `RC4` is a stream cipher, `AES/GCM` is `ae` with mode `gcm`.

**Independent Test**: scan cipher uses with each name of the FR-001 table.

- [X] T012 [US2] Write `crates/torvon-detect/tests/it/cipher_mode.rs` (register in `main.rs`): every row of the FR-001 table, the Bouncy Castle classes of FR-002, the seven scenarios of US2, `AES/CFB8/NoPadding` → `cfb`, `RSA/ECB/OAEPPadding` → no mode.
- [X] T013 [P] [US2] Add to `crates/torvon-cbom/tests/it/round_trip.rs`: an asset with a mode survives write, read and write; two assets that differ only in mode stay two; `bom-ref` of an asset without a mode is unchanged (assert the literal value taken before the change).
- [X] T014 [US2] Create `crates/torvon-cbom/src/contract/mode.rs` (`Mode`: `cbc`, `ecb`, `ccm`, `gcm`, `cfb`, `ofb`, `ctr`, `other`, `unknown`) with `string_enum!`; add `mode: Option<Mode>` and a `with_mode` builder to `contract/crypto_asset.rs`, allowed only on an algorithm; export it in `contract/mod.rs` and `lib.rs`.
- [X] T015 [US2] Write and read `cryptoProperties.algorithmProperties.mode` in `crates/torvon-cbom/src/mapping/to_document.rs` and `from_document.rs`; add the mode to `AssetKey` in `mapping/ordering.rs`; add it to the `bom_ref` text only when present (FR-027).
- [X] T016 [US2] Create `crates/torvon-detect/src/engine/cipher_mode.rs` with the token table of research D3, for primitives `block-cipher` and `ae` only; set the mode on the asset in `src/assembly/cbom_assembly.rs`.
- [X] T017 [P] [US2] Add `by_algorithm` primitive entries (FR-001) to the cipher and Web Crypto rules in `crates/torvon-rules/rules/{java,js,ts,csharp}.toml` and, for FR-002, to the Bouncy Castle engine rules; add corpus examples; bless `crates/torvon-rules/tests/snapshots/previous_rules.txt` with `TORVON_BLESS=1` and check that only these rules changed.
- [X] T018 [P] [US2] Add `mode` to `FindingView` in `crates/torvon-report/src/model/findings.rs` (and its sort key) and to `findings_json/finding_value.rs`, absent when none; test in `crates/torvon-report/tests/it/findings_json.rs`.
- [X] T019 [US2] Rewrite the golden files and review; update `docs/reference/cbom-format.mdx`.

---

## Phase 5: User Story 3 - A C# signature names its algorithm (R5, P3)

**Goal**: one `SHA1withRSA` signature, no `SHA1` hash for that call.

**Independent Test**: scan C# sign and verify calls with each padding.

- [X] T020 [US3] Write `crates/torvon-detect/tests/it/rsa_signature.rs` (register in `main.rs`): the five scenarios of US3; `VerifyHash`; `SHA3_256` with `Pkcs1` → `SHA3-256withRSA`; a fully qualified `System.Security.Cryptography.RSASignaturePadding.Pss`; padding in a variable → baseline output (FR-025); JS `createSign("SHA1")` → no RSA (FR-026).
- [X] T021 [US3] Create `crates/torvon-detect/src/engine/rsa_signature.rs` (research D4): for `signature-weak-hash-csharp` and `signature-quantum-vulnerable-csharp`, read the arguments of the finding node; with `HashAlgorithmName.<hash>` and literal `RSASignaturePadding.Pkcs1` or `Pss`, set name `<hash>withRSA` or `<hash>withRSAandMGF1` and family `rsa`; return the hash name node.
- [X] T022 [US3] In `crates/torvon-detect/src/engine/file_matcher.rs` (policy in `site_dedup.rs`), drop every other candidate whose `@algorithm` node is a hash node claimed by T021 (FR-024). `SHA1.Create()` elsewhere stays.
- [X] T023 [US3] Add corpus examples under `corpus/csharp/signature-*-csharp/`, rewrite the golden files (removed findings only under FR-024), update `docs/reference/limits.mdx`.

---

## Phase 6: User Story 4 - One algorithm, one asset (R4, P4)

**Goal**: one asset per algorithm, the written name kept on the finding.

**Independent Test**: scan one tree that writes the same algorithm in several ways.

- [X] T024 [US4] Write `crates/torvon-detect/tests/it/canonical_names.rs` (register in `main.rs`) with the five scenarios of US4, `SHA` in Java versus another language, and two file orders giving equal output.
- [X] T025 [P] [US4] Write loader tests in `crates/torvon-rules/tests/it/loader_names.rs`: every row of FR-017 resolves; a written name under two canonical names for one language is refused (FR-021); unknown keys and oversized files are refused.
- [X] T026 [US4] Create `crates/torvon-rules/rules/algorithm-names.toml` (format in `contracts/rule-format.md`, content FR-017, including the composite `<hash>withRSA` and `<hash>withECDSA` names) and `crates/torvon-rules/src/name_catalogue.rs` (load, check, case-insensitive lookup by language); embed it in `builtin_catalogue.rs` and expose it from `RuleSet` in `rule_set.rs`.
- [X] T027 [US4] Add `written_name: Option<String>` to `crates/torvon-cbom/src/contract/finding.rs`, `field::NAME_AS_WRITTEN = "name-as-written"` to `property_names.rs`, and write and read it in `mapping/to_document.rs` and `read_finding.rs`; fix the constructors the compiler lists; add a round trip test in `tests/it/round_trip.rs`.
- [X] T028 [US4] In `crates/torvon-detect/src/assembly/cbom_assembly.rs`, take the `NameCatalogue` from `tree_sitter_detector.rs`, name the asset canonically and set `written_name` only when it differs. This runs after filter, `by_algorithm`, family and hybrid KEM (FR-019).
- [X] T029 [P] [US4] Add `name_as_written` to `FindingView` and `findings_json/finding_value.rs` in `crates/torvon-report`, passed through `display_text::visible`, absent when none; test in `tests/it/findings_json.rs`.
- [X] T030 [US4] Rewrite the golden files (the `hybrid-kem` classification does not change), update `docs/reference/cbom-format.mdx`.

---

## Phase 7: User Story 5 - A class name is not an algorithm (R3, P5)

**Goal**: parameter and key classes appear as material or under their algorithm.

**Independent Test**: scan each class of the FR-012 table.

**Depends on**: US4 (written name).

- [X] T031 [US5] Write `crates/torvon-detect/tests/it/material.rs` (register in `main.rs`): every row of FR-012, the four scenarios of US5, `algorithm-parameter` in Java, C#, JS and TS (FR-035), and an assert that no IV, salt or password literal of the source appears in the CBOM, findings JSON, SARIF or HTML (FR-030).
- [X] T032 [US5] Create `crates/torvon-cbom/src/contract/material.rs` (`MaterialType`: `initialization-vector`, `nonce`, `password`, `secret-key`, `other`); add `AssetKind::Material`, `material_type` and `with_material` to `contract/crypto_asset.rs`, rejecting a material asset without a type and a type on another kind.
- [X] T033 [US5] Move `crypto_properties` and `certificate_properties` from `mapping/to_document.rs` to a new `mapping/crypto_properties.rs`; write `relatedCryptoMaterialProperties.type`; in `from_document.rs` read `related-crypto-material` with one of the five types as material and otherwise as a key; add the type to `ordering.rs` and to `bom_ref` only when present. Test round trip and `torvon validate` acceptance in `tests/it/round_trip.rs`.
- [X] T034 [US5] In `crates/torvon-rules/src/`, accept `asset = "material"` with `material` (required, no primitive) in `rule.rs`, `rule_fields.rs` and `rule_consistency.rs`, and `name`, `asset`, `material` in `by_algorithm` entries (`algorithm_variant.rs`); add loader tests; add the new `None` lines to `ADDED_LATER` in `tests/it/previous_rules_unchanged.rs`; document in `rules/README.md`.
- [X] T035 [US5] In `crates/torvon-detect/src/engine/`, apply the entry's `name`, `asset` and `material` in `variant_resolver.rs` and `finding_record.rs`, keeping the class name in a new `written: Option<String>` of `RawFinding` (`found.rs`), which `assembly` prefers as `written_name` (FR-013); family and filter still read the written name. Carry them into the asset in `assembly/cbom_assembly.rs`.
- [X] T036 [US5] Update the rules `parameter-spec-recognized-java`, `key-spec-*-java` and the four `hardcoded-algorithm-parameter-*` in `crates/torvon-rules/rules/*.toml` per FR-012 and FR-035; add corpus examples; bless the rule snapshot.
- [X] T037 [US5] Show the `material` asset in `crates/torvon-report` (HTML and findings JSON tests), rewrite the golden files, update `docs/reference/cbom-format.mdx`. In `crates/torvon-scan/tests/it/scan_formats_agreement.rs`, assert that CBOM, findings JSON, SARIF and HTML agree on name, primitive and size for `corpus/trees/cbom-assets` (FR-028).

---

## Phase 8: User Story 6 - A small key is critical (R6, P6)

**Goal**: RSA, DSA and DH below 2048 bits are `critical` on the finding that carries the size.

**Independent Test**: scan generations around 2048 and check severities and exit code.

**Depends on**: US1.

- [X] T038 [US6] Write `crates/torvon-detect/tests/it/small_keys.rs` (register in `main.rs`): scenarios 1 to 4 and 6 of US6, DSA and DH 1024, EC 256 and AES 128 unchanged, 2047 and 2048; add scenario 5 (`--fail-on critical` exit 1 and 0) to `crates/torvon-scan/tests/it/scan_exit.rs`.
- [X] T039 [US6] In `crates/torvon-rules/src/`, add an optional `recommendation` to `severity_by_key_size` (`KeySizeSeverity` in `rule.rs`, which then is no longer `Copy`; read in `rule_fields_extended.rs`), and in `rule_consistency.rs` accept a band also on a `hardcoded-key-length` rule and on a rule whose family table has `rsa`, `dsa` or `diffie-hellman`; add loader tests.
- [X] T040 [US6] In `crates/torvon-detect/src/engine/found.rs`, make `severity_of` apply the band only when `size_is_own`, and the key is vulnerable with family `rsa`, `dsa` or `diffie-hellman` (own, or `key_family` from the join).
- [X] T041 [US6] Add `severity_by_key_size = { below = 2048, severity = "critical", recommendation = "…" }` to the rules listed in research D7. The recommendation says that the size is weak today, apart from the quantum risk, with no date or timeline (FR-033). In `crates/torvon-detect/src/assembly/cbom_assembly.rs` use it instead of the rule's when the band applies. Add corpus examples and bless the rule snapshot.
- [X] T042 [US6] Rewrite the golden files (severity changes only on RSA, DSA, DH below 2048), update `docs/reference/cbom-format.mdx` and `docs/reference/detectors-and-rules.mdx`.

---

## Phase 9: User Story 7 - A Bouncy Castle class is named after its algorithm (R7, P7)

**Goal**: `AESEngine` appears as `AES`, with the class as written name.

**Independent Test**: scan Bouncy Castle classes of each rule; check names, primitives and written names.

**Depends on**: US4 (name list and written name) and US5 (`KeyParameter` is material).

- [X] T043 [US7] Write `crates/torvon-detect/tests/it/bouncycastle_names.rs` (register in `main.rs`) with the six scenarios of US7, `SHA1InterleaveDigest` and `TnepresEngine` apart from `SHA-1` and `Serpent`, `PSSSigner` → `PSS`, `SICBlockCipher` → `CTR` with mode `ctr`, `GCMSIVBlockCipher` → mode `other`, and asserts that pqc, family and severity match the baseline.
- [X] T044 [US7] Write `crates/torvon-rules/tests/it/bouncycastle_names.rs` (register in `main.rs`): every alternative of `algorithm_match` of the `bc-*` and `bouncycastle-provider-java` rules, except `KeyParameter`, has a Java entry in the name catalogue (FR-038).
- [X] T045 [US7] Add every row of `specs/009-cbom-asset-accuracy/contracts/bouncycastle-names.md` to `crates/torvon-rules/rules/algorithm-names.toml` with `language = "java"`. In `crates/torvon-detect/src/assembly/cbom_assembly.rs`, derive the mode from the canonical asset name; in `engine/cipher_mode.rs`, `siv` gives `other`.
- [X] T046 [US7] Rewrite the golden files and review, update `docs/reference/cbom-format.mdx`, and say in `corpus/README.md` that the cipher inside a Bouncy Castle mode wrapper is not inferred.

---

## Phase 10: Polish

- [X] T047 Run `specs/009-cbom-asset-accuracy/quickstart.md` end to end on `corpus/trees/cbom-assets` and confirm SC-001 to SC-007.
- [X] T048 [P] Run `scripts/check-docs.sh` and the `claim-checker` agent on `docs/`.

- [X] T011 Final gate, once, after every story: `scripts/check.sh` (full) passes, then run the `security-reviewer`, `architecture-reviewer`, `rules-reviewer` and `claim-checker` agents on the whole diff, fix what they find and run them again until all four pass.

## Dependencies

```text
Setup → US1 → US2 → US3 → US4 → US5 → US6 → US7 → Polish
```

The order is the order of delivery. Hard dependencies: US5 needs US4; US6 needs US1; US7 needs US4 and US5. US3 uses the finding node that US1 adds. The others are kept in order because they edit the same files and golden files.

## Parallel opportunities

- US1: T006 and T007.
- US2: T013, T017 and T018 (different crates).
- US4: T025 and T029.

Tasks without `[P]` run in order.

## Implementation strategy

MVP: Setup and US1, which fixes the worst error (sizes on the wrong key) and unblocks US6. Then one pull request per story, each leaving the gates green.
