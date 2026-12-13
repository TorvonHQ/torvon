# Feature Specification: JavaScript/TypeScript detection gaps

**Created**: 2026-12-12
**Status**: Draft
**Baseline**: `torvon 0.1.1 (8ad727f) cyclonedx-1.6 rules-204`
**Evidence**: the cases listed in the tables below, one pattern each, with the expected result. They are covered by the project's usual tests (see Verification).

## Terms

- **pqc mark**: `vulnerable`, `post-quantum`, `hybrid`, `not-flagged`, as already emitted.
- **track A**: secrecy is at stake (key agreement, key encapsulation, public-key encryption).
- **track B**: authenticity is at stake (signatures).
- **status `collectable-today`**: data protected by this use can be recorded now and decrypted later. Applies to track A only.
- **CBOM primitive**: `cryptoProperties.algorithmProperties.primitive` (`key-agree`, `kem`, `pke`, `signature`, `unknown`, …).

## Clarifications

### Session 2026-12-12

- Q: How is a call to `crypto.encapsulate(...)`/`crypto.decapsulate(...)` reported, given that Node also accepts RSA, EC, X25519 and X448 keys there, not only ML-KEM? → A: As KEM use without a mark: `not-flagged`, severity `info`, primitive `kem`, algorithm `unspecified`; P03 expects this.
- Q: Do the WebCrypto post-quantum names belong in this delivery? → A: Yes, hybrids included: `ML-KEM-*` and `ML-DSA-*` (Node v24.7.0) and `MLKEM768-P256`, `MLKEM768-X25519`, `MLKEM1024-P384` (Node v26.10.0 and v24.22.0), spelled as in `doc/api/webcrypto.md`.
- Q: What does this delivery cover for `libsodium-wrappers`, whose API uses `crypto_*` names, not `nacl.*`? → A: Its own rules with the `crypto_*` names (signature, box, scalarmult, kx), plus the `crypto_kem_*` KEMs (hybrid X-Wing and ML-KEM-768), names as documented for libsodium 1.0.22.
- Q: Which algorithm name do JWE findings show in the report and the CBOM? → A: The JOSE name as written in the code (`RSA-OAEP-256`, `ECDH-ES+A256KW`), with family `rsa` or `elliptic-curve`, as the JWS rules already report `RS256`.
- Q: How is a library in `devDependencies` (or `"dev": true` in the lockfile) marked? → A: Not apart: every entry takes the context of the manifest file, as the Maven, Gradle and NuGet readers do.

## Baseline result (0.1.1)

| Outcome | Cases |
|---|---|
| Correct | 28 |
| Detected as vulnerable, but track missing where the algorithm name decides it | 21 |
| Detected only as `not-flagged` or informational | 6 |
| Not detected | 30 |
| False positives in the negative cases (comments, unrelated strings, type checks) | 0 |

What already works and must not regress: ESM and CJS imports, `import * as`, `.ts/.tsx/.js/.jsx/.mjs/.cjs/.mts`, local string constants (`const ALG = "rsa"`), test context (`__tests__/` → `context: test`), JWT signature algorithms in `jsonwebtoken`, `jose`, `fast-jwt`, `express-jwt` and `@nestjs/jwt` (all `vulnerable`, track B), `createSign`/`createVerify`, `publicEncrypt`/`privateDecrypt`, `createDiffieHellman`, `getDiffieHellman`, `diffieHellman()`, and zero findings on cases X01–X03.

This spec covers five gaps.

---

## R1. Set track, status and primitive when the algorithm name decides them

### Current behavior
The rules `key-pair-generator-quantum-vulnerable-{js,ts}`, `elliptic-curve-{js,ts}` and `webcrypto-key-quantum-vulnerable-{js,ts}` emit `pqc: vulnerable` with no `track`, no `status` and `primitive: unknown` for every algorithm they match. `subtle.deriveBits` and `subtle.deriveKey` with ECDH are not matched at all.

Cases:

