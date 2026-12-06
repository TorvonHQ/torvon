# corpus

Small source files that rules must match (positive) or must not match (negative), small repositories used by scan tests, and the expected CBOMs for them.

## Layout

- `java/<rule-id>/positive-NN.java`, `negative-NN.java`
- `go/<rule-id>/positive-NN.go`, `negative-NN.go`
- `ts/<rule-id>/positive-NN.ts|tsx|mts|cts`, `negative-NN.<same>`; `js/<rule-id>/positive-NN.js|jsx|mjs|cjs`, `negative-NN.<same>` (the folder is the rule's language: `ts` or `js`)
- `csharp/<rule-id>/positive-NN.cs`, `negative-NN.cs`
- `trees/<case>/`: small repositories scanned end to end by the tests.
- `golden/<case>.cbom.json`: the expected CBOM of `trees/<case>`, generated with the tool and then reviewed by hand.

`NN` is two digits. The rule loader refuses an example path that does not follow this convention. Every rule needs at least one positive and one negative example. A negative example is not empty.

## Rules for the files

- No file holds real key or certificate material. A secret case is a header line plus an obvious placeholder body.
- The header lines of secret cases may trip secret scanners (push protection, gitleaks). That is expected; the content is a placeholder.
- Files are checked out with LF line endings (`.gitattributes`), so the golden comparison is byte exact.
- Anything taken from another project's catalogue is listed in `ATTRIBUTION.md`.

## TypeScript trees and what the rules do not measure

Trees: `ts-mixed` (one finding of each early kind, a test file, a `.tsx` file and a declaration file), `ts-clean`, `ts-one-high`, `ts-coverage` (one use of each supported API in Node crypto, Web Crypto, TLS, tokens and node-forge) and `secrets` (shared with Java). Large hostile inputs are generated at run time by `hostile_tree.rs` and are not committed.

The TypeScript rules do not see these, by design (precision over recall):

- `jwt.sign` with no `algorithm` option, an options object built elsewhere, a spread, a shorthand property (`{ algorithm }`), a quoted or computed key not written as a literal.
- A variable without a same-file constant, a name assigned again, a class constant (`static readonly ALG`), a default parameter, and a first argument wrapped in `as` inside a query.
- Import aliases (`import { createHash as h }`) and a function stored in a variable and called later.
- `rejectUnauthorized: false` and `alg: "none"`: validation settings, not algorithm choices.
- `crypto.setEngine`, and the node-forge `forge.cipher` calls.
- The package manifests.


## C# trees and what the rules do not measure

Trees: `dotnet-mixed` (one finding of each early kind, a test file, a Razor view and a notes file that are not source), `dotnet-clean`, `dotnet-one-high`, `dotnet-coverage` (one use of each supported API: keys and curves, signatures, digests, MACs, ciphers, TLS, tokens, certificates, Data Protection and secrets, plus a `Program.cs` with top-level statements and a `Startup.cs` with the older `ConfigureServices` pattern). Large hostile inputs are generated at run time by `hostile_tree.rs` and are not committed.

The C# rules do not see these, by design (precision over recall):

- Configuration files: `appsettings*.json` and `web.config` are not read by the C# rules. A clean C# result is not a clean configuration.
- Dependency manifests: `*.csproj`, `packages.config`, `packages.lock.json`.
- An options object built in another place, a name without a same-file constant, a name assigned again, a `using` alias (`using Crypto = System.Security.Cryptography.RSA`), a type written with its namespace (`System.Security.Cryptography.SHA1.Create()`), and a base class or interface that hides the type.
- A user type with the same name as a framework type (`RSA`, `SHA1`): the pre-filter words are type names, not the namespace, because a `global using` in another file brings the namespace in without naming it.
- `HashAlgorithm.Create()` with no argument, interpolated and raw strings, and a flags combination built in a variable.
- `nameof(SslProtocols.Tls11)`: a reference to the name, reported by `legacy-tls-csharp` as if it were a use.
- Certificate validation callbacks that accept everything, password hashing, a key held as encoded bytes without a PEM header, and vault and environment settings.
- The key size of `RSA.Create()` and its siblings is reported by the key-length rule, only when it is a literal or a same-file constant.
- Known gaps: `RSA.Create("RSA")` (string form), `HMAC.Create`, `Rijndael`, `CipherMode.ECB`, `SecurityAlgorithms.None`, the RSA key-wrap and ECDH-ES token fields, `CertificateRequest` signing with SHA-1, `X509CertificateLoader.LoadPkcs12*` with a literal password (the replacement of the obsolete constructor), string literals in `TokenValidationParameters.ValidAlgorithms`, `ECCurve.CreateFromOid`, an exponent built from `Convert.FromBase64String`, a `KeySize` assignment on a type that is not a cryptographic one (reported as if it were), and a target-typed `new()`.
- Type names written with a namespace or an alias are not found: see above. The same applies to every rule that reads a type name.
- Several rules can report the same line on purpose (for example `legacy-tls-csharp`, `hardcoded-protocol-choice-csharp` and `security-context-set-as-system-default-csharp` on one assignment, or `key-generator-quantum-vulnerable-csharp` with `elliptic-curve-csharp`): each states a different fact.
- `CryptoConfig.AddAlgorithm`, which edits the algorithm-name mapping of the application domain: recorded, not implemented (anti-pattern 11 is not applicable to .NET).
