# Contract: JavaScript and TypeScript rules after this feature

Every rule exists twice, `-ts` in `ts.toml` and `-js` in `js.toml`, with the same text apart from `language`, id and example paths. Every rule has at least one positive and one negative example per language under `corpus/ts/<id>/` and `corpus/js/<id>/`. A rule gated on `imports` has a negative example that makes the same call without importing the library.

Notation: **A/col** = track A, status `collectable` (output `collectable-today`); **B** = track B, no status; **–** = no track. Recommendation texts follow the existing ones; post-quantum rules reuse the Java post-quantum text.

## Changed rules

| Rule | Change | Requirement |
|---|---|---|
| `key-pair-generator-quantum-vulnerable` | `by_algorithm`: `rsa-pss\|dsa\|ed25519\|ed448` → B, `signature`; `x25519\|x448\|dh` → A/col, `key-agree`. `rsa`, `ec` keep –, `unknown`. | FR-002 |
| `elliptic-curve` | `createECDH` branch and context word removed; `namedCurve` kept. | FR-003, FR-006 |
| `webcrypto-key-quantum-vulnerable` | Query rewritten (no optional with predicate); adds a string-argument branch for `generateKey`, `importKey`, `sign`, `verify`, `encrypt`, `decrypt`, `deriveBits`, `deriveKey`, `wrapKey`, `unwrapKey`; `algorithm_match` adds `Ed448`, `X448`. `by_algorithm`: `RSA-OAEP` → A/col, `pke`; `ECDH\|X25519\|X448` → A/col, `key-agree`; `RSASSA-PKCS1-v1_5\|RSA-PSS\|ECDSA\|Ed25519\|Ed448` → B, `signature`. Family map adds `Ed448`, `X448` to `elliptic-curve`. | FR-004, W11 |
| `cipher-rsa` | Matches `publicEncrypt`, `privateDecrypt` only; gains `status = "collectable"`. | FR-005 |
| `forge-rsa-key-size` | `algorithm = "RSA"` (was `unspecified`); `imports = ["node-forge"]` added. | FR-007 |

## New rules: Node and Web Crypto

| Rule | Matches | Algorithm | pqc | Values | Req. |
|---|---|---|---|---|---|
| `ecdh-key-agreement` | `createECDH(<curve>)` | the curve | vulnerable, `elliptic-curve` | A/col, `key-agree` | FR-003 |
| `rsa-private-key-operation` | `privateEncrypt`, `publicDecrypt` | `RSA` | vulnerable, `rsa` | A (as today), `pke` | D-05 |
| `key-pair-generator-post-quantum` | `generateKeyPair(Sync)` first argument `ml-kem-(512\|768\|1024)`, `ml-dsa-(44\|65\|87)`, `slh-dsa-(sha2\|shake)-(128\|192\|256)[fs]` | as written | post-quantum, `info` | `ml-kem.*` → A, `kem`; others → B, `signature` | FR-016 |
| `kem-operation` | `encapsulate`, `decapsulate` on `crypto` or as imported names from `crypto`/`node:crypto` | `unspecified` | not-flagged, `info` | –, `kem` | FR-017 (D-07) |
| `webcrypto-post-quantum` | same positions as `webcrypto-key-quantum-vulnerable`, plus `encapsulateBits`, `encapsulateKey`, `decapsulateBits`, `decapsulateKey`; names `ML-KEM-(512\|768\|1024)`, `ML-DSA-(44\|65\|87)` | as written | post-quantum, `info` | `ML-KEM.*` → A, `kem`; `ML-DSA.*` → B, `signature` | FR-018a |
| `webcrypto-hybrid` | same positions; names `MLKEM768-P256`, `MLKEM768-X25519`, `MLKEM1024-P384` | as written | hybrid, `info` | A, `kem` | FR-018a |
| `jwe-key-management` | `alg` pair, `keyManagementAlgorithms` array, algorithm argument of `importSPKI`, `importPKCS8`, `importX509`, `importJWK` (2nd) and `generateKeyPair` (1st); context `jose`, `jwt`, `jwe`, `JWE` | `RSA1_5`, `RSA-OAEP(-256\|-384\|-512)?`, `ECDH-ES(+A(128\|192\|256)KW)?` | vulnerable, family by name | A/col; `RSA.*` → `pke`, `ECDH-ES.*` → `key-agree` | FR-026–028 |

## New rules: third-party libraries (all with `imports`)

