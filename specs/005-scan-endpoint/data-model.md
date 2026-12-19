# Data Model: Scan TLS endpoints

Types live in `torvon-endpoint` unless noted. None holds certificate bytes, key bytes or raw server text.

## Target

| Field | Type | Rule |
|---|---|---|
| `host` | text | lower-case host name, IPv4 or IPv6 literal without brackets; non-empty; at most 253 bytes |
| `port` | u16 | default 443; 0 is invalid |
| `sni` | `SniChoice` | `Name(text)` from `--sni` or `sni=NAME`; `FromHost` when host is a name; `None` when host is an IP and no `sni` was given (the result says so) |
| `origin` | `Argument(index)` \| `File{ line }` | where the target came from, for `invalid` reporting |

Parsing (FR-001): `host`, `host:port`, `[v6]`, `[v6]:port`, `https://host[:port][/path]`. Any other scheme is invalid. `sni=NAME` is accepted only in a targets file, after whitespace. `--sni` with more than one target is a usage error (exit 2). Sort key: `(host, port, sni)`. Duplicate keys collapse to one.

An invalid line becomes a `Target` with status `invalid`, its line number and a reason; it is never probed.

## TargetStatus (FR-019)

`ok`, `unreachable`, `refused`, `timeout`, `tls-error`, `invalid`, each with a reason code and a fixed sentence. Not measured = any status other than `ok` (used by `--strict`).

Mapping from the connect step: DNS failure or no route → `unreachable`; TCP refused → `refused`; connect or first-byte timeout → `timeout`; TCP up but no TLS answer or a malformed one → `tls-error`.

## Outcome (one probe)

```
Outcome::Completed { negotiated_group, version, chain: Vec<CertificateInfo>, validation, client_auth_requested }
Outcome::Alert { description }                 // server answered with a TLS alert
Outcome::Closed                                // clean close without answer
Outcome::Reset                                 // connection reset
Outcome::TimedOut
Outcome::NotRun { reason }                     // not-measured in this version (FR-026)
```

`Alert`, `Closed`, `Reset`, `TimedOut` are the distinction FR-027 needs.

## GroupAnswer

`Accepted` | `NotAccepted(Behaviour)` | `NotMeasured(reason)` per group in `groups.toml`. `Behaviour` is one of `alert`, `closed`, `reset`, `timeout`; it is recorded (spec edge case).

## ProbeResult (per target)

| Field | Type | Notes |
|---|---|---|
| `target` | Target | |
| `status` | TargetStatus | |
| `address` | `Option<IpAddr>` | first of the sorted resolved addresses |
| `other_addresses` | count | listed as not measured; the addresses themselves are listed too (metadata, not secret) |
| `groups` | map group → GroupAnswer | order fixed by `groups.toml` |
| `default_negotiated` | `Option<GroupName>` | FR-008 |
| `versions` | map version → GroupAnswer-like (`accepted`/`not-accepted`/`not-measured`) | In Phase 1, TLS 1.3 `accepted`/`not-accepted` is inferred from the completed handshakes; TLS 1.2, 1.1 and 1.0 are `not-measured` (TLS 1.2 needs its own offer, a tenth connection) |
| `rsa_key_transport` | tri-state | `not-measured` in Phase 1 |
| `chain` | `Vec<CertificateInfo>` | leaf first |
| `validation` | `ChainValidation` | `valid`, `invalid(reason)`, `not-verifiable(reason)`, `not-run` |
| `terminator` | Terminator | |
| `client_auth_requested` | bool | spec edge case |
| `sni_sent` | `Option<text>` | `None` renders as "none sent" |
| `not_measured` | `Vec<NotMeasured>` | FR-026; always filled from the version's check list, never empty by omission |

## CertificateInfo (FR-011, FR-014)

`position` (0 = leaf), `subject`, `issuer`, `key_algorithm` (`rsa` | `ecdsa` | `ed25519` | `ed448` | `ml-dsa-44/65/87` | `slh-dsa-*` | `unknown:<oid>`), `key_size_or_curve`, `signature_algorithm`, `not_before`, `not_after` (UTC dates), `sha256` (hex of the certificate hash). The hash identifies the certificate and is not the certificate; it is allowed by FR-011. No DER, no public key, no SAN list beyond the names used for terminator evidence, which are stored as evidence strings only.

Text fields are sanitised and cut at 256 characters (research R9).

## Terminator

`Recognized { provider, kind, evidence: Vec<Evidence>, origin_not_measured: true }` or `Unknown`. `Evidence { source: issuer | san | header, rule_id }`; values are not stored beyond the rule id and the matched provider.

## KeyExchangeFinding (FR-010, FR-022)

`class` (taxonomy row), `severity`, `fix` (one sentence from `taxonomy.toml`), `note` (optional, e.g. pure ML-KEM), `basis` (which answers produced it), `partial: bool` (some inputs were `not-measured`). A target gets the most severe applicable row; rows that cannot be decided in this version are not reported as absent: they are listed in `not_measured`.

Other findings: `certificate-classical-key` (medium), `certificate-post-quantum-key` (info), `large-client-hello-transport-failure` (high, FR-027), `chain-not-verified` (info, records status only, never a failure).

## Mapping to CBOM (`to_cbom.rs`)

Per target, deterministic `bom-ref`s: `endpoint:<host>:<port>[:<sni>]` prefix, then `/kx`, `/cert/<n>`, `/terminator`. Details of properties in `contracts/cbom-properties.md`. Findings use `Place::Endpoint` (new, in `torvon-cbom`).

## State transitions

A target moves `resolved → connected → probing(k of K) → done`. Any step can end in a non-`ok` status; the probes already finished are kept in the result. The spinner reads these steps through `ProbeProgress` and never the contents.
