# Contract: CBOM properties for endpoint scans

All names are public contract (constitution VII). All are additive; `torvon:contract-version` stays `1` (a bump would change every `scan repo` output) and the release notes list the additions. Repo CBOMs are unchanged: a component without `torvon:source` is a repo component.

## Component properties

| Property | On | Value |
|---|---|---|
| `torvon:source` | every endpoint component | `network` |
| `torvon:endpoint` | every endpoint component | `host:port` (IPv6 as `[addr]:port`) |
| `torvon:address` | every endpoint component | the address probed |
| `torvon:sni` | every endpoint component | the name sent, or `none` when no SNI was sent |
| `torvon:status` | the endpoint's key exchange component | one of the FR-019 statuses |
| `torvon:status-reason` | same | fixed sentence code, never server text |
| `torvon:group:<name>` | key exchange component | `accepted`, `not-accepted:<behaviour>` or `not-measured` |
| `torvon:negotiated-group` | key exchange component | group negotiated by the browser-default offer, or `none` |
| `torvon:version:<tls-version>` | key exchange component | `accepted`, `not-accepted` or `not-measured` |
| `torvon:chain-position` | certificate component | `0` = leaf |
| `torvon:cert:<field>` | certificate component | `subject`, `issuer`, `key-algorithm`, `curve` (ECDSA only), `signature-algorithm`, `not-before`, `not-after`, `sha256`; subject, issuer and dates are also written as CycloneDX `certificateProperties` |
| `torvon:validation` | certificate component (leaf) | `valid`, `invalid`, `not-verifiable`, `not-run`, with `torvon:validation-reason` |
| `torvon:public-trust` | certificate component (leaf) | `indicated`, `not-indicated` |
| `torvon:p256-ca` | same | `issuer`, `upper-ca`, `not-found`, `not-measured` |
| `torvon:p256-ca-evidence` | same, with `issuer` or `upper-ca` | `certificate`, `signature-algorithm` |
| `torvon:terminator` | key exchange component | provider name or `unknown` |
| `torvon:terminator-kind` | same | `cdn`, `reverse-proxy`, `cloud-load-balancer`, absent when unknown |
| `torvon:terminator-evidence:<n>` | same | evidence rule id |
| `torvon:origin-not-measured` | same | `true` when the terminator is a recognized CDN or reverse proxy |
| `torvon:rsa-key-transport` | same, measured targets | `accepted`, `not-accepted` or `not-measured` |
| `torvon:client-auth-requested` | same | `true` when the server asked for a client certificate |
| `torvon:other-address:<n>` | same | an address not measured |

Existing properties are reused: `torvon:finding:<n>:<field>`, `torvon:not-measured:<n>`, `torvon:key-size`.

## Components and `bom-ref`

| Component | `bom-ref` | CycloneDX asset |
|---|---|---|
| Key exchange of a target | `endpoint:<host>:<port>[:<sni>]/kx` | `protocol` (TLS) with accepted groups as algorithm properties |
| Each certificate | `endpoint:<host>:<port>[:<sni>]/cert/<n>` | `certificate` with metadata only: subject, issuer, validity, signature algorithm, key algorithm and size, fingerprint |

`bom-ref` contains no timestamps or random parts, so two runs against the same state produce the same references (FR-021).

## Never present

Certificate DER or PEM, public or private key bytes, signature bytes, raw server text. The SHA-256 fingerprint is a hash of the certificate and is allowed (FR-011). A contract test searches every output of every test server for the DER of its certificate and for the PEM armour markers, and fails if either appears.

## Findings

`rule-id` values (stable, listed in `taxonomy.toml`): `kx-rsa-key-transport`, `kx-classical-only`, `kx-legacy-protocol`, `kx-hybrid-mlkem`, `kx-pure-mlkem`, `kx-large-client-hello`, `cert-classical-key`, `cert-post-quantum-key`, `cert-p256-issuer`, `cert-p256-upper-ca`, `kx-mlkem-not-negotiated`, `cert-weak-key`, `cert-weak-signature`, `cert-expired`, `cert-name-mismatch`, `cert-bad-signature`, `cert-untrusted-issuer`. The finding place is `endpoint`, written as `torvon:finding:<n>:endpoint` instead of `file`/`line`. `torvon validate` accepts either place and rejects a finding with both or neither.
