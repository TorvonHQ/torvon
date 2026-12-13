# Research: JavaScript/TypeScript detection gaps

Decisions taken before design. Each one names what was chosen, why, and what was rejected. Sources outside the repository were read on 2026-12-12; the facts used are listed with their source.

## Evidence

The spec's evidence is the cases listed in its tables, and the expected value of each case is the one those tables state. Acceptance is the project's usual test suite, extended for the corrections only (D-14).

Probes run on scratch files with a debug build of `a930379` (reports itself as 0.1.0) confirm the baseline behaviors the design depends on. Between `a930379` and the 0.1.1 baseline `8ad727f` nothing changed in `crates/torvon-rules` or `crates/torvon-detect` (`git diff --stat a930379 8ad727f` over both is empty), so the results hold for 0.1.1:

| Probe | Result |
|---|---|
| `subtle.deriveBits({ name: "ECDH", public: pub }, …)` | no finding (see D-03) |
| `subtle.deriveBits({ public: pub, name: "ECDH" }, …)` | found |
| `subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, …)` | two findings: `elliptic-curve-ts` (P-256) and `webcrypto-key-quantum-vulnerable-ts` (ECDSA) |
| `createECDH("secp256k1")` | one finding, `elliptic-curve-ts`, no track |
| `generateKeyPairSync("ml-kem-768")` | no finding |

## D-01. One mechanism for per-value track, status and primitive (FR-001)

**Decision**: a rule may hold an ordered list `[[rule.by_algorithm]]`. Each entry has a name pattern `match` (a regular expression over the whole algorithm name, letter case ignored, the same as `family`) and any of `track`, `status`, `primitive`. The first entry whose pattern matches the finding's algorithm sets the fields it names. A field the entry does not name, and every field of a finding that no entry matches, keeps the rule's value. Rules without the list behave as today.

**Rationale**: the algorithm name is the one value every query rule already resolves (constants included) and the `family` field already selects by it, so the per-family primitive map of issue #12 (open) is the same thing written once per family pattern. First match wins, so overlapping patterns have a defined result; the loader cannot prove that two regular expressions are disjoint.

**Alternatives rejected**:
- A map keyed by family (`primitive = { rsa = "pke" }`): cannot tell `ed25519` (signature) from `x25519` (key agreement), which share a family.
- A map keyed by exact name: does not cover patterns such as `slh-dsa-.*`, and repeats the case rules the engine already has.
- Splitting each rule per track: doubles rule count and corpus, and the generic query would fire twice on one call.

## D-02. Per-value values reach the finding, not the rule

**Decision**: `RawFinding` carries the resolved `track`, `status` and `primitive`. `cbom_assembly` reads them from the finding instead of from `raw.rule`. A `VariantResolver`, compiled once per rule like `FamilyResolver`, does the lookup in `keep()`.

**Rationale**: assembly is the only reader of `rule.track`, `rule.status` and `rule.primitive` today (`crates/torvon-detect/src/assembly/cbom_assembly.rs:30-48`). The report and SARIF layers read the contract `Finding`, so they need no change.

## D-03. The WebCrypto query drops any algorithm object with a second pair whose value is a name (W11)

**Decision**: replace the optional `(pair … @size_option …)?` with no predicate on an optional capture. The query becomes an alternation: an object with the `name` pair and a `modulusLength` pair, or an object with the `name` pair. When both branches match one object, the engine keeps one hit per rule and site, the one with more captures (a small addition to `site_dedup`).

**Rationale**: in tree-sitter, a predicate on a capture inside an optional node that matched fails the whole match. `{ name: "ECDH", public: pub }` matches the optional pair structurally (value is an identifier), `#any-of? @size_option` fails, and the match is lost. `{ name: "ECDSA", namedCurve: "P-256" }` survives only because a string value does not fit the optional pair. The same loss hits `{ name: "RSA-OAEP", hash: HASH }` with a constant. Only `webcrypto-key-quantum-vulnerable-{ts,js}` uses an optional capture (checked with a search of the rule files). A loader or engine check that refuses a predicate on a capture inside an optional node keeps it from coming back.

**Alternatives rejected**: dropping the key size from the WebCrypto rule loses the `parameterSetIdentifier` the CBOM shows today.

