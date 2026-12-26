# Feature Specification: Name and classify CBOM assets correctly

**Feature Branch**: `bugfix/009-cbom-asset-accuracy`

**Created**: 2026-12-25

**Status**: Draft

**Baseline**: `torvon 0.1.3 (8c23480) cyclonedx-1.6 rules-290`. `0d40e52` gives the same results.

**Input**: Issue #55 reports five errors in the CBOM of `torvon scan repo`. All five reproduce. The scan finds the uses; the CBOM names or classifies them wrongly.

## Terms

- **Asset**: a component of type `cryptographic-asset`. Assets with the same kind, name, primitive and key size are merged into one, with every location.
- **Finding**: one match of one rule, written as `torvon:finding:<n>:<field>` on its asset.
- **Written name**: the algorithm name as it stands in the source, such as `sha1`.
- **Canonical name**: the one name Torvon gives the algorithm, such as `SHA-1`.
- **pqc mark, track, status, family**: as in `docs/reference/cbom-format.mdx`.

## Baseline result

| # | Code | Emitted today | Cause |
|---|---|---|---|
| 1 | `Cipher.getInstance("RC4")` | `RC4`, `block-cipher` | One fixed `primitive` per cipher rule |
| 1 | `Cipher.getInstance("AES/GCM/NoPadding")`, `new AesGcm(…)`, `createCipheriv("aes-256-gcm", …)` | `block-cipher`, no `mode` | Same, and the contract has no mode |
| 1 | `Cipher.getInstance("ChaCha20-Poly1305")` | `block-cipher` | Same |
| 1 | `subtle.encrypt({ name: "AES-GCM", … })` | primitive `unknown` | `webcrypto-recognized-*` sets no primitive for it |
| 2 | `KeyPairGenerator g = KeyPairGenerator.getInstance("RSA"); g.initialize(1024);` | `RSA` with no size, and `unspecified` with size 1024 | Two rules, two assets, never joined |
| 2 | `generateKeyPairSync("rsa", { modulusLength: 1024 })`, `RSA.Create(1024)` | Same split, in one call | Same |
| 3 | `new IvParameterSpec(iv)`, `new PBEKeySpec(…)` | Algorithms with the class name | `algorithm_match` captures the class name |
| 4 | `sha1` (JS), `SHA1` (Java, C#), `SHA-1` (Java) | Three hash assets | The merge key holds the written name |
| 5 | `rsa.SignData(d, HashAlgorithmName.SHA1, RSASignaturePadding.Pkcs1)` | `SHA1` as `hash` and `SHA1` as `signature`; RSA is not named, family `unknown` | The rule captures only the hash |
| 5 | The same call with `SHA256` | `SHA256` as `hash` and `unspecified` as `signature` | `algorithm = "unspecified"` in the rule |

Because `unspecified` assets merge on size alone, one `unspecified` 1024 asset holds locations from unrelated keys, in different languages.

What is right today and must not regress: Java `SHA1withRSA` gives one `signature` asset marked `vulnerable`; the signature findings of row 5 are already `high`, `vulnerable`, track B; Java `RSAKeyGenParameterSpec(1024, …)` gives `RSA` with size 1024.

## Clarifications

### Session 2026-12-25

- Q: Is the asset named `RSA-1024` or `RSA`? → A: `RSA`, with the size in `parameterSetIdentifier` and `torvon:key-size`, as `rsa-key-size-java` already does.
- Q: When is a size joined to an algorithm? → A: Only when the code proves both belong to the same key. Otherwise the output stays as today.
- Q: How are equivalent names found? → A: From an explicit list. No rule that only ignores case and hyphens: `SHA-256` and `SHA3-256` are different algorithms, and so are `SHA-512` and `SHA-512/256`.
- Q: Is the written name lost? → A: No. It is kept on the finding.
- Q: Does a class such as `IvParameterSpec` leave the CBOM? → A: No. The evidence stays, as related cryptographic material.
- Q: Does a small key change the severity? → A: Yes, to `critical`, in its own pull request (R6). The stricter `--fail-on critical` is marked as breaking.
- Q: Does the contract version change? → A: No. A new CycloneDX field and a new optional `torvon:` property are additions. A document with both passes `torvon validate` at the baseline.
- Q: When an algorithm and its size are two findings, which becomes `critical`? → A: The one that carries the size, once joined. The one that only names the algorithm stays `high`.

### Session 2026-12-26

- Q: Are the changes that can affect existing users announced as breaking? → A: Yes. The pull requests of R2 to R7, which rename or move assets or raise a severity, are marked breaking, following the commit convention, so users see them in the release notes. The changelog is not edited by hand.
- Q: Does the placeholder `algorithm-parameter` stay in the list of algorithms? → A: No. It becomes related cryptographic material. The finding and its severity do not change.
- Q: Do the Bouncy Castle classes keep their class names in the CBOM? → A: No. They are named after their algorithm (R7).

## User Scenarios & Testing *(mandatory)*

The reader of the CBOM is the user: someone who makes an inventory of the cryptography in a code base, or who fails a build on `--fail-on`.

Priorities follow the order of delivery, one pull request per story. In each acceptance scenario, the code on the left of `→` is in the scanned tree, `torvon scan repo` runs, and the output shows what is on the right.

### User Story 1 - R2: A key size belongs to its algorithm (Priority: P1)

A reader sees which key has which size: one `RSA` asset with size 1024, not an `RSA` with no size beside an `unspecified` 1024 that mixes unrelated keys. Issue point 2.

**Why this priority**: Today the size is detached from its algorithm and unrelated keys are merged, so the inventory is wrong. R6 needs it.

**Independent Test**: Scan the Java, JS, TS and C# key generation code of the issue and check the assets and their locations.

**Acceptance Scenarios**:

1. Java `RSA` with `initialize(1024)` → one asset `RSA`, `parameterSetIdentifier` `1024`, two findings, both lines under `evidence.occurrences`.
2. `generateKeyPairSync("rsa", { modulusLength: 1024 })` and `RSA.Create(1024)` → one asset with the algorithm and the size, and no `unspecified` asset.
3. An `RSA` 1024 and an `RSA` 2048 in one file → two assets. No size reaches the wrong key.
4. Two methods that both name their variable `g`, one RSA with 2048 and one EC with 256 → each size on its own algorithm.
5. Each case of FR-008 → same assets and findings as the baseline.
6. Java `KeyGenerator.getInstance("AES")` with `init(128)` → `AES` with size 128.

---

### User Story 2 - R1: Primitive and mode follow the algorithm name (Priority: P2)

A reader sees `RC4` as a stream cipher, `AES/GCM` as authenticated encryption, and the mode when the source states it. Issue point 1.

**Why this priority**: A wrong primitive misclassifies the asset in every inventory built from the CBOM.

**Independent Test**: Scan cipher uses with each name of the FR-001 table and check `primitive` and `mode`.

**Acceptance Scenarios**:

1. `Cipher.getInstance("RC4")` → `stream-cipher`, no mode.
2. `Cipher.getInstance("AES/GCM/NoPadding")` → `ae`, mode `gcm`.
3. `Cipher.getInstance("ChaCha20-Poly1305")` → `ae`, no mode.
4. `Cipher.getInstance("AES/CBC/PKCS5Padding")` → `block-cipher`, mode `cbc`.
5. `Cipher.getInstance("AES/XTS/NoPadding")` → `block-cipher`, mode `other`.
6. `Cipher.getInstance("AES")` → `block-cipher`, no mode.
7. `createCipheriv("aes-256-gcm", …)`, `new AesGcm(…)` and Web Crypto `AES-GCM` → `ae`, mode `gcm`.

---

### User Story 3 - R5: A C# signature names its algorithm (Priority: P3)

A reader sees `SHA1withRSA` for a C# RSA signature, as for the Java one, not a `SHA1` hash beside a signature that does not name RSA. Issue point 5.

**Why this priority**: RSA signatures are missing from the inventory by name and family. It comes before R4 and writes the canonical form directly, so R4 does not change it again.

**Independent Test**: Scan C# sign and verify calls with each padding and check the asset name, primitive and family.

**Acceptance Scenarios**:

1. `rsa.SignData(d, HashAlgorithmName.SHA1, RSASignaturePadding.Pkcs1)` → one asset `SHA1withRSA`, `signature`, `vulnerable`, family `rsa`, severity `high`; no `hash` asset for that line.
2. The same with `SHA256` → `SHA256withRSA`; no `unspecified`.
3. The same with `Pss` → `SHA1withRSAandMGF1`.
4. `ecdsa.SignData(d, HashAlgorithmName.SHA256)` → no RSA anywhere.
5. `SHA1.Create()` in the same file → its own `SHA-1` hash asset.

---

### User Story 4 - R4: One algorithm, one asset (Priority: P4)

A reader sees one `SHA-1` asset with every place it is used, whatever each language calls it, and can still see what the source says. Issue point 4.

**Why this priority**: Duplicate assets make counting and tracking an algorithm unreliable.

**Independent Test**: Scan one tree that writes the same algorithm in several ways and check the asset count, locations and written names.

**Acceptance Scenarios**:

1. `MessageDigest.getInstance("SHA-1")`, `MessageDigest.getInstance("SHA1")`, `createHash("sha1")` and `SHA1.Create()` in one tree → one hash asset `SHA-1`, four locations, and the written name on each finding that differs.
2. `SHA-256`, `SHA3-256`, `SHA-512` and `SHA-512/256` → four assets.
3. `SHA1withRSA`, `SHA1WithRSA`, `RSA-SHA1` and `sha1WithRSAEncryption` → one signature asset `SHA1withRSA`.
4. An unlisted name keeps its spelling and has no `name-as-written`.
5. The `hybrid-kem` golden results do not change in classification.

---

### User Story 5 - R3: A class name is not an algorithm (Priority: P5)

A reader does not find `IvParameterSpec` or `PBEKeySpec` in the list of algorithms. The evidence stays, as related cryptographic material or under the algorithm the class is for. Issue point 3.

**Why this priority**: These entries are noise among the algorithms. FR-013 needs the written name of R4, so it comes after R4.

**Independent Test**: Scan each class of the FR-012 table and check the asset kind, name and type.

**Acceptance Scenarios**:

1. `new IvParameterSpec(iv)` → no algorithm asset; one material asset of type `initialization-vector`; the finding keeps file, line and rule id.
2. `new PBEKeySpec(pw, salt, 1000, 256)` → one material asset of type `password`; no value from the call is in any output.
3. `new RSAPublicKeySpec(…)` → asset `RSA`, still `vulnerable`, family `rsa`.
4. `new DHParameterSpec(prime, generator, 2048)` → no `algorithm-parameter` algorithm; the hardcoded parameter finding is on a material asset of type `other`, still `high`.

---

### User Story 6 - R6: A small key is critical (Priority: P6)

A user who fails the build on `--fail-on critical` is stopped by an RSA-1024 generation and not by an RSA-2048 one.

Not in issue #55; found while reproducing point 2. At the baseline an RSA-1024 and an RSA-2048 generation get the same `high`. The rule format has `severity_by_key_size`, but no built-in rule uses it, and the loader accepts it only on a rule with a static algorithm `RSA`, `DSA` or `DH`.

**Why this priority**: It changes severity and exit codes, so it is delivered alone. It needs R2.

**Independent Test**: Scan key generations around 2048 bits and check the severities and the exit code.

**Acceptance Scenarios**:

1. RSA with 1024 or 2047 → `critical`. RSA with 2048 or 3072 → `high`.
2. RSA with no known size → `high`, as today.
3. EC with 256 and AES with 128 → severity as at the baseline.
4. `initialize(1024)` on a generator passed as a parameter → `high`, as today.
5. `--fail-on critical` exits with 1 on case 1 with 1024, and with 0 on 2048.
6. `KeyPairGenerator.getInstance("RSA")` with `initialize(1024)` → the `initialize` finding is `critical`, the `getInstance` finding `high`.

### User Story 7 - R7: A Bouncy Castle class is named after its algorithm (Priority: P7)

A reader sees `AES`, `SHA-1` and `RSA` for Bouncy Castle code, not `AESEngine`, `SHA1Digest` and `RSAEngine`. Issue point 3.

**Why this priority**: These are the class names that remain after R3. It needs the list and the written name of R4.

**Independent Test**: Scan Bouncy Castle classes of each rule and check names, primitives and written names.

**Acceptance Scenarios**:

1. `new AESEngine()` and `Cipher.getInstance("AES")` → one `block-cipher` asset `AES`; the first finding has `name-as-written` `AESEngine`.
2. `new SHA1Digest()` → `SHA-1`, `hash`.
3. `new RSAEngine()` → `RSA`, still `vulnerable`, family `rsa`.
4. `new GCMBlockCipher(new AESEngine())` → `GCM` with `ae` and mode `gcm`, and `AES` on its own asset.
5. `new PaddedBufferedBlockCipher(…)` → `unspecified`, with the class as written name.
6. `new DSADigestSigner(new ECDSASigner(), digest)` → the wrapper is `unspecified`, the inner signer `ECDSA`; nothing is named `DSA`.

### Edge Cases

- `getInstance(name)` with `name` a parameter: the size finding stays, with an `unspecified` asset (FR-008).
- A generator that is a field, is assigned again, or receives two different sizes: nothing is joined (FR-008).
- A DSA call with `divisorLength` and `modulusLength`, in any order: the size is `modulusLength` (FR-009).
- Names that look alike but differ, such as `SHA-256` and `SHA3-256`, stay apart (FR-015, FR-017).
- A C# signature with the padding in a variable, or an ECDSA call: RSA is not inferred (FR-025).
- A written name that is not in the list of equivalent names stays as written (FR-015).
- The same input in another file order gives the same output (FR-029).

## Requirements *(mandatory)*

### Functional Requirements

#### R1. Primitive and mode follow the algorithm name

- **FR-001**: The primitive follows the written name. Use the existing `by_algorithm` entries of the rule format.

  | Names, any letter case | Primitive |
  |---|---|
  | `RC4`, `ARCFOUR`, `rc4-40` and the other `rc4-*` names; `PBEWithSHA1AndRC4_40`, `PBEWithSHA1AndRC4_128` | `stream-cipher` |
  | `ChaCha20`, `Salsa20`, `XSalsa20` | `stream-cipher` |
  | `ChaCha20-Poly1305`, C# `ChaCha20Poly1305` | `ae` |
  | AES or another block cipher with GCM, CCM, OCB or EAX | `ae` |
  | C# `AesGcm`, `AesCcm`; Web Crypto `AES-GCM` | `ae` |
  | Web Crypto `AES-CBC`, `AES-CTR` | `block-cipher` |
  | Web Crypto `SHA-256`, `SHA-384`, `SHA-512` | `hash` |
  | Web Crypto `HMAC` | `mac` |
  | Web Crypto `PBKDF2`, `HKDF` | `kdf` |
  | Any other name the cipher rules match | `block-cipher`, as today |

- **FR-002**: Apply the same to the Bouncy Castle rules: `RC4Engine`, `ChaChaEngine`, `ChaCha7539Engine`, `XChaCha20Engine`, `Salsa20Engine` and `XSalsa20Engine` are `stream-cipher`; `GCMBlockCipher`, `CCMBlockCipher`, `EAXBlockCipher`, `OCBBlockCipher`, `GCMSIVBlockCipher`, `ChaCha20Poly1305` and `XChaCha20Poly1305` are `ae`.
- **FR-003**: Write the mode in `cryptoProperties.algorithmProperties.mode` when the name states it. CycloneDX 1.6 allows `cbc`, `ecb`, `ccm`, `gcm`, `cfb`, `ofb`, `ctr`, `other` and `unknown`. A stated mode outside the first seven, such as XTS or OCB, is `other`. A mode applies to a symmetric cipher only (`block-cipher` or `ae`): `RSA/ECB/…` gets none.
- **FR-004**: Write no mode when the name states none (`AES`, `RC4`, `ChaCha20-Poly1305`). Do not write the default of a provider.
- **FR-005**: The mode is part of what makes two assets the same. It is read back by `from_cbom_json`, so a document that is read and written again does not change.

#### R2. A key size belongs to its algorithm

- **FR-006**: When the code proves that a size and an algorithm belong to the same key, both findings point to one asset that has the algorithm name, its primitive and the size. No `unspecified` asset is written for that size.
- **FR-007**: These cases are proof:

  | Language | Proof |
  |---|---|
  | JS, TS | The type and `modulusLength` are arguments of the same `generateKeyPair` or `generateKeyPairSync` call |
  | C# | The size is an argument of the same `RSA.Create`, `DSA.Create` or constructor call that names the algorithm |
  | Java | A local variable is declared with `KeyPairGenerator.getInstance(<name>)` or `KeyGenerator.getInstance(<name>)`, and `initialize` or `init` is called on that variable in the same block; the name is a literal or a same-file constant |

- **FR-008**: These cases are not proof, and the output stays as today, with an `unspecified` asset for the size: the generator is a parameter or a field; the variable is assigned again; the name cannot be resolved; the same generator receives two different sizes; the C# size is set through `KeySize`.
- **FR-009**: A size keeps its meaning. `divisorLength` is not the size of a DSA key, so it is never joined. When a call has both, in any order, the size is `modulusLength`. At the baseline such a call gives one key length finding, and it still does.
- **FR-010**: No finding is lost or added. In this item, rule ids, severities, lines, pqc marks, track and status stay as they are. One exception: two keys of different algorithms and the same size, generated on one line, give two size findings where the baseline gives one.

#### R3. A class name is not an algorithm

- **FR-011**: The contract can say that an asset is related cryptographic material that is not a key, with its CycloneDX type. It is written as `assetType: related-crypto-material` with `relatedCryptoMaterialProperties.type`, and it reads back unchanged. Assets of kind `key` are written as today.
- **FR-012**: The Java parameter and key specification classes give these assets:

  | Class | Asset | Name | Type or primitive |
  |---|---|---|---|
  | `IvParameterSpec`, `GCMParameterSpec` | material | `initialization-vector` | `initialization-vector` |
  | `ChaCha20ParameterSpec` | material | `nonce` | `nonce` |
  | `PBEKeySpec` | material | `password` | `password` |
  | `KeyParameter` (Bouncy Castle) | material | `secret-key` | `secret-key` |
  | `PSSParameterSpec`, `OAEPParameterSpec`, `MGF1ParameterSpec`, `PBEParameterSpec`, `RC2ParameterSpec`, `RC5ParameterSpec` | material | `pss-parameters`, `oaep-parameters`, `mgf1-parameters`, `pbe-parameters`, `rc2-parameters`, `rc5-parameters` | `other` |
  | `DESKeySpec`, `DESedeKeySpec` | algorithm | `DES`, `3DES` | `block-cipher` |
  | `RSA…KeySpec`, `DSA…KeySpec`, `DH…KeySpec`, `EC…KeySpec` | algorithm | `RSA`, `DSA`, `DH`, `EC` | `unknown`, as today |

- **FR-013**: The class name is kept as the written name of the finding (FR-016). Severity, pqc mark and family do not change.
- **FR-014**: Only the kind of material is written. Never the value of an IV, nonce, salt, password or key.

- **FR-035**: The `hardcoded-algorithm-parameter-*` rules (Java, C#, JS, TS) give a material asset named `algorithm-parameter` with type `other`, not an algorithm. The finding, its severity and its pqc mark do not change.

#### R4. One algorithm, one asset

- **FR-015**: A list of equivalent names, held as data in `torvon-rules`, gives the canonical name. A name that is not in the list stays as written. The comparison ignores letter case and nothing else. An entry may be limited to one language.
- **FR-016**: When the written name differs from the asset name, the finding carries it in a new optional property, `torvon:finding:<n>:name-as-written`. The findings JSON carries it too. It passes the same text guard as an algorithm name.
- **FR-017**: The list covers at least:

  | Canonical | Written |
  |---|---|
  | `MD5` | `md5`, `MD5CryptoServiceProvider`, `MD5Cng` |
  | `SHA-1` | `sha1`, `SHA1`, `sha-1`, `SHA1CryptoServiceProvider`, `SHA1Cng`, `SHA1Managed`; `SHA` in Java only |
  | `SHA-224`, `SHA-256`, `SHA-384`, `SHA-512` | the form without the hyphen; for the last three also the C# `Managed`, `Cng` and `CryptoServiceProvider` classes |
  | `SHA-512/224`, `SHA-512/256` | `sha512-224`, `sha512-256`, `SHA512/224`, `SHA512/256` |
  | `SHA3-256`, `SHA3-384`, `SHA3-512` | C# `SHA3_256`, `SHA3_384`, `SHA3_512` |
  | `RSA` | `rsa`, `RSACryptoServiceProvider`, `RSACng`, `RSAOpenSsl` |
  | `DSA` | `dsa`, `DSACryptoServiceProvider`, `DSACng`, `DSAOpenSsl` |
  | `EC` | `ec` |
  | `ECDSA` | `ECDsa`, `ECDsaCng`, `ECDsaOpenSsl` |
  | `ECDH` | `ECDiffieHellman`, `ECDiffieHellmanCng`, `ECDiffieHellmanOpenSsl` |
  | `DH` | `dh`, `DiffieHellman` |
  | `RC4` | `rc4`, `ARCFOUR` |
  | `3DES` | `DESede`, `TripleDES`, `des3`, `TripleDESCryptoServiceProvider`, `TripleDESCng` |
  | `AES` | `Aes`, `AesCng`, `AesManaged`, `AesCryptoServiceProvider` |
  | `AES-GCM`, `AES-CCM` | `AesGcm`, `AesCcm` |
  | `ChaCha20-Poly1305` | `chacha20-poly1305`, `ChaCha20Poly1305` |
  | `<hash>withRSA`, with `<hash>` one of `MD5`, `SHA1`, `SHA224`, `SHA256`, `SHA384`, `SHA512` | other letter cases, `RSA-<hash>`, `<hash>WithRSAEncryption` |
  | `<hash>withECDSA`, with `<hash>` one of `SHA1`, `SHA224`, `SHA256`, `SHA384`, `SHA512` | other letter cases, `ecdsa-with-<hash>` |

- **FR-018**: Names that state a mode, a padding or a size (`AES/GCM/NoPadding`, `aes-256-gcm`) are not merged with `AES` or with each other.
- **FR-019**: The canonical name is applied after the rule filter, `by_algorithm`, the family and the hybrid KEM check, which all read the written name.
- **FR-020**: The primitive is still part of the asset. `SHA-1` as a hash and `SHA-1` as the only known part of a signature stay two assets.
- **FR-021**: The loader refuses a list with a written name under two canonical names for the same language.

#### R5. A C# signature names its algorithm

- **FR-022**: `SignData`, `SignHash`, `VerifyData` and `VerifyHash` with a `HashAlgorithmName.<hash>` argument and a literal `RSASignaturePadding` argument are RSA signatures. `Pkcs1` gives `<hash>withRSA`; `Pss` gives `<hash>withRSAandMGF1`. The primitive is `signature`, the family `rsa`, the track B.
- **FR-023**: This holds for the weak hash rule and for the SHA-2 and SHA-3 rule. Severities do not change.
- **FR-024**: For these calls the hash inside the signature is not also reported as a separate `hash` asset, so C# gives one signature asset as Java does. A digest used elsewhere, such as `SHA1.Create()`, is still reported. One more removal is accepted: a size written as a name the file also binds without a value (a parameter, a destructured name, a loop variable) is no longer read from the constant of that name, so a key length finding that depended on it is not reported.
- **FR-025**: Without a literal padding argument (an ECDSA call, or a padding held in a variable), the algorithm is not proven and the output stays as today, apart from the canonical name of the hash.
- **FR-026**: In JS and TS, `createSign("SHA1")` and `crypto.sign("sha1", …)` do not name the key type. RSA is not inferred there.

#### Cross-cutting

- **FR-027**: `bom-ref` is a hash of the kind, name, primitive and key size, so a corrected asset gets a new value. Assets this spec does not change keep theirs: the mode and the material type enter the hash only when present.
- **FR-028**: The CBOM, findings JSON, SARIF and HTML agree on name, primitive and size. The findings JSON also carries the mode when there is one.
- **FR-029**: Output stays the same for the same input, in any file order.
- **FR-030**: No output holds key material, an IV, a nonce, a salt or a password.

#### R6. A small key is critical

- **FR-031**: The finding that carries a proven size below 2048 bits of an RSA, DSA or DH key marked `vulnerable` is `critical`. This includes a `hardcoded-key-length-*` finding joined by R2, whose own pqc mark does not change, and the rules that capture a size themselves. A finding that only names the algorithm keeps its severity.
- **FR-032**: In a rule that matches several algorithms, the size band applies only to RSA, DSA and DH. An elliptic curve key of 256 bits and an AES key of 128 bits never become `critical` by size.
- **FR-033**: The text of such a finding says that the size is weak today, apart from the quantum risk.
- **FR-034**: A size that is not joined to an algorithm changes no severity. A `hardcoded-key-length-*` finding that is not joined stays `high`.

#### R7. A Bouncy Castle class is named after its algorithm

- **FR-036**: The list of FR-015 names every class the Bouncy Castle rules match, as in [contracts/bouncycastle-names.md](contracts/bouncycastle-names.md). `KeyParameter` is material (FR-012) and is not in it.
- **FR-037**: A mode wrapper such as `GCMBlockCipher` is named after its mode. The cipher it wraps is not inferred. A class that names no algorithm, such as a padding wrapper or a provider, is `unspecified`, and so is one that accepts several algorithms (`DSADigestSigner`). A name never says more than the class proves.
- **FR-038**: Rule ids, severities, primitives, pqc marks and family do not change. A test fails when a class of a Bouncy Castle rule has no entry.

### Key Entities

- **Asset**: kind, name, primitive, key size, and now mode or material type when present. It holds every location.
- **Finding**: one match of one rule on an asset; now with the written name when it differs.
- **Related cryptographic material**: an asset that is not an algorithm or a key, with its CycloneDX type. Never its value.
- **Equivalent name**: a written name, its canonical name, and optionally the one language it holds for.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All five errors of issue #55 are gone from the CBOM of a tree with the issue's code.
- **SC-002**: Every key size the code proves is on an asset that names its algorithm, and no size is on the wrong key.
- **SC-003**: Each algorithm of the FR-017 list, used in the same role, is one asset however it is written.
- **SC-004**: No pqc mark or line changes; no severity changes outside R6; no finding is removed outside FR-024.
- **SC-005**: No output holds key material, an IV, a nonce, a salt or a password.
- **SC-006**: Every CBOM produced passes `torvon validate`, and reading and writing it again does not change it.
- **SC-007**: No asset of a Bouncy Castle rule is named after its class, except where the class name is also the algorithm name, and no name states an algorithm the class does not prove.

## Order of delivery

One pull request per item. Each one leaves the gates green.

1. **R2**, key size.
2. **R1**, primitive and mode.
3. **R5**, C# signatures. Write the canonical form directly, so R4 does not change it again.
4. **R4**, equivalent names.
5. **R3**, material.
6. **R6**, severity of small keys. It needs R2.
7. **R7**, Bouncy Castle names. It needs R4.

FR-013 needs the property of FR-016, which is why R3 comes after R4.

The pull requests of R2 to R7 are breaking: each title has `!`, each body has a `BREAKING CHANGE:` footer that says what changes for an existing user. The release notes come from these commits.

## Verification

- Write the failing test first, for each acceptance item.
- Add positive and negative examples in `corpus/` for each changed rule. Every JS change has its TS twin (`ts_js_twins.rs`).
- Add one tree, `corpus/trees/cbom-assets`, with the code of issue #55 in Java, JS, TS and C#, and its golden files.
- Rewrite the golden files with `TORVON_BLESS=1` and review the diff by hand. A change in a pqc mark or a line is a regression, and so is a change in a severity outside R6. Removed findings are allowed only under FR-024.
- `previous_rules_unchanged.rs` holds a fingerprint of the older rules and will fail when one of them changes. Bless it only for the rules changed on purpose.
- Add a round trip test for the mode, the material type and the written name. Check that `torvon validate` accepts the output.
- Run `scripts/check.sh`.
- Update `docs/reference/cbom-format.mdx`, `docs/reference/limits.mdx` and `corpus/README.md` (which says that the C# size is reported apart).

## Notes for planning

Starting points in the code at the baseline. The plan may choose otherwise within the layers of `CLAUDE.md`.

| Area | Files |
|---|---|
| Rule data | `crates/torvon-rules/rules/{java,js,ts,csharp}.toml`, and a new data file for equivalent names |
| Mode and material in the contract | `torvon-cbom`: `contract/crypto_asset.rs`, `mapping/to_document.rs`, `mapping/from_document.rs`, `mapping/ordering.rs` |
| Written name on the finding | `torvon-cbom`: `contract/finding.rs`, `property_names.rs`, `mapping/read_finding.rs`, `mapping/to_document.rs` |
| Joining size and algorithm | `torvon-detect`: `engine/file_matcher.rs`, `engine/finding_record.rs`; put the join policy in its own module |
| Canonical name | `torvon-detect`: `assembly/cbom_assembly.rs`, which runs after FR-019's steps |
| Reports | `torvon-report`: `model/findings.rs`, `findings_json/finding_value.rs` |

**Watch out (R2)**: `resolve_captures` drops a hit whose `@algorithm` cannot be resolved or does not pass `algorithm_match`. Adding `@algorithm` to a key length rule would lose the size finding in the unresolved cases of FR-008. There must be a test for `getInstance(name)` with `name` a parameter.

**Watch out (R5)**: the digest rule reports the `HashAlgorithmName.SHA1` node and the signature rule reports the whole call. The present site policy compares node positions, so it does not see them as one site.

## Out of scope

- The primitive of a bare RSA or EC key, which stays `unknown`, and joining `RSAKeyGenParameterSpec` with its generator.
- Following a generator or a key across methods, fields or files.
- The CycloneDX `padding` field.
- `torvon scan endpoint`.

## Assumptions

- **SHA-3 in a C# signature**: the composite name uses the Java standard spelling, such as `SHA3-256withRSA` and `SHA3-256withRSAandMGF1`. FR-022 and FR-023 cover SHA-3, but FR-017 lists no composite SHA-3 name.
