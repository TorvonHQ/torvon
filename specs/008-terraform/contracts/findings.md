# Contract: what a user sees

## Command line

- `--lang terraform` and `TORVON_LANG=terraform`; `langs list` shows `terraform`.
- `*.tf` and `*.tofu` are read by default.
- `.terraform` is skipped by default; `--no-default-excludes` reads it. The help of that flag
  names the folder.

## CBOM

- `torvon:searched-languages` may hold `terraform`; a finding's language is `terraform`.
- No new property name and no new contract version.

## Rule ids

Severity, mark and track are the tables of FR-006 and FR-008. The family of
`tls-policy-rsa-key-transport-terraform` is `rsa`, and of
`tls-policy-classical-only-terraform` is `elliptic-curve`.

| Rule id | Asset kind | Algorithm in the finding |
|---|---|---|
| `kms-asymmetric-key-terraform` | algorithm | `RSA`, `EC`, `ECDSA`, `ECDH`, `Ed25519`, `SM2` |
| `kms-post-quantum-key-terraform` | algorithm | `ML-DSA-<n>`, `ML-KEM-<n>` |
| `certificate-key-terraform` | algorithm | `RSA`, `EC` |
| `private-ca-key-terraform` | algorithm | `RSA`, `EC`, `SM2` |
| `private-ca-post-quantum-key-terraform` | algorithm | `ML-DSA-<n>` |
| `tls-private-key-terraform` | algorithm | `RSA`, `ECDSA`, `Ed25519` |
| `hardcoded-private-key-terraform` | key | `private-key` |
| `tls-policy-*-terraform` | protocol | the policy name from the table |
| `unresolved-value-terraform` | algorithm | `unspecified` |

The rules `tls-policy-*-terraform` also come from `aws_cloudfront_distribution`, with a
CloudFront policy name as the algorithm. A forced value is on the line of the resource block and
its recommendation ends with "Another argument of the resource fixes this value."

## Lines

The line of the argument. A finding from a default is on the line of the resource block. When only
the key size is a default, the finding stays on the line of the argument that names the algorithm
and still says that the value may be a default.

## Text

- Every listener finding recommends `torvon scan endpoint` to measure what is served (FR-011).
- No text says what is deployed.
- An unresolved finding's recommendation ends with the resource type and argument, for example
  `(aws_lb_listener ssl_policy)`.