| Case | Code | Emitted | Expected |
|---|---|---|---|
| N02 | `generateKeyPair("rsa-pss", …)` | track - | B |
| N04 | `generateKeyPairSync("ed25519")` | track - | B |
| N05 | `generateKeyPairSync("x25519")` | track - | A, collectable-today |
| N06 | `generateKeyPairSync("dsa", …)` | track - | B |
| N07 | `generateKeyPairSync("dh", …)` | track - | A, collectable-today |
| N13 | `createECDH("secp256k1")` | `elliptic-curve-ts`, track - | A, collectable-today |
| N23, W04, W12 | `subtle.generateKey({ name: "ECDSA", … })` | track - | B |
| W01, W08, W10 | `RSA-OAEP` in `generateKey` / `importKey` / `encrypt` | track - | A |
| W02, W03, X08 | `RSASSA-PKCS1-v1_5`, `RSA-PSS` | track - | B |
| W05 | `generateKey({ name: "ECDH", … })` | track - | A, collectable-today |
| W06 | `Ed25519` | track - | B |
| W07 | `X25519` | track - | A, collectable-today |
| W09 | `subtle.sign({ name: "ECDSA", … })` | track - | B |
| W11 | `subtle.deriveBits({ name: "ECDH", public }, …)` | not detected | A, collectable-today |

