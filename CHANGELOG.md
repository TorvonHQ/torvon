# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/TorvonHQ/torvon/compare/v0.2.0...v0.2.1) - 2026-12-29

### Bug fixes

- version the JSON reports and publish their schemas ([#71](https://github.com/TorvonHQ/torvon/pull/71))

### Features

- judge p-256 ca keys and weak or invalid endpoint chains ([#67](https://github.com/TorvonHQ/torvon/pull/67))

## [0.2.0](https://github.com/TorvonHQ/torvon/compare/v0.1.3...v0.2.0) - 2026-12-28

### Bug fixes

- [**breaking**] name and classify CBOM assets correctly ([#58](https://github.com/TorvonHQ/torvon/pull/58))
- classify hybrid kem curves in javascript and typescript ([#44](https://github.com/TorvonHQ/torvon/pull/44))

### Features

- [**breaking**] print a text report for scan repo and explain results with -v ([#60](https://github.com/TorvonHQ/torvon/pull/60))
- scan terraform declarations for aws and tls resources ([#56](https://github.com/TorvonHQ/torvon/pull/56))
- *(rules)* detect java content signer algorithms ([#63](https://github.com/TorvonHQ/torvon/pull/63))
- *(rules)* classify node tls group and signature option strings ([#61](https://github.com/TorvonHQ/torvon/pull/61))

## [0.1.3](https://github.com/TorvonHQ/torvon/compare/v0.1.2...v0.1.3) - 2026-12-20

### Features

- report every endpoint finding and restructure its reports ([#36](https://github.com/TorvonHQ/torvon/pull/36))
- check old tls versions, rsa key transport and http headers ([#32](https://github.com/TorvonHQ/torvon/pull/32))
- add scan endpoint for tls key exchange and certificates ([#31](https://github.com/TorvonHQ/torvon/pull/31))

## [0.1.2](https://github.com/TorvonHQ/torvon/compare/v0.1.1...v0.1.2) - 2026-12-14

### Features

- close javascript and typescript detection gaps ([#25](https://github.com/TorvonHQ/torvon/pull/25))

### Added

- npm dependency files: `package.json`, `package-lock.json` and `npm-shrinkwrap.json` (lock file versions 2 and 3) are read against a built-in list of cryptographic libraries.
- Post-quantum and hybrid use in TypeScript and JavaScript: Node `ml-kem`, `ml-dsa` and `slh-dsa` key types, `crypto.encapsulate` and `crypto.decapsulate`, Web Crypto post-quantum and hybrid names, `@noble/post-quantum`, and the libsodium post-quantum and hybrid KEM functions (`crypto_kem_mlkem768_*`, `crypto_kem_*`).
- Rules for third-party JavaScript libraries: node-forge, elliptic, @noble/curves, tweetnacl, libsodium, node-rsa, jsrsasign, openpgp, ssh2 and selfsigned. libsodium is recognized through `libsodium-wrappers` and `libsodium-wrappers-sumo`. Each rule fires only in a file that imports the library; the older node-forge digest rules still match any receiver named `forge`.
- JWE key management algorithms (`RSA1_5`, `RSA-OAEP*`, `ECDH-ES*`) in jose headers, options and key imports.

### Changed

- In TypeScript and JavaScript, track, status and primitive follow the algorithm name a rule matched, for Node key types, `createECDH`, Web Crypto algorithm names and RSA encryption. Assets whose primitive changed get new `bom-ref` values.
- `createECDH` is reported by `ecdh-key-agreement-*` instead of `elliptic-curve-*`, and `privateEncrypt` and `publicDecrypt` by `rsa-private-key-operation-*`.
- `forge-rsa-key-size-*` reports the algorithm `RSA` instead of `unspecified`, and needs an import of node-forge.

### Fixed

- Web Crypto algorithm objects with a second named value were missed.

## [0.1.1](https://github.com/TorvonHQ/torvon/compare/v0.1.0...v0.1.1) - 2026-12-09

### Features

- make the sarif output work with code scanning ([#19](https://github.com/TorvonHQ/torvon/pull/19))
