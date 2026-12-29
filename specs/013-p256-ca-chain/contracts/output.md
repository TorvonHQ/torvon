# Contract: output

Everything here is an addition; the contract version stays `1`.

## CBOM, on the leaf component (phase 1)

| Property | Values |
|---|---|
| `torvon:public-trust` | `indicated`, `not-indicated` |
| `torvon:p256-ca` | `issuer`, `upper-ca`, `not-found`, `not-measured` |
| `torvon:p256-ca-evidence` | `certificate`, `signature-algorithm`; only with `issuer` and `upper-ca` |

## JSON, per target (phase 1)

`publicTrust`, `p256Ca` and `p256CaEvidence`, with the same words. All three are `null` without a certificate; the evidence is also `null` when there is none.

## `ca key` line (phase 1)

After `chain` in `text`, and as a paragraph under the chain table in `html`. Absent without a certificate. It never reads `OK`.

When public trust is `indicated`:

| Result | Words | Marker |
|---|---|---|
| `issuer` | `P-256, the issuer of the certificate` | HIGH |
| `upper-ca` | `P-256 above the issuer` | MEDIUM |
| `not-found` | `no P-256 key seen in the chain that was sent` | none |
| `not-measured` | `not measured` | none |

With evidence `signature-algorithm`, the first two add `, seen in a signature`.

When public trust is `not-indicated`, the line has no marker and ends with `, CA not identified as public`. The first row that applies gives its start; the key is written as on the `key` line.

| Chain | Start |
|---|---|
| Self-issued leaf | `none (self-issued certificate)` |
| Result `upper-ca` | `ecdsa P-256 (above the issuer)` |
| Issuer certificate sent (the P-256 one, when there are several) | `<key> (issuer)` |
| Otherwise | `issuer not sent` |

A leaf that cannot be read gives `not measured`.

## Other lines

| Line | Marked by (most severe) |
|---|---|
| `key` | findings about `leaf-key` |
| `signature` | findings about `leaf-signature` (phase 2) |
| `chain` | findings about `chain` (phase 2) |
| `negotiated` | `kx-mlkem-not-negotiated` (phase 2) |

`signature` and `chain` never read `OK`.

## Summary (phase 2)

- `text`, column `KEY EXCHANGE`: `hybrid, not negotiated` or `pure, not negotiated`, keeping ` + RSA kt`.
- `html`, column `Negotiated group`: `<group>, ML-KEM accepted and not negotiated`.

## Not measured

The last sentence of the list, "Certificates other than the leaf, and leaf keys such as DSA, get no finding.", is replaced. The same sentences go to `corpus/endpoint/README.md`.

Phase 1:

- `Certificates other than the leaf are judged only for a P-256 CA key, and leaf keys such as DSA get no key finding.`
- `Paths a client may build with certificates the server did not send, and certificates the server may hold for other clients.`

Phase 2 changes the first to:

- `Certificates of the chain are judged only for P-256 CA keys, weak RSA keys, RSA PKCS#1 v1.5 signatures with MD5 or SHA-1, ECDSA signatures with SHA-1 and the validation verdict, and leaf keys such as DSA get no key finding.`

## Exit code

`--fail-on` reads the new findings like any other. Seven of them are high or critical; the body of the pull request says so.
