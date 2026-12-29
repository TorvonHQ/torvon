# Data Model: Versioned JSON Reports

## Top level of both reports

| Field | Type | Findings | Endpoint |
|---|---|---|---|
| `$schema` | string | new | new |
| `schema` | integer, fixed 1 | exists | new |
| `tool` | string | exists | new |

Findings keeps `summary`, `findings`, `libraries`, `groups`, `coverage`. Endpoint keeps `targets`.

## Endpoint target (unchanged, now described)

Required: `endpoint`, `sni`, `address`, `otherAddresses`, `status`, `reason`, `groups`, `versions`, `rsaKeyTransport`, `negotiatedGroup`, `clientAuthRequested`, `terminator`, `certificates`, `publicTrust`, `p256Ca`, `p256CaEvidence`, `validation`, `findings`, `notMeasured`.

- `sni`, `address`, `negotiatedGroup`: string or null.
- `groups`, `versions`: object with any key and string values.
- `terminator`: `provider` and `note` required (`note` may be null); `kind`, `evidence`, `originNotMeasured` present when identified.
- `certificates[]`: `position`, `subject`, `issuer`, `keyAlgorithm`, `keyBits`, `curve`, `signatureAlgorithm`, `notBefore`, `notAfter`, `sha256`; nullability follows `CertificateInfo`.
- `publicTrust`, `p256Ca`, `p256CaEvidence`: string or null; null without a certificate, and `p256CaEvidence` also without a P-256 key.
- `validation`: `result`, `reason` (null allowed).
- `findings[]`: `ruleId`, `class`, `severity`, `fix`, `note`.

## Value lists in the findings schema that become open

`language` (both places, with `terraform`), `severity`, `context`, `asset`, `mode`, `pqc`, `family`, `track`, `status`, incomplete `reason`, `package_type`, `relation`, library `severity`. `schema` stays `const`.
