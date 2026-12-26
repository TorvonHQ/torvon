# Contract: rule format additions

Schema stays `1`. These additions are read only from the embedded files. A file that uses them
wrongly fails the load with the existing problem report.

## Files

| File | Holds |
|---|---|
| `terraform.toml` | the rules and their mappings; rule ids carry no provider name |
| `terraform-aws.toml`, `terraform-tls.toml` | the declarations of one provider |
| `terraform-tls-policies-aws.toml` | the policy table of one provider |

A new provider adds its declaration file, its policy table if it has named policies, mappings
in `terraform.toml` and corpus cases.

## Declarations and rules

The two tables below are in `terraform-aws.toml` and `terraform.toml`.

```toml
schema = 1

[[declaration]]
id = "aws-kms-key-spec"
provider = "aws"
resources = ["aws_kms_key"]
argument = "customer_master_key_spec"
default = "SYMMETRIC_DEFAULT"
quiet = ["SYMMETRIC_DEFAULT", "HMAC_[0-9]+"]
source = "https://github.com/hashicorp/terraform-provider-aws/blob/main/website/docs/r/kms_key.html.markdown"
read = "2026-12-23"

[[rule]]
id = "kms-asymmetric-key-terraform"
language = "terraform"
title = "Quantum-vulnerable KMS key declared"
severity = "high"
pqc = "vulnerable"
family = { rsa = "RSA", "elliptic-curve" = "EC|ECDSA|ECDH|Ed25519|SM2" }
asset = "algorithm"
primitive = "unknown"
recommendation = "..."
positive = ["terraform/kms-asymmetric-key-terraform/positive-01.tf"]
negative = ["terraform/kms-asymmetric-key-terraform/negative-01.tf"]

[rule.pattern]
kind = "declaration"

[[rule.pattern.mapping]]
declarations = ["aws-kms-key-spec", "aws-kms-external-key-spec"]
# `usage` and `size` defaults carry `source` and `read`, left out here.
usage = { argument = "key_usage", default = "ENCRYPT_DECRYPT" }

[[rule.pattern.mapping.value]]
match = "RSA_(?<size>[0-9]+)"
algorithm = "RSA"
on_usage.ENCRYPT_DECRYPT = { track = "A", status = "collectable", primitive = "pke" }
on_usage.KEY_AGREEMENT = { track = "A", status = "collectable", primitive = "key-agree" }
on_usage.SIGN_VERIFY = { track = "B", primitive = "signature" }

[[rule.pattern.mapping.value]]
match = "ECC_NIST_P(?<size>[0-9]+)"
algorithm = "EC"
on_usage.SIGN_VERIFY = { algorithm = "ECDSA", track = "B", primitive = "signature" }
on_usage.KEY_AGREEMENT = { algorithm = "ECDH", track = "A", status = "collectable", primitive = "key-agree" }
```

The `ECC_*` entries name no `ENCRYPT_DECRYPT`, so the default gives track A to RSA and SM2 and
none to `ECC_*` (FR-007). A usage that no `on_usage` entry names, or that
is unresolved, leaves the value entry's algorithm and gives no track.

Listener rules use `declarations` and `policy` in place of mappings: `rsa-key-exchange`,
`classical-only`, `legacy-protocol`, `hybrid-mlkem` or `pure-mlkem`. The policy is looked up in
the table of the declaration's provider. The unresolved rule uses `on = "unresolved"` alone. The private key rule is a `kind = "regex"` rule with `redact = true` and
`search = "everywhere"`, as the Java one.

A declaration may hold `forced = { argument = "cloudfront_default_certificate", values =
["true"], value = "TLSv1" }`, read in the block of the declaration. The CloudFront policies are
`[[tls_policy]]` entries of provider `aws`, in the same file as the load balancer ones.

## `terraform-tls-policies-aws.toml`

```toml
schema = 1

[[tls_policy]]
provider = "aws"
name = "ELBSecurityPolicy-TLS13-1-2-2021-06"
min_version = "1.2"
rsa_key_exchange = false
mlkem = "none"
```