### Why
The track says what to migrate and to what: track A goes to ML-KEM, ideally hybrid, and is urgent because of `collectable-today`; track B goes to ML-DSA. In every case above the algorithm name alone decides the track. No dataflow is needed. Leaving it empty makes 21 correct detections look undetermined, and the CBOM says `unknown` for assets whose primitive is known (this is the same defect as issue #12, "CBOM: primitive is unknown when the matched algorithm already determines it").

### Required behavior
- **FR-001**: Allow track, status and primitive to be set per matched algorithm value within a rule, not only per rule. Values without an entry keep the rule's defaults. (Same shape as the per-family primitive map proposed in issue #12. Implement both with one mechanism.)
- **FR-002**: Node `generateKeyPair`/`generateKeyPairSync` key types:

  | Type | track | status | primitive |
  |---|---|---|---|
  | `rsa`, `ec` | none | none | `unknown` |
  | `rsa-pss`, `dsa`, `ed25519`, `ed448` | B | none | `signature` |
  | `x25519`, `x448`, `dh` | A | `collectable-today` | `key-agree` |

- **FR-003**: `createECDH(<curve>)` is key agreement: track A, `collectable-today`, primitive `key-agree`, algorithm = the curve name. Either emit it from a key-agreement rule, or have `elliptic-curve-*` take the values from the call context. Exactly one finding per call (see FR-006).
- **FR-004**: WebCrypto algorithm names, wherever an algorithm object or string is passed to `generateKey`, `importKey`, `sign`, `verify`, `encrypt`, `decrypt`, `deriveBits`, `deriveKey`, `wrapKey`, `unwrapKey`:

  | `name` | track | status | primitive |
  |---|---|---|---|
  | `RSA-OAEP` | A | `collectable-today` (see FR-005) | `pke` |
  | `ECDH`, `X25519`, `X448` | A | `collectable-today` | `key-agree` |
  | `RSASSA-PKCS1-v1_5`, `RSA-PSS`, `ECDSA`, `Ed25519`, `Ed448` | B | none | `signature` |

  Applies to `crypto.subtle`, `globalThis.crypto.subtle`, `window.crypto.subtle`, `self.crypto.subtle` and `webcrypto.subtle` imported from `node:crypto`/`crypto`.
- **FR-005**: RSA public-key encryption (`publicEncrypt`, `privateDecrypt`, WebCrypto `RSA-OAEP`) SHOULD carry `collectable-today`. Today the README documents that TS/JS RSA encryption calls never carry `status`. Ciphertext recorded now is exposed later, exactly like key agreement. If this is changed, update that README limit.
- **FR-006**: The new values must not create a second finding for the same call. The curve passed to an ECDSA/ECDH key is a property of that finding, not a separate finding. Today `elliptic-curve-ts` and `webcrypto-key-quantum-vulnerable-ts` both fire on one `generateKey` call. Merging duplicates in general is out of scope; just don't add new ones.

### Acceptance
Cases N02, N04, N05, N06, N07, N13, N23, W01–W12 and X08 score `OK` (see Verification). `generateKeyPair`/`generateKeyPairSync` with `rsa` or `ec`, and a curve named alone (`namedCurve` in an options object), keep no track. The CBOM primitive of those assets matches the tables above.

---

## R2. Third-party libraries

### Current behavior
Of 16 third-party library cases, only `node-forge` RSA key generation is detected (`forge-rsa-key-size-js`), with `algorithm: unspecified`. `node-forge` signing appears only as an informational `sha256` (`forge-recognized-js`). Everything else gives zero findings.

| Case | Library and call | Emitted |
|---|---|---|
| L01 | `forge.pki.rsa.generateKeyPair({ bits })` | vulnerable, algorithm `unspecified` |
| L02 | forge `privateKey.sign(md)` | informational `sha256` only |
| L03 | forge `publicKey.encrypt(data, "RSA-OAEP")` | nothing |
| L04 | `forge.pki.ed25519.generateKeyPair()` | nothing |
| L05 | forge `cert.sign(privateKey, md)` | only the keygen, no track |
| L06, L07 | `elliptic`: `new EC("secp256k1")`, `new EdDSA("ed25519")` | nothing |
| L08–L11 | `@noble/curves`: `secp256k1.sign`, `p256`, `ed25519.sign`, `x25519.getSharedSecret` | nothing |
| L12 | `new NodeRSA({ b: 2048 })` | nothing |
| L13 | `tweetnacl`: `nacl.sign.keyPair()`, `nacl.box.keyPair()` | nothing |
| L14 | `jsrsasign` `KEYUTIL.generateKeypair("RSA", 2048)` | nothing |
| L15 | `openpgp.generateKey({ type: "rsa", … })` | nothing |
| L17 | `ssh2` `utils.generateKeyPairSync("ecdsa", …)` | nothing |
| L18 | `selfsigned.generate(…)` | nothing |

### Why
In Node codebases, much of the asymmetric crypto runs through these libraries instead of `node:crypto`. Today a repository that signs with `@noble/curves` or `tweetnacl` produces zero findings, and a report that says "0 vulnerable" is read as "nothing to migrate".

### Required behavior
Rules are keyed on the import source, so that generic method names (`sign`, `encrypt`) only match in files that import the library (ESM `import` or CJS `require`, including destructuring and namespace imports).

- **FR-007** `node-forge`:
  - `pki.rsa.generateKeyPair` → algorithm `RSA` (not `unspecified`), track none, key size kept as a property.
  - `pki.ed25519.generateKeyPair` / `.sign` → `Ed25519`, B.
  - `<key>.sign(md)` → `RSA`, B, signature.
  - `<key>.encrypt(data, scheme?)` / `<key>.decrypt` → `RSA`, A, `collectable-today`, `pke`. The scheme (`RSAES-PKCS1-V1_5` by default, `RSA-OAEP`) is not recorded: a finding has no property for it, and adding one changes the CBOM contract.
  - `<cert|csr>.sign(key, md)` → `RSA`, B, signature (certificate signing).
- **FR-008** `elliptic`: `new (require("elliptic").ec)(<curve>)` / `new EC(<curve>)` → curve name, vulnerable; `.sign` → B; `.derive` → A, `collectable-today`. `new EdDSA("ed25519")` → `Ed25519`, B.
- **FR-009** `@noble/curves` (any import path under `@noble/curves/`): the curve objects `secp256k1`, `p256`, `p384`, `p521`, `ed25519`, `ed448`, `x25519`, `x448`, `bls12_381`. `.sign`/`.verify` on `secp256k1`, `p256`, `p384`, `p521`, `ed25519`, `ed448` and `schnorr` → B (`bls12_381` signs through `longSignatures`/`shortSignatures` and is left to key generation). `.getSharedSecret` on any of these objects → A, `collectable-today`, `key-agree`. Other calls on `x25519`/`x448` (such as `getPublicKey`) are not reported: they derive from a secret key whose generation is reported. Key generation (`utils.randomPrivateKey`, `utils.randomSecretKey`, `keygen`) → vulnerable, track per curve object (`ed*` → B, `x*` → A, others none).
- **FR-010** `tweetnacl` and `tweetnacl-ts`: `nacl.sign*` → `Ed25519`, B. `nacl.box*` and `nacl.scalarMult` → `X25519`, A, `collectable-today`. `nacl.secretbox` stays out (symmetric).
- **FR-010a** `libsodium-wrappers` and `libsodium-wrappers-sumo` expose the C library's `crypto_*` names, not `nacl.*` (libsodium.js README). In files that import them:
  - `crypto_sign*` → `Ed25519`, vulnerable, B, `signature`;
  - `crypto_box*` (including `crypto_box_seal`), `crypto_scalarmult` and `crypto_scalarmult_base`, `crypto_kx_*` → `X25519`, vulnerable, A, `collectable-today`, `key-agree`. `crypto_scalarmult_ed25519*` and `crypto_scalarmult_ristretto255*` stay out (group arithmetic, not key agreement); `crypto_secretbox*` stays out (symmetric);
  - `crypto_kem_keypair`, `crypto_kem_seed_keypair`, `crypto_kem_enc`, `crypto_kem_dec` → `X-Wing`, `pqc: hybrid`, A, `kem` (the generic KEM uses X-Wing, ML-KEM768 combined with X25519, since libsodium 1.0.22);
  - `crypto_kem_mlkem768_*` → `ML-KEM-768`, `post-quantum`, A, `kem`.
- **FR-011** `node-rsa`: `new NodeRSA(...)` → `RSA`, vulnerable; `.sign`/`.verify` → B; `.encrypt`/`.decrypt` → A.
- **FR-012** `jsrsasign`: `KEYUTIL.generateKeypair("RSA"|"EC", …)` → vulnerable. `new KJUR.crypto.Signature({ alg })` with `SHA*withRSA`, `SHA*withECDSA`, `SHA*withRSAandMGF1` → B.
- **FR-013** `openpgp`: `generateKey({ type })` with `rsa`, `ecc`, `curve25519` or `curve448` → vulnerable, track none (PGP keys sign and encrypt), algorithm = the `type` value. The `curve`/`curveName` value is not captured, so each call gives one finding; a call without `type` (library default) is not reported.
- **FR-014** `ssh2`: `utils.generateKeyPairSync|generateKeyPair(<type>)` with `rsa`, `ecdsa`, `ed25519` → vulnerable, `ed25519` → B.
- **FR-015** `selfsigned`: `generate(...)` → certificate key and signature, vulnerable, B, `signature`. The algorithm is the `keyType` value when written (`rsa`, or `ec` with `curve`), `RSA` otherwise: `keyType` defaults to `rsa` and `keySize` to 2048 in v5 (package README and `index.js`).

### Acceptance
Cases L01–L15, L17 and L18 score `OK`. Each FR-010a group has a positive example. L16 (`ethers`) is out of scope. Add negative cases for each library: a file that calls `.sign(...)` or `.encrypt(...)` without importing the library must produce no finding from these rules.

---

## R3. Post-quantum use in JavaScript/TypeScript

### Current behavior
Post-quantum use is detected only in Java (README, "Limits of this version"). In JS/TS, all six cases give zero findings, so a migrated file is indistinguishable from a file with no cryptography. The coverage block already reports `no_post_quantum_detection: ["ts"]`.

| Case | Code | Emitted |
|---|---|---|
| P01 | `generateKeyPairSync("ml-kem-768")` | nothing |
| P02 | `generateKeyPairSync("ml-dsa-65")` | nothing |
| P03 | `crypto.encapsulate(pub)` | nothing |
| P04 | `generateKeyPairSync("slh-dsa-sha2-128s")` | nothing |
| P05 | `@noble/post-quantum` `ml_kem768.keygen()` | nothing |
| P06 | `@noble/post-quantum` `ml_dsa65.sign(...)` | nothing |

### Why
Without it the scan can count what still has to migrate, but not what already did. Users can't measure progress, the CBOM doesn't contain the new assets, and a gate can't tell "migrated" from "no crypto".

### Required behavior
- **FR-016** Node `node:crypto`, key types passed to `generateKeyPair`/`generateKeyPairSync`:
  - `ml-kem-512|768|1024` → `pqc: post-quantum`, track A, primitive `kem`;
  - `ml-dsa-44|65|87` → `post-quantum`, track B, `signature`;
  - `slh-dsa-*` (all twelve SHA2/SHAKE parameter sets) → `post-quantum`, track B, `signature`.

  Node added ML-DSA key types in v24.6.0 and ML-KEM key types with `crypto.encapsulate()`/`crypto.decapsulate()` in v24.7.0, built against OpenSSL ≥ 3.5 (Node `doc/api/crypto.md`, the `changes` entries of `KeyObject` and `crypto.encapsulate`).
- **FR-017** `crypto.encapsulate(...)` / `crypto.decapsulate(...)` → KEM use, `not-flagged`, severity `info`, no track, primitive `kem`, algorithm `unspecified`. These calls also accept `rsa`, `ec`, `x25519` and `x448` keys (Node `doc/api/crypto.md`), so the call alone does not prove ML-KEM; an ML-KEM key generated in the same file is reported `post-quantum` by FR-016.
- **FR-018** `@noble/post-quantum` (any import path under it): `ml_kem512|768|1024` → `post-quantum`, A, `kem`; `ml_dsa44|65|87` → `post-quantum`, B, `signature`; `slh_dsa_*` → `post-quantum`, B, `signature`. The hybrid exports of `hybrid.js` → `pqc: hybrid`, A, `kem`: `ml_kem768_x25519` (X-Wing; there is no `XWing` alias), `ml_kem768_p256`, `ml_kem1024_p384`, `KitchenSink_ml_kem768_x25519`, `QSF_ml_kem768_p256`, `QSF_ml_kem1024_p384` (package README).
- **FR-018a** WebCrypto post-quantum and hybrid names, in the same positions as FR-004 plus `encapsulateBits`, `encapsulateKey`, `decapsulateBits`, `decapsulateKey`:
  - `ML-KEM-512|768|1024` → `post-quantum`, track A, `kem`;
  - `ML-DSA-44|65|87` → `post-quantum`, track B, `signature`;
  - `MLKEM768-P256`, `MLKEM768-X25519`, `MLKEM1024-P384` → `hybrid`, track A, `kem`.

  Node added ML-KEM and ML-DSA to Web Crypto in v24.7.0 and the hybrid KEM algorithms in v26.10.0 and v24.22.0 (Node `doc/api/webcrypto.md`, History). These names are exactly as Node spells them.
- **FR-019** Use the same fields, severity and CBOM output as the existing Java post-quantum rules, including `nistQuantumSecurityLevel` per parameter set where Java sets it.
- **FR-020** Remove `ts` and `js` from `no_post_quantum_detection` and update the README limits once FR-016–FR-018a ship.
- **FR-021** Keep the existing caveat: `post-quantum` says a name was matched, not that it is used correctly.

### Acceptance
P01, P02 and P04–P06 score `OK` as `post-quantum`; P03 scores `OK` as `not-flagged` KEM use (FR-017). Each FR-018a name passed to `subtle.generateKey` gives one finding with the values of FR-018a. The summary line's post-quantum count and the CBOM show them. A file with only ML-KEM/ML-DSA use is no longer reported with zero findings.

---

## R4. Read `package.json` and npm lockfiles

### Current behavior
`package.json` is skipped as `not-source`, and `libraries` is empty even when it declares cryptographic libraries. Maven, Gradle and NuGet manifests are already read against a built-in list of cryptographic libraries.

### Why
For JS users this is the first expected signal: which crypto libraries the project depends on. It also covers code the scanner can't see (inside `node_modules`, or behind wrappers), because the dependency is declared even when the call isn't visible.

### Required behavior
- **FR-022** Read `package.json` (`dependencies`, `devDependencies`, `optionalDependencies`, `peerDependencies`) with the same model, output and limits as the Maven/Gradle/NuGet readers: library entries in `libraries`, in the CBOM and in the HTML report, with no pqc mark (as for other dependency entries today). Entries of all four objects take the context of the manifest file, as the existing readers do; `devDependencies` is not marked separately.
- **FR-023** Read `package-lock.json` (lockfileVersion 2 and 3, the `packages` map) for resolved versions and transitive crypto libraries. `yarn.lock` and `pnpm-lock.yaml` SHOULD follow. Lockfiles inside `node_modules` stay excluded.
- **FR-024** Seed the built-in list with at least: `jsonwebtoken`, `jose`, `node-jose`, `fast-jwt`, `express-jwt`, `passport-jwt`, `jwks-rsa`, `@nestjs/jwt`, `node-forge`, `elliptic`, `@noble/curves`, `@noble/ed25519`, `@noble/secp256k1`, `@noble/post-quantum`, `tweetnacl`, `libsodium-wrappers`, `node-rsa`, `jsrsasign`, `openpgp`, `ssh2`, `selfsigned`, `@peculiar/webcrypto`, `@peculiar/x509`, `pkijs`, `secp256k1`.
- **FR-025** Workspaces: every `package.json` found in the scanned tree (outside excluded folders) is read. Each library entry records the manifest path.

### Acceptance
A `package.json` that declares 16 of the listed libraries produces 16 library entries. The summary line no longer counts it as `not-source`. `torvon validate` passes on the resulting CBOM.

---

## R5. JWE key management algorithms

### Current behavior
`jwt-asymmetric-algorithm-ts` and `jose-asymmetric-algorithm-ts` recognize JWS signature algorithms (`RS*`, `PS*`, `ES*`, `EdDSA`) in `setProtectedHeader({ alg })`, `algorithm:` options and `algorithms: [...]`. JWE key management algorithms in the same positions are ignored:

| Case | Code | Emitted |
|---|---|---|
| J08 | `new CompactEncrypt(…).setProtectedHeader({ alg: "RSA-OAEP-256", enc: "A256GCM" })` | nothing |
| J09 | `new EncryptJWT({}).setProtectedHeader({ alg: "ECDH-ES+A256KW", enc: "A256GCM" })` | nothing |

### Why
JWE encrypts data. When the content key is wrapped with RSA or derived with ECDH-ES, a recorded token can be decrypted later. That makes it track A and `collectable-today`, the first class to migrate. Today it is invisible, while the less urgent JWS case is reported.

### Required behavior
- **FR-026** In the same syntactic positions the JWS rules already use (`setProtectedHeader({ alg })`, `alg:` in header objects, `keyManagementAlgorithms: [...]`, and the algorithm argument of `jose` calls: the second of `importSPKI`, `importPKCS8`, `importX509` and `importJWK`, the first of `generateKeyPair`), recognize:
  - `RSA1_5`, `RSA-OAEP`, `RSA-OAEP-256`, `RSA-OAEP-384`, `RSA-OAEP-512` → family `rsa`, vulnerable, track A, `collectable-today`, primitive `pke`;
  - `ECDH-ES`, `ECDH-ES+A128KW`, `ECDH-ES+A192KW`, `ECDH-ES+A256KW` → family `elliptic-curve`, vulnerable, track A, `collectable-today`, primitive `key-agree`.

  The algorithm is the JOSE name as written in the code, as the JWS rules report `RS256`.
- **FR-027** Symmetric JWE algorithms (`dir`, `A*KW`, `A*GCMKW`, `PBES2-*`) and `enc` values are not vulnerable. At most they are informational inventory.
- **FR-028** Apply to `jose`, `node-jose` and any JWT library rule that already reads `alg`.

### Acceptance
J08 and J09 score `OK`. J01–J07 and J10–J12 unchanged.

---

## Out of scope for this spec

Merging duplicate findings on one line, severity of `hardcoded-key-length` and of the fixed cipher-suite/protocol rules, default excludes for `dist/` and minified bundles, parsing Node TLS option strings (`ecdhCurve`, `sigalgs`, `ciphers`), `.vue`/`.svelte`, template literals, function aliases, values from env/config, the `jsonwebtoken` default algorithm, a filter or gate by pqc mark. These are tracked separately.

## Constraints

- No change to exit codes, command names or existing flags. Scanning stays offline and read-only.
- New rules are data in `crates/torvon-rules/rules/*.toml`, like the existing ones. A rule format change (FR-001) must keep old rules valid without edits.
- The CBOM `bom-ref` includes the primitive. Assets whose primitive changes will get new `bom-ref` values: regenerate `corpus/golden/*` and note it in the changelog.
- No key or certificate material in fixtures or output.
- `scripts/check.sh` passes.

## Verification

Tests follow the project's current model and cover the corrections only, with no separate test harness:

- each case named in R1–R5 becomes a positive corpus example of the rule that must report it (`corpus/ts/<rule-id>/`, `corpus/js/<rule-id>/`), and each library rule gets a negative example without the import;
- the values a case expects (track, status, primitive, pqc, algorithm) are asserted in the existing integration tests of `torvon-detect` (inline sources, as `tests/pqc.rs` does);
- the loader changes are tested in `torvon-rules/tests`; the npm readers in a `manifests_npm.rs` beside the Maven and NuGet ones;
- each newly supported API gets one use in the `ts-coverage` tree, and the golden files are regenerated and reviewed.

Run once every requirement above is implemented:

```sh
scripts/check.sh
```

A case "scores `OK`" when the tests above pass it. Done when: every case named in R1–R5 scores `OK`, the existing tests (which hold the "must not regress" list) still pass, the existing negative examples still produce no findings, and `torvon validate` accepts the regenerated golden CBOMs.
