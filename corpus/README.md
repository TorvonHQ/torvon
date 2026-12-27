# corpus

Small source files that rules must match (positive) or must not match (negative), small repositories used by scan tests, and the expected CBOMs for them.

## Layout

- `java/<rule-id>/positive-NN.java`, `negative-NN.java`
- `ts/<rule-id>/positive-NN.ts|tsx|mts|cts`, `negative-NN.<same>`; `js/<rule-id>/positive-NN.js|jsx|mjs|cjs`, `negative-NN.<same>` (the folder is the rule's language: `ts` or `js`)
- `csharp/<rule-id>/positive-NN.cs`, `negative-NN.cs`
- `terraform/<rule-id>/positive-NN.tf|tfvars`, `negative-NN.<same>`
- `libraries/<library-id>/positive-NN/<manifest file>`, `negative-NN/<manifest file>`: examples of the dependency-file catalogue.
- `trees/<case>/`: small repositories scanned end to end by the tests.
- `golden/<case>.cbom.json`: the expected CBOM of `trees/<case>`, generated with the tool and then reviewed by hand.

`NN` is two digits. The rule loader refuses an example path that does not follow this convention. Every rule needs at least one positive and one negative example. A negative example is not empty.

## Rules for the files

- No file holds real key or certificate material. A secret case is a header line plus an obvious placeholder body.
- The header lines of secret cases may trip secret scanners (push protection, gitleaks). That is expected; the content is a placeholder.
- Files are checked out with LF line endings (`.gitattributes`), so the golden comparison is byte exact.
- Anything taken from another project's catalogue is listed in `ATTRIBUTION.md`.

## TypeScript trees and what the rules do not measure

Trees: `ts-mixed` (one finding of each early kind, a test file, a `.tsx` file and a declaration file), `ts-clean`, `ts-one-high`, `ts-coverage` (one use of each supported API in Node crypto, Web Crypto, TLS, tokens, JWE, post-quantum names and the third-party libraries, plus a `package.json`) and `secrets` (shared with Java). Large hostile inputs are generated at run time by `hostile_tree.rs` and are not committed.

The TypeScript rules do not see these, by design (precision over recall):

- `jwt.sign` with no `algorithm` option, an options object built elsewhere, a spread, a shorthand property (`{ algorithm }`), a quoted or computed key not written as a literal.
- A variable without a same-file constant, a name assigned again, a class constant (`static readonly ALG`), a default parameter, and a first argument wrapped in `as` inside a query.
- Import aliases (`import { createHash as h }`, also for the third-party libraries) and a function stored in a variable and called later.
- `rejectUnauthorized: false` and `alg: "none"`: validation settings, not algorithm choices.
- `crypto.setEngine`, and the node-forge `forge.cipher` calls.
- The TLS `ecdhCurve` and `sigalgs` options are read only as a string written in place, not through a constant, a template literal or a shorthand property. A list is judged as a whole: classical groups are one finding, their names are not listed, and classical groups beside a hybrid group are not reported. A list that names a pure ML-KEM group and no hybrid group gives no finding, as do finite-field groups (`ffdhe2048`). The OpenSSL operator `-`, which removes a name, is not understood.
- A JWE `alg` value wrapped in `as`, and a comment between the arguments of a jose `import*` call.
- Falcon, and `@noble/post-quantum` objects under an alias, a namespace or `require(...).name`.
- In the third-party library rules (node-forge, elliptic, @noble/curves, @noble/post-quantum, tweetnacl, libsodium, node-rsa, jsrsasign, openpgp, ssh2, selfsigned): a destructured namespace (`const { ed25519 } = forge.pki`), a bare `generate()` imported by name from `selfsigned`, `@noble/ed25519` and `@noble/secp256k1` calls (library entry only), BLS signatures, node-rsa `encryptPrivate` and `decryptPublic`, an openpgp `generateKey` without `type`, a `selfsigned` `keyType` the scan cannot resolve, and the flat names of `tweetnacl-ts` (`sign_keyPair`, `box_before`): only the `nacl.sign` and `nacl.box` namespace form is seen.

The TypeScript rules may report these, which are not what they look for:

- A library method name (`sign`, `verify`, `encrypt`, `decrypt`, `derive`) called on a local object of another API, in a file that imports the library: the receiver is checked against the imports, not traced to its value. A Node `createSign` signer in a node-forge file is reported as an RSA signature.
- The same method name in a file that imports two libraries that use it: `key.sign(data)` in a file importing elliptic and node-rsa gives one finding of each.
- A local function or variable named `encapsulate` or `crypto`, in a file that imports `crypto`.
- A `name` pair holding a post-quantum Web Crypto name in an object unrelated to Web Crypto, in a file that uses `subtle`.

A third-party library rule fires only in a file that imports the library with `import` or `require`; libsodium calls are found only through `libsodium-wrappers` and `libsodium-wrappers-sumo`. The node-forge digest rules (`forge.md`) match any receiver named `forge`, import or not. The TypeScript rules read source only: `package.json`, `package-lock.json` and `npm-shrinkwrap.json` are read by the library catalogue (`libraries-npm.toml`, examples under `libraries/library-npm-*`).

The npm library check does not see these:

- `yarn.lock`, `pnpm-lock.yaml`, npm lock files of version 1 and lock files over the size limit.
- A dependency declared through `overrides`, `resolutions` or `bundleDependencies` only.
- A manifest under `node_modules`, whatever the excludes.
- A lock file's direct dependencies are those the root or any workspace folder declares, without telling the workspaces apart.


## What the Java rules do not measure

The Java rules do not see these, by design (precision over recall):

- A Java key size is joined to its generator only when the generator is a local variable of the same block: not a parameter, a field, a variable assigned again or one declared with `var`. A second reference to the same generator is not followed, so a size given through it is not seen.
- The cipher inside a Bouncy Castle mode wrapper, such as `new GCMBlockCipher(…)`, is not inferred: the wrapper is named after its mode.
- A Java signature name is read from `Signature.getInstance(…)` and `new JcaContentSignerBuilder(…)`. Other Bouncy Castle builders that take the name, such as `JcaSimpleSignerInfoGeneratorBuilder`, are not read, and `BcContentSignerBuilder` takes algorithm identifiers instead of a name.
- A name written in `new JcaContentSignerBuilder(…)` is never reported as hard-coded, and a name outside the signature rules' list is not reported at all. The builder is read only in a file that names `org.bouncycastle.operator`.
- A signature name written as `this.NAME` or `Class.NAME`, or as a choice between two literals, is not resolved.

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
- A name that the file also binds without a value (a parameter, a destructured name, a loop variable) is not read as a numeric constant, even where the constant is the one in sight. A key length finding that needs that size is not reported; another finding is reported without it.
- The size argument of `RSA.Create(size)`, `DSA.Create(size)` and the constructors listed in `hardcoded-key-length-csharp` is reported by that rule, only when it is a literal or a same-file constant. It is on the algorithm's asset when it is an argument of the call that names the algorithm; a size set through `KeySize` stays on `unspecified`.
- Known gaps: `RSA.Create("RSA")` (string form), `HMAC.Create`, `Rijndael`, `CipherMode.ECB`, `SecurityAlgorithms.None`, the RSA key-wrap and ECDH-ES token fields, `CertificateRequest` signing with SHA-1, `X509CertificateLoader.LoadPkcs12*` with a literal password (the replacement of the obsolete constructor), string literals in `TokenValidationParameters.ValidAlgorithms`, `ECCurve.CreateFromOid`, an exponent built from `Convert.FromBase64String`, a `KeySize` assignment on a type that is not a cryptographic one (reported as if it were), and a target-typed `new()`.
- Type names written with a namespace or an alias are not found: see above. The same applies to every rule that reads a type name.
- Several rules can report the same line on purpose (for example `legacy-tls-csharp`, `hardcoded-protocol-choice-csharp` and `security-context-set-as-system-default-csharp` on one assignment, or `key-generator-quantum-vulnerable-csharp` with `elliptic-curve-csharp`): each states a different fact.
- `CryptoConfig.AddAlgorithm`, which edits the algorithm-name mapping of the application domain: recorded, not implemented (anti-pattern 11 is not applicable to .NET).

## Terraform and what the rules do not measure

Tree: `terraform-mixed` (the quickstart sample, one resource for each rule and a made-up key in a test file).

- Only the `hashicorp/aws` and `hashicorp/tls` providers, and of them only KMS keys, ACM certificates, private certificate authorities, load balancer listeners, CloudFront viewer policies and `tls_private_key`. Other AWS resources with a TLS setting are not read.
- One file at a time: a value from a variable, a module, another file or an expression is reported as unresolved. `.tf.json`, plan and state files are not read. A `.tfvars` file is searched for private keys only.
- CloudFront origin settings are not read. CloudFront policies are recorded as hybrid by reading two statements of AWS together, not from a table that says so.
- `count` and `for_each` are not evaluated: a resource is reported once, even when it is never created. A `dynamic` block is not expanded, so an argument written inside one is not read.
- The TLS policy table holds AWS names as read on a given date. A name that is not in it is unresolved.
- The provider is taken from the resource type name; `provider` blocks are not read.
- Secrets other than private key blocks are not reported.
- An override file (`override.tf`, `*_override.tf`) is read on its own: its written values are reported and no default is applied.
- A file over 512 KiB, or with templates nested more than 16 deep, is not parsed: it is reported as incomplete and searched for private keys only.

## Endpoint scan

What `scan endpoint` does not measure is listed in [endpoint/README.md](endpoint/README.md).
