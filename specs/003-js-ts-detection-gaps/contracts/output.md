# Contract: what changes in the output

The CBOM format (CycloneDX 1.6), the `torvon:` property names, exit codes, command names and flags do not change. Values change as below. Not a breaking change.

## Findings (JSON report, CBOM `torvon:` properties, SARIF, HTML)

| Field | Before | After |
|---|---|---|
| `track` | Only on vulnerable findings whose rule sets one | Also per algorithm (`by_algorithm`), and on `post-quantum`/`hybrid` findings |
| `status` | `collectable-today` on a few key-agreement rules | Also on RSA encryption (`publicEncrypt`, `privateDecrypt`, WebCrypto `RSA-OAEP`, library encryption), ECDH, X25519/X448, DH key types and JWE key management |
| `primitive` | `unknown` for every Node key type and WebCrypto name | `signature`, `key-agree`, `pke` or `kem` where the name decides it; `unknown` for `rsa`, `ec` and curves alone |
| `pqc: post-quantum` | Java only | Also TS/JS: Node key types, WebCrypto ML-KEM/ML-DSA, `@noble/post-quantum`, libsodium `crypto_kem_mlkem768_*` |
| `pqc: hybrid` | Java only | Also WebCrypto `MLKEM768-P256`, `MLKEM768-X25519`, `MLKEM1024-P384`, `@noble/post-quantum` hybrid exports, libsodium generic `crypto_kem_*` (X-Wing) |
| `rule` | `elliptic-curve-*` on `createECDH`; `cipher-rsa-*` on `privateEncrypt`/`publicDecrypt` | `ecdh-key-agreement-*`; `rsa-private-key-operation-*` |

The HTML findings cell and the summary counts read `track` only for vulnerable findings; post-quantum findings still show their mark alone.

## CBOM assets

- `cryptoProperties.algorithmProperties.primitive` follows the finding.
- `bom-ref` is a hash of kind, algorithm, primitive and key size, so assets whose primitive changes get new `bom-ref` values. Golden files are regenerated; the changelog says so.
- `nistQuantumSecurityLevel` stays `0` for vulnerable assets and absent otherwise (research D-06).

## Libraries

- New `libraries` entries with `package_type: npm` from `package.json` and `package-lock.json` (and `npm-shrinkwrap.json`), in JSON, CBOM (library components) and HTML.
- `relation`: `direct` from `package.json` and from lock entries the root declares; `transitive` for other lock entries.
- `resolved_version` from the lock's `version`; `version_spec` from the range in `package.json` when it is plain version text.
- `context`: the manifest file's context, as for the other formats; `devDependencies` are not marked apart.
- `location` is the manifest path and line.

## Coverage and summary

- `no_post_quantum_detection` no longer lists `ts` or `js` (computed from the rules; no code change).
- `package.json`, `package-lock.json` and `npm-shrinkwrap.json` count as manifests, not `not-source`.
- The not-measured list changes four entries:
  - "package.json and the TypeScript and JavaScript lock files" → "yarn.lock and pnpm-lock.yaml, and npm lockfiles over the size limit"
  - "Transitive dependencies, except those listed in packages.lock.json" → "Transitive dependencies, except those listed in packages.lock.json, package-lock.json and npm-shrinkwrap.json"
  - "…apart from the .NET configuration and dependency files that are read" → "…apart from the .NET configuration files and the dependency files that are read"
  - "Post-quantum algorithms in languages other than Java" → "Post-quantum algorithms in languages other than Java, TypeScript and JavaScript"

## Documentation

| Place | Change |
|---|---|
| `README.md`, "Limits of this version" | Remove "neither do TypeScript or JavaScript RSA encryption calls"; "post-quantum use is detected in Java only" becomes "in Java, TypeScript and JavaScript, for the APIs the built-in rules name"; remove `package.json` from what is not read; add yarn/pnpm lockfiles. |
| `docs/reference/limits.mdx`, `docs/reference/cbom-format.mdx`, `docs/reference/detectors-and-rules.mdx` | Same facts; libraries list gains npm; `track` may appear on post-quantum findings. Sources recorded in `specs/001-mintlify-docs/contracts/fact-sources.md`. |
| `corpus/README.md` | TS section: `ts-coverage` description adds the third-party libraries, post-quantum names and `package.json`; "The package manifests" leaves the not-seen list; library rules need an import; aliases of imported names are not followed; in a file that imports a library, a method of the same name on an object of another API held in a local variable may be reported as that library's. |
| `crates/torvon-rules/rules/README.md` | `by_algorithm`, `imports`, the optional-capture restriction, `libraries-npm.toml`. |
| `CHANGELOG.md` (Unreleased) | Added: npm manifests, TS/JS post-quantum, third-party library rules, JWE. Changed: track/status/primitive per algorithm; new `bom-ref` values for those assets; rule ids for `createECDH` and `privateEncrypt`/`publicDecrypt`. Fixed: WebCrypto algorithm objects with a second named value were missed. |

No text states a regulation, deadline or quantum timeline; `claim-checker` reviews every line above.
