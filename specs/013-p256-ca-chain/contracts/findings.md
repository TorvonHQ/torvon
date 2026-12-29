# Contract: findings

The conditions are FR-006, FR-016, FR-018 and FR-020 of the [spec](../spec.md); titles, reasons and fixes are FR-008 and FR-021. This file adds what the spec leaves open.

## Order in the taxonomy

The taxonomy lists the most severe first, and that order breaks ties in the reports. New rules are marked with their phase.

| Severity | Ids, in order |
|---|---|
| critical | `kx-rsa-key-transport`, `cert-weak-key` (2) |
| high | `kx-classical-only`, `kx-mlkem-not-negotiated` (2), `kx-large-client-hello`, `cert-p256-issuer` (1), `cert-weak-signature` (2), `cert-expired` (2), `cert-name-mismatch` (2), `cert-bad-signature` (2) |
| medium | `kx-legacy-protocol`, `cert-classical-key`, `cert-p256-upper-ca` (1), `cert-untrusted-issuer` (2) |
| informational | unchanged |

## Fields

| Id | `row` | About | Position | Family |
|---|---|---|---|---|
| `cert-p256-issuer` | P-256 issuer CA | `ca-key` | leaf | elliptic-curve |
| `cert-p256-upper-ca` | P-256 upper CA | `ca-key` | leaf | elliptic-curve |
| `kx-mlkem-not-negotiated` | ML-KEM not negotiated | key exchange | TLS component | elliptic-curve |
| `cert-weak-key` | Weak certificate key | `leaf-key` or `chain` | first with the problem | rsa |
| `cert-weak-signature` | Weak certificate signature | `leaf-signature` or `chain` | first with the problem | of the signing algorithm |
| `cert-expired` | Certificate not in validity | `chain` | leaf | none |
| `cert-name-mismatch` | Certificate name mismatch | `chain` | leaf | none |
| `cert-bad-signature` | Bad chain signature | `chain` | leaf | none |
| `cert-untrusted-issuer` | Untrusted chain | `chain` | leaf | none |

## References

| Id | References |
|---|---|
| `cert-p256-issuer`, `cert-p256-upper-ca` | Chrome post, Chrome Root Program post to the CCADB public list, Microsoft Root Program announcements, Edge announcement, Apple Root Program policy (URLs in the spec's Sources) |
| `kx-mlkem-not-negotiated` | FIPS 203, draft-ietf-tls-ecdhe-mlkem |
| `cert-weak-signature` | SHAttered, RFC 6151 |
| the others of phase 2 | none |

Only `cert-p256-*` has a `note`.