## D-04. `createECDH` moves to its own key-agreement rule (FR-003, FR-006)

**Decision**: a new rule `ecdh-key-agreement-{ts,js}` matches `createECDH(<curve>)`: algorithm the curve, family `elliptic-curve`, primitive `key-agree`, track A, status `collectable`. The `createECDH` branch and context word leave `elliptic-curve-{ts,js}`, which keeps `namedCurve`. Examples that use `createECDH` move to the new rule's corpus folder.

**Rationale**: one finding per call. Taking values from the call context would need a per-capture mechanism the engine does not have, for one call.

## D-05. Status `collectable` on RSA encryption, split from raw private-key operations (FR-005)

**Decision**: `cipher-rsa-{ts,js}` keeps `publicEncrypt` and `privateDecrypt` and gains `status = "collectable"`. `privateEncrypt` and `publicDecrypt` move to a new rule `rsa-private-key-operation-{ts,js}` that keeps today's values (track A, no status). The README limit "neither do TypeScript or JavaScript RSA encryption calls" is removed; the docs limits page follows.

**Rationale**: `privateEncrypt` produces data anyone with the public key can read: it is not secrecy, so `collectable` would be false for it (Principle II). Its track is left as it is; reclassifying it is not part of this spec.

## D-06. Post-quantum rules state a track, never a status (FR-016, FR-019)

**Decision**: the loader accepts `track` on a `post-quantum` or `hybrid` rule (and in its `by_algorithm` entries). `status` still needs `pqc = "vulnerable"`. The new rules otherwise follow the Java post-quantum rules: severity `info`, no `title`, the same recommendation text, no `family`.

**Rationale**: FR-016 asks for the track explicitly, and the track says what is at stake (secrecy or authenticity), which stays true after migration. The summary counts tracks only for vulnerable findings (`crates/torvon-report/src/model/pqc.rs:80`), and the HTML cell shows the track only for vulnerable findings (`html/pqc_mark.rs`), so no count or label changes. The Java post-quantum rules do not gain a track in this feature.

**nistQuantumSecurityLevel**: the CBOM sets it only to `0` for a vulnerable asset (`torvon-cbom/src/mapping/to_document.rs:151`). Java post-quantum assets carry no level, so FR-019 "where Java sets it" means none here. Adding levels per parameter set is a separate change to the mapping.

## D-07. `crypto.encapsulate` does not prove ML-KEM (FR-017)

**Fact** (Node `doc/api/crypto.md`, v26.15.0): `crypto.encapsulate(key)` and `crypto.decapsulate(key, ciphertext)`, added in v24.7.0, accept keys of type `rsa` (RSA Secret Value Encapsulation), `ec` (DHKEM P-256/P-384/P-521), `x25519`, `x448` (DHKEM) and `ml-kem-512|768|1024`.

