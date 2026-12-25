# Quickstart: validate Terraform scanning

Contracts: [findings](contracts/findings.md). Tables: spec FR-006 and FR-008.

## Sample

Create `demo/main.tf` outside the repository:

```hcl
resource "aws_kms_key" "sign" {
  customer_master_key_spec = "RSA_2048"
  key_usage                = "SIGN_VERIFY"
}

resource "aws_kms_key" "plain" {}

resource "aws_kms_key" "from_var" {
  customer_master_key_spec = var.spec
}

resource "aws_lb_listener" "web" {
  protocol   = "HTTPS"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-2-2021-06"
}
```

## Run

```sh
cargo run -p torvon-scan -- scan repo demo --format json --fail-on high
```

Expected, exit code 1:

| Line | Rule | Severity |
|---|---|---|
| 2 | `kms-asymmetric-key-terraform`, RSA 2048, track B | high |
| 9 | `unresolved-value-terraform` | info |
| 14 | `tls-policy-classical-only-terraform`, track A | high |

Nothing for `aws_kms_key.plain`. Change the policy to
`ELBSecurityPolicy-TLS13-1-2-Res-PQ-2025-09`: line 14 gives only
`tls-policy-hybrid-mlkem-terraform`, info.

`scan repo demo --lang java` reads no `.tf` file.

## Tests

```sh
cargo test -p torvon-rules
cargo test -p torvon-detect
cargo test -p torvon-report
cargo test -p torvon-scan
scripts/check.sh
```

## Success criteria

- SC-005: review the diff of the golden files by hand. Only the list of what is not measured
  and the searched languages change.
- SC-006: `scan repo demo --format cbom` then `torvon validate` on the file.
- SC-008: research R10.
