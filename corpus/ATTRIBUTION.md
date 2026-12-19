# Attribution

The sonar-cryptography catalogue (Apache License 2.0) is used as a checklist and as a reference oracle for rule authors. No dependency on it exists.

## Ported items

None yet. Any rule or corpus case that reuses material from that catalogue is listed here with its rule id, and the rule's `references` field names the catalogue.

## Notice

Licensed under the Apache License, Version 2.0. A copy of the license is available at https://www.apache.org/licenses/LICENSE-2.0. Material taken from the sonar-cryptography project keeps its original notice.

## Cross-check status

Checked on 2026-10-09 against the public repository `cbomkit/sonar-cryptography` (branch `main`, commit SHA not recorded, so the check cannot be replayed exactly; directory `java/src/main/java/com/ibm/plugin/rules/detection/`). The check compares **names of detection classes only**: the file list was read, the detection code was not. Nothing was copied from the catalogue; no item is ported. Matching below means "the catalogue has a detection for the same API area", not "the same precision".

| Torvon rule family (Java) | Catalogue area | Result (area present, not equal coverage) |
|---|---|---|
| `hardcoded-protocol-choice`, `hardcoded-ciphersuite-choice`, `protocol-or-ciphersuites-set-on-ssl-object`, `legacy-tls`, `tls-recognized` | `ssl/` (`SSLContext`, `SSLParametersSetProtocols`, `SSLServerSocketSetEnabledProtocols`, `SSLServerSocketSetEnabledCipherSuites`, `SSLSetParameters`) | area present |
| `cipher-*` | `jca/cipher/` (`getInstance`, `init`, `wrap`) | area present |
| `digest-*` | `jca/digest/` | area present |
| `mac-*` | `jca/mac/` | area present |
| `signature-*` | `jca/signature/` | area present |
| `key-agreement`, `kem-*` | `jca/keyagreement/`, `bc/encapsulatedsecret/` | area present (KEM by directory name only) |
| `key-pair-generator*`, `key-generator*`, `rsa-key-size`, `dh-key-size`, `elliptic-curve` | `jca/keygenerator/`, `jca/algorithmspec/` (`ECGenParameterSpec`, `DHGenParameterSpec`) | area present |
| `key-factory*`, `secret-key-factory*` | `jca/keyfactory/` | area present |
| `key-spec*`, `secret-key-spec*`, `hardcoded-secret-key`, `parameter-spec-recognized` | `jca/keyspec/`, `jca/parameterspec/`, `jca/algorithmspec/` | area present |
| `secure-random-*` | `random/SecureRandomGetInstance` | area present |
| `algorithm-parameters-*` | `jca/algorithmparametergenerator/` | partial: the catalogue covers `AlgorithmParameterGenerator`, not `AlgorithmParameters` |
| `bc-*`, `bouncycastle-provider` | `bc/` (about 20 subdirectories: ciphers, digests, signers, agreement, KDF, MAC, PBE and others) | area present for the `bc-*` families; `bouncycastle-provider` not found |
| `hardcoded-certificate`, `hardcoded-private-key`, `hardcoded-algorithm-choice`, `hardcoded-algorithm-parameter`, `hardcoded-key-length`, `hardcoded-provider-name`, `security-context-set-as-system-default`, `security-properties-edited-in-code`, `security-providers-edited-in-code`, `jwt-asymmetric-algorithm` | none by name | no match: these are Torvon anti-patterns, not catalogue detections |

Torvon covers `getInstance` for most JCA families, while the catalogue also lists `init`, `wrap` and `generate` classes, so "area present" does not mean equal coverage. The catalogue areas that Torvon does not cover have not been listed.

The long BouncyCastle class-name lists in the `bc-*` rules come from the public BouncyCastle lightweight API (MIT-style licence), not from the catalogue.

Not done: reading the catalogue code to compare precision, and the comment at the top of each rule's first positive case. Go (`go/` directory of the catalogue) has not been checked.

## TypeScript and JavaScript rules

Checked on 2026-10-10 against the public README of the catalogue: it lists Java, Python, Go and C# and does not list JavaScript or TypeScript. No rule in `ts.toml` or `js.toml` takes material from the catalogue, no rule names it in `references`, and so none is listed here. The rules were written from the names of the Node.js `crypto`, `tls` and `https` modules, the Web Crypto interface and the public APIs of the token and RSA libraries, and from the 12 anti-patterns. If a later rule uses catalogue material, it is listed here and carries the reference, which `crates/torvon-detect/tests/it/attribution.rs` checks.

The Node.js crypto, Web Crypto, TLS, jose and node-forge rules that were added after that check were written on the same basis. They were not compared again against the catalogue, and none takes material from it.


## C# rules

Checked on 2026-10-18 against the public README of the catalogue (https://github.com/IBM/sonar-cryptography): it lists Java, Python and Go as supported and C# as "In development", not yet meant for active usage. No rule in `csharp.toml` takes material from the catalogue, no rule names it in `references`, and so none is listed here. The rules were written from the type and member names of the .NET base-class library and the Microsoft.IdentityModel token library, confirmed against the vendor's reference documentation, and from the 12 anti-patterns. If a later rule uses catalogue material, it is listed here and carries the reference, which `crates/torvon-detect/tests/it/attribution.rs` checks.

## C# configuration rules

The same README read for the C# check above lists detections of API calls in source code and none of configuration files. No rule in `csharp-config.toml` takes material from the catalogue, none names it in `references`, and so none is listed here. The rules were written from the vendor's configuration reference for Kestrel and `machineKey` and from the 12 anti-patterns. `csharp-config.toml` carries this note. The catalogue code itself was not read.

Every key, password and certificate value in the configuration corpus (`corpus/csharp/*-config-csharp/`, `corpus/csharp/machine-key-*/`, `corpus/trees/dotnet-config/`) and in `crates/torvon-detect/tests/it/redaction_config.rs` is invented for the tests (marker strings and patterned hex such as `A1B2C3...`). None belongs to a real system. A secret scanner that flags these paths is a false positive; allowlist the paths in that scanner.
