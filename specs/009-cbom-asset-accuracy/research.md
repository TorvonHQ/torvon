# Research: Name and classify CBOM assets correctly

Code read at `8c23480`.

## D1. Joining a size to an algorithm (R2)

**Decision**: a module in `torvon-detect` pairs findings of one file and, on proof, gives both the same name, primitive and size. `mapping/ordering.rs` already merges assets with equal kind, name, primitive and size, so no change in `torvon-cbom` is needed.

- JS, TS, C#: the size hit and the algorithm hit have the same `@finding` node (same start and end byte; the start alone is shared by chained calls).
- Java: from the `initialize` or `init` node, find the local declaration of the receiver in the enclosing block and its `getInstance` initializer, which is the node of the algorithm hit.
- Java refuses the join when, anywhere inside that block, the name is assigned again or receives another size, including one that cannot be resolved.
- Several different algorithm names on one node: no join.
- JS, TS: the size joined is the `modulusLength` of the options object. With only `divisorLength`, no join (FR-009).

**Rationale**: the proof relates two nodes, which the rule format cannot express. `Constants::lookup` cannot be used for Java: it is file wide, so two methods that both use `g` would block each other (scenario 4).

**Alternatives**: an `@algorithm` capture on the key length rules (loses the size finding when the name is unresolved, FR-008); joining in `assembly` (positions are gone there).

**Known edge**: the join runs before `FileAnalysis::settle`. Two equal size findings on one line that belong to different algorithms are merged into one today and stay two after the join. This adds a finding compared with the baseline (FR-010) only when two keys are generated on one line.

## D2. Primitive (R1)

**Decision**: `by_algorithm` entries in the cipher rules, as FR-001 asks; the Bouncy Castle engine rules get the same for FR-002.

## D3. Mode (R1)

**Decision**: one function in `torvon-detect` reads the mode from the name, for assets whose primitive is `block-cipher` or `ae`. The name is split on `/`, `-` and `_`; `AesGcm` and `AesCcm` are matched by their suffix.

| Token | Mode |
|---|---|
| `cbc`, `ecb`, `ccm`, `gcm`, `ctr` | the same |
| `cfb`, `ofb`, with or without digits | `cfb`, `ofb` |
| `xts`, `ocb`, `eax`, `pcbc`, `cts`, `kw`, `kwp` | `other` |

**Rationale**: one place covers every rule of every language, including legacy and anti-pattern rules.

**Alternatives**: a `mode` in each `by_algorithm` entry (repeated in many rules, easy to miss one).

**Consequence**: `RSA/ECB/…` gets no mode, since the asset is not a block cipher. The mode is read from the asset name after the canonical name is set, so `GCMBlockCipher`, named `GCM` (D8), gets mode `gcm`. A name with `siv` is `other`.

## D4. C# RSA signatures (R5)

**Decision**: a module applied to `signature-weak-hash-csharp` and `signature-quantum-vulnerable-csharp`, like `hybrid_kem.rs`. It reads the arguments of the matched call. With `HashAlgorithmName.<hash>` and a literal `RSASignaturePadding.Pkcs1` or `Pss`, it sets the name (`<hash>withRSA`, `<hash>withRSAandMGF1`; `SHA3_256` is written `SHA3-256`) and family `rsa`. It then claims the hash node, and other hits on that node are dropped (FR-024). Without both, nothing changes.

**Rationale**: rule ids, severities and tracks stay. Claiming the value node solves the warning of the spec: the present site policy compares finding nodes.

**Alternatives**: one rule per padding (new rule ids); a name template in the rule format (a new language feature with one user).

## D5. Equivalent names (R4)

**Decision**: `rules/algorithm-names.toml`, loaded by `torvon-rules` and given by `RuleSet`. `assembly` applies it last, so filter, `by_algorithm`, family and hybrid KEM still read the written name (FR-019). A lookup ignores letter case; an entry may name one language.

## D6. Material assets (R3, FR-035)

**Decision**: a new `AssetKind::Material` with a `MaterialType`. A rule sets `asset = "material"` and `material = "<type>"`. A `by_algorithm` entry may also set `name`, `asset` and `material`, so one rule can report each of its classes correctly. The class name becomes the written name.

`from_cbom_json` reads `related-crypto-material` as material when the type is one of the five Torvon writes, and as a key otherwise, as today.

**Alternatives**: splitting the Java rules per class (changes rule ids); reusing `AssetKind::Key` with an optional type (mixes keys and IVs in every consumer of the kind).

**Note**: the findings JSON and HTML show the new asset value `material`.

## D7. Small keys (R6)

**Decision**: `severity_by_key_size = { below = 2048, severity = "critical", recommendation = "…" }` as data. The band's text replaces the rule's on a finding the band applies to (FR-033), so larger keys keep today's text. The engine applies the band only when the finding itself carries the size (not one received by a join) and the key is vulnerable with family `rsa`, `dsa` or `diffie-hellman`. For a joined size finding, family and mark come from the algorithm finding.

Rules that get the band: `hardcoded-key-length-{java,csharp,js,ts}`, `rsa-key-size-java`, `bc-rsa-key-size-java`, `dh-key-size-{java,js,ts}`, `forge-rsa-key-size-{js,ts}`, `webcrypto-key-quantum-vulnerable-{js,ts}`.

The loader accepts a band on a static `RSA`, `DSA` or `DH` rule (as today), on a `hardcoded-key-length` rule, and on a rule whose family table has one of those three families.

**Rationale**: no list of algorithm spellings in code, and EC or AES sizes can never match (FR-032).

## D8. Bouncy Castle names (R7)

**Decision**: entries of `algorithm-names.toml` limited to Java, one per class (contracts/bouncycastle-names.md). No new machinery: the written name, the family and the primitive work as in D5.

**Alternatives**: a `name` on `by_algorithm` entries (far more entries than the 32 a rule allows, and regular expressions for a plain table).

**Consequence**: a mode wrapper gives an asset named after the mode, because the cipher is a constructor argument.
