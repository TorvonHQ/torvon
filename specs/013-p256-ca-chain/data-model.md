# Data model

All types are in `torvon-endpoint`. Decisions: [research.md](research.md).

## ProbeResult (changed)

| Field | Type | Phase | Meaning |
|---|---|---|---|
| `chain_path` | `ChainPath` | 1 | The certificates reached from the leaf |
| `public_trust` | `PublicTrust` | 1 | From the policies of the leaf |
| `p256_ca` | `P256Ca` | 1 | Result and evidence |
| `trust_source` | `TrustSource` | 2 | `system` or `file` |

`without_probes` gives an empty path, `not-indicated`, `not-measured` and `system`. `CertificateInfo` does not change.

## ChainPath

A list of steps, leaf first: `position` (in `chain`), `signs_leaf` (it matches the issuer of the leaf by name and key identifier, D-01), `self_issued`, `signer_sent`. Each position appears once. Empty without a readable leaf.

## PublicTrust

`indicated` or `not-indicated`.

## P256Ca

| Result | Evidence |
|---|---|
| `issuer`, `upper-ca` | `certificate` or `signature-algorithm` |
| `not-found`, `not-measured` | none |

The states of one CA key and how they fold are in D-03.

## CertificateFinding (phase 1)

| Field | Meaning |
|---|---|
| `class` | The taxonomy class |
| `position` | The component of the CBOM that carries it |
| `family` | `Some` marks it `vulnerable`; `None` is `not-flagged` |
| `about` | `leaf-key`, `ca-key`, `leaf-signature` or `chain` |

`TargetFindings.certificate: Vec<CertificateFinding>`, in the order of the taxonomy. `certificate_class` keeps its meaning (the class of the leaf key).

Invariants: at most one finding per rule and target; at most one of `cert-p256-issuer` and `cert-p256-upper-ca`; at most one finding of FR-020.