**Decision** (confirmed in the spec's clarifications): a call to `encapsulate`/`decapsulate` from `crypto`/`node:crypto` is reported by `kem-operation-{ts,js}`: `pqc = "not-flagged"`, severity `info`, primitive `kem`, algorithm `unspecified`, recommendation saying the key type decides whether it is post-quantum. The ML-KEM key itself is reported `post-quantum` by the key-pair rule (D-08) when it is generated in the same file.

**Rationale**: Principle II. Marking every `encapsulate` call `post-quantum` would mark an RSA or ECDH encapsulation as migrated, the worst error a migration report can make. Resolving the key type of the argument needs dataflow, which the spec rules out.

**Consequence**: the spec's FR-017 and the P03 acceptance were changed to this behavior; the P03 test asserts `not-flagged`, primitive `kem`, algorithm `unspecified`.

## D-08. Post-quantum names in Node and `@noble/post-quantum` (FR-016, FR-018)

**Facts**:
- Node `generateKeyPair` types (crypto.md, `changes:` entries): `ml-dsa-44|65|87` (v24.6.0), `ml-kem-512|768|1024` (v24.7.0), and twelve SLH-DSA types (v24.8.0): `slh-dsa-sha2-128f`, `-128s`, `-192f`, `-192s`, `-256f`, `-256s`, and the same six with `shake`.
- `@noble/post-quantum` (README): `ml_kem512|768|1024` from `ml-kem.js`; `ml_dsa44|65|87` from `ml-dsa.js`; twelve `slh_dsa_(sha2|shake)_(128|192|256)(f|s)` from `slh-dsa.js`; methods `keygen`, `encapsulate`, `decapsulate`, `sign`, `verify`. Hybrid exports from `hybrid.js`: `ml_kem768_x25519` (X-Wing; no `XWing` alias), `ml_kem768_p256`, `ml_kem1024_p384`, `KitchenSink_ml_kem768_x25519`, `QSF_ml_kem768_p256`, `QSF_ml_kem1024_p384`. Falcon exports exist and are out of scope (the TS rule header says Falcon is not detected).

**Decision**: rule `key-pair-generator-post-quantum-{ts,js}` over `generateKeyPair(Sync)` with the Node names; rule `noble-post-quantum-{ts,js}` and `noble-post-quantum-hybrid-{ts,js}` over calls on those objects, gated on imports (D-10). The algorithm is the name as written (`ml-kem-768`, `ml_kem768`); renaming is not part of the engine.

## D-09. WebCrypto post-quantum names are shipped

**Fact** (Node `doc/api/webcrypto.md`, History and algorithm lists): "v24.7.0 — ML-KEM algorithms are now supported", "v24.7.0 — ML-DSA algorithms are now supported", "v26.10.0, v24.22.0 — Hybrid KEM algorithms are now supported". Names as listed: `'ML-KEM-512'`, `'ML-KEM-768'`, `'ML-KEM-1024'`, `'ML-DSA-44'`, `'ML-DSA-65'`, `'ML-DSA-87'`, `'MLKEM768-P256'`, `'MLKEM768-X25519'`, `'MLKEM1024-P384'`. The KEM names are taken by `subtle.encapsulateBits`, `encapsulateKey`, `decapsulateBits`, `decapsulateKey`, `generateKey`, `importKey`, `exportKey`; the ML-DSA names by `generateKey`, `importKey`, `sign`, `verify`. `Ed448` and `X448` have been supported since v18.4.0/v16.17.0.

**Decision** (FR-018a, from the spec's clarifications): rule `webcrypto-post-quantum-{ts,js}` covers `ML-KEM-*` (track A, `kem`) and `ML-DSA-*` (track B, `signature`); rule `webcrypto-hybrid-{ts,js}` covers the three hybrid names (`pqc = "hybrid"`, track A, `kem`). Positions: those of D-03, with the string-argument branch also covering the four encapsulate/decapsulate methods.

## D-10. Rules gated on the imported module (R2)

**Decision**: a query rule may list `imports = ["node-forge", "@noble/curves"]` under `[rule.pattern]`. The rule runs on a file only when the file imports at least one listed module: the source of an `import … from`, a bare `import "…"`, an `export … from`, a `require("…")` call or a dynamic `import("…")`, compared to each listed name exactly or as a prefix followed by `/` (so `@noble/curves` covers `@noble/curves/ed25519.js`). The engine collects the sources with one more helper pattern in the combined query (as it does for comments and constants), in a new module `engine/import_gate.rs`. The field is accepted only for `ts` and `js` rules.

**Rationale**: `context_any` searches words in code with comments blanked. A string such as `"node-forge"` in a log line would pass it, and generic methods (`sign`, `encrypt`) need a stronger condition (spec R2). Binding names are recorded only to drop foreign receivers (below); the queries use the documented receiver names (`nacl`, curve objects) where a name is needed, and module aliases stay out of scope with the other aliases.

**Alternatives rejected**: following each imported value through assignments and calls to match only the library's own objects (dataflow, out of scope); context words with quotes (quote style varies, subpaths).

`file_matcher.rs` has 372 lines, so the gate lives in its own module; `file_matcher` only calls it.

**Generic method names inside an importing file.** The gate alone lets `.sign`, `.verify`, `.encrypt`, `.decrypt` and `.derive` match on any receiver in a file that imports the library, so a file that imports `node-forge` and `jsonwebtoken` would report `jwt.sign(...)` as a forge RSA signature. Mitigation: the helper pattern also records the local names each import binds (default, namespace, named and destructured `require` bindings). A library rule whose query captures the receiver's root identifier as `@import_receiver` drops the hit when that identifier is bound by an import of a module the rule does not list. Every library rule over a generic method name captures `@import_receiver`. Each such rule gets a negative example: the library imported, and the same method called on a name imported from another module.

**Known limit (kept, documented)**: an object of another API held in a local variable (`const signer = crypto.createSign("SHA256"); signer.sign(key)` in a file that also imports `node-forge`) is not traced back to its module and can still be reported. It is written in `corpus/README.md` and the docs limits page, beside the existing alias limits.

## D-11. Third-party library facts and the rule decisions they lead to

| Library | Fact (source) | Decision |
|---|---|---|
| `node-forge` | `pki.rsa.generateKeyPair({ bits })`; `privateKey.sign(md)`; `publicKey.encrypt(data, scheme)` with `RSAES-PKCS1-V1_5` default; `pki.ed25519.generateKeyPair/sign/verify`; `cert.sign(key, md)` (forge documentation, known API) | `forge-rsa-key-size-*` sets `algorithm = "RSA"`. New `forge-ed25519-*` (B), `forge-rsa-signature-*` (`.sign`/`.verify` on any receiver but `ed25519`, B), `forge-rsa-encryption-*` (`.encrypt`/`.decrypt`, receivers `aes`, `des`, `rc2`, `cipher` excluded; A, `collectable`). The encryption scheme is not recorded: there is no per-finding property slot, and adding one is a contract change outside this spec. |
| `elliptic` | `new EC(curve)`, `new EdDSA("ed25519")`, key `.sign`, `.derive` | `elliptic-key-*` (curve or `ed25519` from the constructor string; `ed25519` → B by `by_algorithm`); `elliptic-signature-*` (`.sign`/`.verify`, algorithm `EC`, B); `elliptic-key-agreement-*` (`.derive`, algorithm `ECDH`, A, `collectable`). |
| `@noble/curves` | v2 paths `secp256k1.js`, `nist.js` (`p256`, `p384`, `p521`), `ed25519.js` (`ed25519`, `x25519`), `ed448.js`, `bls12-381.js`; `keygen()`, `utils.randomSecretKey()` (v1: `randomPrivateKey`), `sign`, `verify`, `getSharedSecret` (README) | Split by method, algorithm = the curve object: `noble-curves-signature-*` (B), `noble-curves-key-agreement-*` (A, `collectable`), `noble-curves-key-generation-*` (`by_algorithm`: `ed.*` → B, `x.*` → A + `collectable`, others none). BLS v2 signs through nested objects and is matched only by key generation. `@noble/ed25519` and `@noble/secp256k1` use namespace aliases with no curve name in the call: library entry only. |
| `tweetnacl` | `nacl.sign`, `.sign.keyPair`, `.sign.detached`, `.sign.open` (Ed25519); `nacl.box*`, `nacl.scalarMult*` (X25519); `nacl.secretbox` (symmetric) (README) | `nacl-signature-*` (algorithm `Ed25519`, B) and `nacl-key-agreement-*` (algorithm `X25519`, A, `collectable`), gated on `tweetnacl` and `tweetnacl-ts`. |
| `libsodium-wrappers` | Does not expose `nacl.*` names: the API is the C library's `crypto_*` names on the default export after `await sodium.ready` (libsodium.js README). libsodium docs: `crypto_sign*` uses Ed25519; `crypto_box*` (incl. `crypto_box_seal`) uses X25519 + XSalsa20-Poly1305; `crypto_scalarmult`/`_base` is X25519, while `crypto_scalarmult_ed25519*` is group arithmetic; `crypto_kx_*` uses X25519. Since 1.0.22, `crypto_kem_keypair`, `crypto_kem_seed_keypair`, `crypto_kem_enc`, `crypto_kem_dec` use X-Wing (ML-KEM768 + X25519), and `crypto_kem_mlkem768_*` is ML-KEM-768 alone (key_encapsulation page, ChangeLog). | FR-010a. Rules gated on `libsodium-wrappers` and `libsodium-wrappers-sumo`: `sodium-signature-*` (`crypto_sign.*`, Ed25519, B); `sodium-key-agreement-*` (`crypto_box.*`, `crypto_scalarmult(_base)?` exactly, `crypto_kx_.*`; X25519, A, `collectable`); `sodium-kem-hybrid-*` (the four generic names exactly; `X-Wing`, hybrid, A, `kem`); `sodium-kem-post-quantum-*` (`crypto_kem_mlkem768_.*`; `ML-KEM-768`, post-quantum, A, `kem`). Exact matches keep the generic KEM rule off `crypto_kem_mlkem768_*` and the key-agreement rule off `crypto_scalarmult_ed25519*`; `crypto_secretbox*` does not match `crypto_box` as a prefix. |
| `node-rsa` | `new NodeRSA({ b })`, `new NodeRSA(keyData, format, options)`; `sign`, `verify`, `encrypt`, `decrypt`, `encryptPrivate`, `decryptPublic`; default `pkcs1_oaep`, `pss` (README) | `node-rsa-key-*` (constructor, RSA, no track), `node-rsa-signature-*` (B), `node-rsa-encryption-*` (`encrypt`/`decrypt`, A, `collectable`). `encryptPrivate`/`decryptPublic` are left out (not secrecy; see D-05). |
| `jsrsasign` | `KEYUTIL.generateKeypair(alg, keylenOrCurve)`, `alg` "RSA" or "EC", DSA not supported; `new KJUR.crypto.Signature({ alg })` names: `(MD5|SHA1|SHA224|SHA256|SHA384|SHA512|RIPEMD160)with(RSA|ECDSA|RSAandMGF1)`, `SHAwithRSAandMGF1`, `SHA(1|224|256)withDSA` (API pages `KEYUTIL.html`, `KJUR.crypto.Signature.html`) | `jsrsasign-key-*` (first argument, family by name, no track); `jsrsasign-signature-*` (the `alg` pair inside `new …Signature(…)`, B, family by name, DSA included). Weak-hash names are reported as vulnerable signatures; rating the hash is left to a later change. |
| `openpgp` | `generateKey({ type, curve, rsaBits, userIDs })`; README shows `type: 'ecc' \| 'rsa'`, option `curve` (default `curve25519`); `curve25519`/`curve448` as `type` and `curveName` not confirmed | `openpgp-key-*` captures the `type` value, accepted names `rsa`, `ecc`, `curve25519`, `curve448`; no track. A call without `type` is not reported (default ECC is a library default, not written in code). `curve`/`curveName` values are not captured, to keep one finding per call. |
| `ssh2` | `utils.generateKeyPair(Sync)(type, opts)`, types `rsa`, `ecdsa`, `ed25519` (README) | `rsa` and `ed25519` already match `key-pair-generator-quantum-vulnerable-*`, which gives `ed25519` track B (D-01). A new `ssh2-key-*` rule accepts only `ecdsa` (no track, as FR-014 states), so a call never has two findings. |
| `selfsigned` | v5 is async-only; `generate(attrs, options)`; `keyType` default `'rsa'` (or `'ec'` with `curve` P-256/384/521); `keySize` default 2048; `algorithm` default `'sha1'` (README, `index.js`) | `selfsigned-certificate-*` over `generate(…)`: algorithm from the `keyType` value when written (`rsa`, `ec`), `RSA` otherwise; primitive `signature`, track B. Exactly one finding per call (see D-03 for how the optional option is matched). The SHA-1 default is noted for a later weak-hash rule. |

## D-12. `package.json` and `package-lock.json` (R4)

**Decision**:
- Two new formats in `manifest/format.rs`: `NpmManifest` (`package.json`) and `NpmLock` (`package-lock.json`, also `npm-shrinkwrap.json`), both `PackageType::Npm`. Parsed with the JSON grammar already used by `nuget_lock.rs`.
- `package.json`: the four dependency objects; relation `direct`; `version_spec` is the range text when it passes `version::accepted` (which already refuses `:`, `/`, `@`, `\`, so `npm:`, git and `workspace:` specs become no version).
- `package-lock.json` v2/v3: the `packages` map. The key's last `node_modules/<name>` part is the package. Relation `direct` when the name is in the root entry's (`""`) dependency objects, `transitive` otherwise. `version` becomes `resolved_version`. A v1 lockfile (only the nested `dependencies` tree) is not an error: it yields no declarations and counts as a manifest with no match; `package.json` still gives the direct dependencies. `yarn.lock` and `pnpm-lock.yaml` are deferred (SHOULD): no YAML or yarn parser is in the dependency tree, and adding one is a security review of its own.
- `devDependencies` and lock entries with `"dev": true` are not marked apart (spec clarification): every entry takes the manifest file's context, as the Maven, Gradle and NuGet readers do.
- A manifest whose path has a `node_modules` segment is never read, whatever the excludes, so `--no-default-excludes` does not read every installed package.
- The built-in list is a new `crates/torvon-rules/rules/libraries-npm.toml` with the 25 packages of FR-024 plus `tweetnacl-ts` and `libsodium-wrappers-sumo`, grouped where one library ships several packages.

**Limits kept**: files over 2 MiB are not read; a large `package-lock.json` is reported as skipped for size, like any file. This is stated in the docs limits page.

## D-13. JWE key management (R5)

**Decision**: new rule `jwe-key-management-{ts,js}`, positions: an `alg` pair (in any object, as the JWS rule), a `keyManagementAlgorithms` array, and the algorithm argument of `importSPKI`, `importPKCS8`, `importX509`, `importJWK` (second) and `generateKeyPair` (first); the JWS query already accepts any argument of these calls. Accepted names: `RSA1_5`, `RSA-OAEP(-256|-384|-512)?`, `ECDH-ES(+A(128|192|256)KW)?`. Family by name (`rsa`, `elliptic-curve`); rule track A, status `collectable`; `by_algorithm` sets primitive `pke` for `RSA.*` and `key-agree` for `ECDH-ES.*`. Context words `jose`, `jwt`, `jwe`, `JWE`. The algorithm is the JOSE name as written, as the JWS rules already report `RS256`; the family states RSA or elliptic curve (confirmed in the spec's clarifications, FR-026).

**Rationale**: the JWS rules' `algorithm_match` does not accept these names, so no call gets a second finding. Symmetric JWE names and `enc` values stay unreported (FR-027 allows nothing). `node-jose` passes `alg` in a `fields` object, which the `alg` pair position covers.

## D-14. Tests follow the current model and cover the corrections only

**Decision**: no separate case tree and no new kind of test. Each correction is covered where the project already tests that kind of behavior:

| What | Where (existing model) |
|---|---|
| `by_algorithm`, `imports`, track on post-quantum rules, optional-capture refusal | `crates/torvon-rules/tests/loader_extended_valid.rs`, `loader_extended_invalid.rs`, `loader_pqc.rs` (TOML samples) and `query_rule` unit tests |
| Each spec case (code from the spec's tables) | A positive corpus example of the rule that must report it, in `corpus/{ts,js}/<rule-id>/`; checked by the existing example tests and `ts_js_twins.rs` |
| Library rules without the import | A negative corpus example per library rule |
| Expected track, status, primitive, pqc per case | Inline-source assertions in `crates/torvon-detect/tests/pqc.rs` (track, status, pqc) and `engine_ts.rs` (primitive, algorithm, one finding per call), as those files already do for family |
| `VariantResolver`, `ImportGate`, same-site preference | Unit tests in their modules |
| npm readers | `crates/torvon-detect/tests/manifests_npm.rs`, modeled on `manifests_maven.rs`; a hostile-input case in `manifests_hostile.rs`; library catalogue examples in `corpus/libraries/library-npm-*` |
| End to end | One use of each newly supported API added to `corpus/trees/ts-coverage/`, plus a `package.json`; `scan_manifests.rs` covers the npm entries in the reports |
| Output | Golden files regenerated once, after all rule changes, reviewed by hand |

The "must not regress" list of the spec is already held by the existing tests and corpus; they stay green.

## D-15. Contract impact

- New values only: `track` may appear on `post-quantum`/`hybrid` findings; more findings carry `status` and a known primitive; new `libraries` entries of type `npm`. No property is renamed or removed, no exit code, command or flag changes. Not a breaking change.
- `bom-ref` values change for assets whose primitive changes (spec constraint). Rule ids change for `createECDH` (`elliptic-curve-*` → `ecdh-key-agreement-*`) and for `privateEncrypt`/`publicDecrypt` (`cipher-rsa-*` → `rsa-private-key-operation-*`). Both go in the changelog under "Changed".