| Rule | `imports` | Matches | Algorithm | Values | Req. |
|---|---|---|---|---|---|
| `forge-ed25519` | `node-forge` | `<x>.ed25519.generateKeyPair\|sign\|verify(…)` | `Ed25519` | B, `signature` | FR-007 |
| `forge-rsa-signature` | `node-forge` | `.sign(…)`, `.verify(…)` on a receiver other than `ed25519` | `RSA` | B, `signature` | FR-007 |
| `forge-rsa-encryption` | `node-forge` | `.encrypt(…)`, `.decrypt(…)` on a receiver other than `aes`, `des`, `rc2`, `cipher` | `RSA` | A/col, `pke` | FR-007 |
| `elliptic-key` | `elliptic` | `new <X>("<curve>")` | the curve or `ed25519` | `ed25519` → B, `signature`; curves –, `unknown` | FR-008 |
| `elliptic-signature` | `elliptic` | `.sign(…)`, `.verify(…)` | `EC` | B, `signature` | FR-008 |
| `elliptic-key-agreement` | `elliptic` | `.derive(…)` | `ECDH` | A/col, `key-agree` | FR-008 |
| `noble-curves-signature` | `@noble/curves` | `<curve>.sign\|verify(…)`, curve ∈ `secp256k1 p256 p384 p521 ed25519 ed448 schnorr` | the curve object | B, `signature` | FR-009 |
| `noble-curves-key-agreement` | `@noble/curves` | `<curve>.getSharedSecret(…)`, any curve above plus `x25519`, `x448` | the curve object | A/col, `key-agree` | FR-009 |
| `noble-curves-key-generation` | `@noble/curves` | `<curve>.keygen()`, `<curve>.utils.randomSecretKey()`, `<curve>.utils.randomPrivateKey()`, curves above plus `x25519`, `x448`, `bls12_381` | the curve object | `ed.*` → B, `signature`; `x.*` → A/col, `key-agree`; others –, `unknown` | FR-009 |
| `nacl-signature` | `tweetnacl`, `tweetnacl-ts` | calls under `<x>.sign` | `Ed25519` | B, `signature` | FR-010 |
| `nacl-key-agreement` | `tweetnacl`, `tweetnacl-ts` | calls under `<x>.box`, `<x>.scalarMult` | `X25519` | A/col, `key-agree` | FR-010 |
| `sodium-signature` | `libsodium-wrappers`, `libsodium-wrappers-sumo` | `<x>.crypto_sign*(…)` | `Ed25519` | B, `signature` | FR-010a |
| `sodium-key-agreement` | same | `<x>.crypto_box*`, `crypto_scalarmult`, `crypto_scalarmult_base`, `crypto_kx_*` (not `crypto_scalarmult_ed25519*`, `_ristretto255*`) | `X25519` | A/col, `key-agree` | FR-010a |
| `sodium-kem-hybrid` | same | `<x>.crypto_kem_keypair\|crypto_kem_seed_keypair\|crypto_kem_enc\|crypto_kem_dec(…)` exactly | `X-Wing` | hybrid, `info`, A, `kem` | FR-010a |
| `sodium-kem-post-quantum` | same | `<x>.crypto_kem_mlkem768_*(…)` | `ML-KEM-768` | post-quantum, `info`, A, `kem` | FR-010a |
| `node-rsa-key` | `node-rsa` | `new NodeRSA(…)`, `new RSA(…)` (constructor name `(Node)?RSA`, any case of `rsa`) | `RSA` | –, `unknown` | FR-011 |
| `node-rsa-signature` | `node-rsa` | `.sign(…)`, `.verify(…)` | `RSA` | B, `signature` | FR-011 |
| `node-rsa-encryption` | `node-rsa` | `.encrypt(…)`, `.decrypt(…)` | `RSA` | A/col, `pke` | FR-011 |
| `jsrsasign-key` | `jsrsasign` | `KEYUTIL.generateKeypair("RSA"\|"EC", …)` | as written | –, `unknown` | FR-012 |
| `jsrsasign-signature` | `jsrsasign` | `alg` pair inside `new <…>.Signature({…})`, names `(MD5\|SHA1?\|SHA224\|SHA256\|SHA384\|SHA512\|RIPEMD160)with(RSA\|ECDSA\|RSAandMGF1\|DSA)` | as written | B, `signature` | FR-012 |
| `openpgp-key` | `openpgp` | `type` value in the object passed to `generateKey`, names `rsa`, `ecc`, `curve25519`, `curve448` | as written | –, `unknown` | FR-013 |
| `ssh2-key` | `ssh2` | `<x>.generateKeyPair(Sync)("ecdsa", …)` | `ecdsa` | –, `unknown` | FR-014 |
| `selfsigned-certificate` | `selfsigned` | `<x>.generate(…)` | `keyType` value if written (`rsa`, `ec`), else `RSA` | B, `signature` | FR-015 |
| `noble-post-quantum` | `@noble/post-quantum` | `<obj>.keygen\|encapsulate\|decapsulate\|sign\|verify(…)`, obj `ml_kem(512\|768\|1024)`, `ml_dsa(44\|65\|87)`, `slh_dsa_(sha2\|shake)_(128\|192\|256)[fs]` | the object | post-quantum, `info`; `ml_kem.*` → A, `kem`; others B, `signature` | FR-018 |
| `noble-post-quantum-hybrid` | `@noble/post-quantum` | same methods, obj `ml_kem768_x25519`, `ml_kem768_p256`, `ml_kem1024_p384`, `KitchenSink_ml_kem768_x25519`, `QSF_ml_kem768_p256`, `QSF_ml_kem1024_p384` | the object | hybrid, `info`, A, `kem` | FR-018 |

Library rules over a generic method name (`forge-rsa-signature`, `forge-rsa-encryption`, `elliptic-signature`, `elliptic-key-agreement`, `node-rsa-signature`, `node-rsa-encryption`) capture `@import_receiver` ([rule-format.md](rule-format.md#receiver-capture)) and have a negative example that calls the same method on a name imported from another module.

All vulnerable library rules have severity `high` and a `title`, like the existing vulnerable rules. Family: fixed where the algorithm is fixed; by name otherwise.

## One finding per call

| Call | Rules that may fire | Kept |
|---|---|---|
| `createECDH("secp256k1")` | `ecdh-key-agreement` only (D-04) | 1 |
| `utils.generateKeyPairSync("rsa"\|"ed25519")` in `ssh2` file | `key-pair-generator-quantum-vulnerable` only (`ssh2-key` accepts `ecdsa` only) | 1 |
| `generateKeyPairSync("ml-kem-768")` | `key-pair-generator-post-quantum` only (vulnerable rule's names do not match) | 1 |
| `setProtectedHeader({ alg: "RSA-OAEP-256" })` | `jwe-key-management` only (JWS names do not match) | 1 |
| `subtle.importKey("jwk", { alg: "RSA-OAEP-256" }, { name: "RSA-OAEP" }, …)` in a file that names `jwt`, `jose` or `jwe` | `jwe-key-management` on the JWK `alg`, `webcrypto-key-quantum-vulnerable` on the algorithm object: two values, two findings (kept; a query cannot tell a JWK inside a Web Crypto call) | 2 |
| `privateKey.sign(md)` in forge file | `forge-rsa-signature`; `signature-key-type-*` and `signature-bare-hash-*` drop the hit because `md` does not resolve to a name | 1 |
| `signer.sign(key)` on a Node `createSign` signer in a node-forge file | `forge-rsa-signature`, an over-report: the local receiver is not traced (listed in `corpus/README.md`) | 1 |
| `selfsigned.generate(…, { keyType })` | `selfsigned-certificate`: the hit with the written value wins over the default `RSA` hit on the same call; an unresolved value gives no finding | 1 |
| `subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" })` | `webcrypto-key-quantum-vulnerable` and `elliptic-curve`, as today (FR-006: no new duplicate) | 2, unchanged |

## npm libraries

`rules/libraries-npm.toml`. Packages grouped per library; each library has a positive and a negative `package.json` under `corpus/libraries/library-npm-<name>/`.

| Library id | Packages |
|---|---|
| `library-npm-jsonwebtoken` | `jsonwebtoken` |
| `library-npm-jose` | `jose`, `jose-browser-runtime`, `jose-node-cjs-runtime`, `jose-node-esm-runtime` |
| `library-npm-node-jose` | `node-jose` |
| `library-npm-fast-jwt` | `fast-jwt` |
| `library-npm-express-jwt` | `express-jwt` |
| `library-npm-passport-jwt` | `passport-jwt` |
| `library-npm-jwks-rsa` | `jwks-rsa` |
| `library-npm-nestjs-jwt` | `@nestjs/jwt` |
| `library-npm-node-forge` | `node-forge` |
| `library-npm-elliptic` | `elliptic` |
| `library-npm-noble-curves` | `@noble/curves`, `@noble/ed25519`, `@noble/secp256k1`, `@noble/bls12-381` |
| `library-npm-noble-post-quantum` | `@noble/post-quantum` |
| `library-npm-tweetnacl` | `tweetnacl`, `tweetnacl-ts` |
| `library-npm-libsodium` | `libsodium-wrappers`, `libsodium-wrappers-sumo`, `libsodium`, `libsodium-sumo` |
| `library-npm-node-rsa` | `node-rsa` |
| `library-npm-jsrsasign` | `jsrsasign` |
| `library-npm-openpgp` | `openpgp` |
| `library-npm-ssh2` | `ssh2` |
| `library-npm-selfsigned` | `selfsigned` |
| `library-npm-peculiar` | `@peculiar/webcrypto`, `@peculiar/x509` |
| `library-npm-pkijs` | `pkijs` |
| `library-npm-secp256k1` | `secp256k1` |

Library findings are kept one per package, version and relation, so a `package.json` declaring 16 listed packages gives 16 entries whatever the grouping.
