# Feature Specification: Scan Terraform

**Feature Branch**: `feature/008-terraform`

**Created**: 2026-12-23

**Status**: Draft

**Input**: `torvon scan repo` ignores Terraform configuration for AWS today. It reads it and reports it in the same outputs as source code findings.

## Baseline

`torvon 0.1.3 (0b0abcc) cyclonedx-1.6 rules-290`, on a folder with a Java file with no cryptography and a `main.tf` that declares an RSA-2048 KMS key:

```text
scanned 1 files, skipped 1 (not-source 1); 0 findings
```

With `--strict` the exit code is 0. The file counts as `not-source`; no output names it. The list of what is not measured says in general terms that such files are not read.

## Terms

- **pqc mark, track, status**: as in `docs/reference/cbom-format.mdx`.
- **Declared value**: what a Terraform file says. It is not proof of what is deployed.
- **Unresolved value**: a declared value the scan cannot read from the file alone, such as `var.key_spec`.

## Clarifications

### Session 2026-12-23

- Q: Which Terraform provider is covered? → A: `hashicorp/aws` and `hashicorp/tls`, for the resources in the tables below. Other providers are listed as not measured.
- Q: Are other providers prepared for? → A: `hashicorp/aws` and `hashicorp/tls` only. The rule format and the evaluator MUST accept other providers as data (FR-029).
- Q: What does the scan report for `var.x` when the variable has a default? → A: Unresolved. A `.tfvars` file, an environment variable or the command line can replace the default. A `local` with a literal value in the same file is resolved.
- Q: What if an argument is absent? → A: The default applies only when the provider or AWS documents one. The default is kept in a data table with its source and the date it was read.
- Q: Why is RSA key transport `high` here and `critical` in `scan endpoint`? → A: The endpoint scan sees the server accept it. A policy name shows only that the listener permits it: with an ECDSA certificate it cannot be negotiated, and the file may not show the certificate.
- Q: Does the CBOM contract version change? → A: No. New values and properties are additions.

### Session 2026-12-25

Added after the listeners.

- Q: Are `.tfvars` files read? → A: Yes, for private keys (FR-030). Their values are still not used to resolve a variable.
- Q: Is CloudFront covered? → A: Yes, the viewer TLS policy of `aws_cloudfront_distribution` (FR-031 to FR-033). Origin settings are not read.
- Q: Does a CloudFront policy permit ML-KEM? → A: Every CloudFront policy is recorded as hybrid. AWS states that its ML-KEM groups work with TLS 1.3 only and every policy offers TLS 1.3, but does not map groups to policies (R12).
- Q: Is a distribution that uses the CloudFront certificate reported? → A: Yes. AWS applies `TLSv1` to it, whatever the file says, and the recommendation says that another argument fixes the value.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Find quantum-vulnerable cryptography declared in Terraform (Priority: P1)

A platform engineer scans an infrastructure repository and sees which KMS keys, certificates and load balancer listeners declare RSA or elliptic curve cryptography, with the file and line to change.

**Why this priority**: The key exchange of a service behind a load balancer is set by the listener policy, not by the application code. It is exposed to traffic recorded today, and one line changes it.

**Independent Test**: Scan a folder that holds only `.tf` files with one resource of each row of the tables below, and compare the findings with the tables.

**Acceptance Scenarios**:

1. **Given** an `aws_lb_listener` with `ssl_policy = "ELBSecurityPolicy-TLS13-1-2-2021-06"`, **When** it is scanned, **Then** a high finding says the policy permits no ML-KEM group, with track A and `collectable-today`.
2. **Given** the same listener with `ELBSecurityPolicy-TLS13-1-2-Res-PQ-2025-09`, **When** it is scanned, **Then** the only listener finding is informational, marked `hybrid`.
3. **Given** an `aws_kms_key` with `customer_master_key_spec = "RSA_2048"` and `key_usage = "SIGN_VERIFY"`, **When** it is scanned, **Then** a high finding names RSA, 2048 bits, track B.
4. **Given** an `aws_kms_key` with no key spec, **When** it is scanned, **Then** there is no finding, because the documented default is symmetric.
5. **Given** an `aws_kms_key` with `customer_master_key_spec = var.spec`, **When** it is scanned, **Then** an informational finding says the value was not determined, and nothing says the key is safe.

---

### Edge Cases

- A conditional (`var.pq ? "ML_DSA_65" : "RSA_2048"`), a function call or an interpolated string: unresolved.
- A listener whose `protocol` is `HTTP`, `TCP`, `UDP`, `TCP_UDP`, `QUIC` or `TCP_QUIC`: no policy finding. A listener with no `protocol` is `HTTP`, the documented default. A listener with no `ssl_policy` and an unresolved `protocol`: unresolved.
- A policy name that is not in the table, such as one published after the release: unresolved, never taken as safe.
- `private_key = file("server.key")`: no finding on the Terraform line.
- A Terraform file with syntax errors: counted as today, and what was parsed is reported.
- A resource type with the same argument name in another provider: no finding.

## Requirements *(mandatory)*

### Functional Requirements

**Files read**

- **FR-001**: `scan repo` MUST read these files by default, chosen by name:

  | Kind | Names | `--lang` id |
  |---|---|---|
  | Terraform | `*.tf`, `*.tofu`, `*.tfvars` | `terraform` |

- **FR-002**: The name only selects a file. What it holds MUST be decided by its content. A selected file with no recognized content gives no finding and is not incomplete. A file whose recognized content could not be fully read is incomplete, and with `--strict` the exit code is 1.
- **FR-003**: The id MUST work in `--lang`, `torvon langs list`, `torvon rules list` and `torvon:searched-languages`. A run with `--lang java` MUST NOT read these files.
- **FR-005**: The folder `.terraform` MUST be skipped by default, because it holds downloaded copies of modules and providers. `--no-default-excludes` turns this off, as for the other folders.

**Terraform**

- **FR-006**: The scan MUST report the resources below. Severity, mark and track come from the literal value.

  | Rule id | Resource and argument | Values | Severity | Mark | Track |
  |---|---|---|---|---|---|
  | `kms-asymmetric-key-terraform` | `aws_kms_key` `customer_master_key_spec`; `aws_kms_external_key` `key_spec` | `RSA_*`, `ECC_*`, `SM2` | high | `vulnerable` | see FR-007 |
  | `kms-post-quantum-key-terraform` | the same | `ML_DSA_*`, `ML_KEM_*` | info | `post-quantum` | B for ML-DSA, A for ML-KEM |
  | `certificate-key-terraform` | `aws_acm_certificate` `key_algorithm` | `RSA_*`, `EC_*` | medium | `vulnerable` | B |
  | `private-ca-key-terraform` | `aws_acmpca_certificate_authority` `key_algorithm` | `RSA_*`, `EC_*`, `SM2` | high | `vulnerable` | B, `long-lived-forgeable` |
  | `private-ca-post-quantum-key-terraform` | the same | `ML_DSA_*` | info | `post-quantum` | B |
  | `tls-private-key-terraform` | `tls_private_key` `algorithm` | `RSA`, `ECDSA`, `ED25519` | high | `vulnerable` | B for `ED25519`, none otherwise |
  | `hardcoded-private-key-terraform` | any string or heredoc | private key PEM header and body | critical | `not-flagged` | none |

- **FR-007**: The track of `kms-asymmetric-key-terraform` MUST come from `key_usage`: `ENCRYPT_DECRYPT` and `KEY_AGREEMENT` give track A and `collectable-today`; `SIGN_VERIFY` gives track B. An unresolved `key_usage` gives no track, and neither does an `ECC_*` key with `ENCRYPT_DECRYPT`, written or by default, which AWS does not accept.
- **FR-008**: The `ssl_policy` of `aws_lb_listener` and its alias `aws_alb_listener` MUST be looked up in a table of AWS policy names. Every row that applies gives a finding:

  | Rule id | Condition | Severity | Mark | Track |
  |---|---|---|---|---|
  | `tls-policy-rsa-key-transport-terraform` | the policy permits RSA key exchange | high | `vulnerable` | A, `collectable-today` |
  | `tls-policy-classical-only-terraform` | the policy permits no ML-KEM group | high | `vulnerable` | A, `collectable-today` |
  | `tls-policy-legacy-protocol-terraform` | the policy permits TLS 1.0 or 1.1 | medium | `not-flagged` | none |
  | `tls-policy-hybrid-mlkem-terraform` | the policy permits a hybrid ML-KEM group | info | `hybrid` | A |
  | `tls-policy-pure-mlkem-terraform` | the policy permits ML-KEM and no hybrid group | info | `post-quantum` | A |

- **FR-009**: An absent argument MUST take the documented default below. The finding is on the line of the resource block, and the recommendation says that the value may be a default.

  | Argument | Default |
  |---|---|
  | KMS key spec | `SYMMETRIC_DEFAULT` (no finding) |
  | KMS `key_usage` | `ENCRYPT_DECRYPT` |
  | `aws_acm_certificate` `key_algorithm`, when `domain_name` is set | `RSA_2048` |
  | `ssl_policy`, when `protocol` is `HTTPS` or `TLS` | `ELBSecurityPolicy-2016-08` |
  | `tls_private_key` `rsa_bits`, `ecdsa_curve` | `2048`, `P224` |

- **FR-010**: A value that is not a literal, a same-file literal `local` or a documented default MUST give the informational finding `unresolved-value-terraform`, with algorithm `unspecified` and mark `not-flagged`. It names the resource type and the argument, never the expression.
- **FR-011**: No Terraform finding may say what is deployed. The recommendation for a listener MUST name `torvon scan endpoint` as the way to measure it.

- **FR-029**: Rule ids, titles and recommendations MUST NOT depend on the provider. Resource types, arguments, defaults, values and policy names are data of one provider. Adding a provider whose values are read from the arguments of one resource MUST NOT need a new rule id or a change in Rust code. The list of embedded rule files and the sentences of what is not measured are not covered by this: they name providers.

**Additions of 2026-12-25**

- **FR-030**: A private key written in a `*.tfvars` file MUST give `hardcoded-private-key-terraform`, on one line with escaped line breaks or in a heredoc. No other rule reads a value of these files.
- **FR-031**: The `minimum_protocol_version` of the `viewer_certificate` block of `aws_cloudfront_distribution` MUST be looked up in a table of CloudFront policy names, and give the findings of FR-008 that apply. An absent argument is `TLSv1`, with the note of FR-009. A name that is not in the table is unresolved (FR-010).
- **FR-032**: When `cloudfront_default_certificate` of that block is `true`, the policy MUST be taken as `TLSv1`, whatever is written, and the recommendation MUST say that another argument fixes the value. When it is unresolved, the written value or the default is evaluated.
- **FR-033**: A `dynamic` block in place of `viewer_certificate` MUST give an unresolved finding, never the default.

- **FR-034**: An override file (`override.tf`, `*_override.tf`) MUST get no default. A resource whose block holds a syntax error MUST NOT get a default in place of an argument that was not read: it is unresolved. Sibling values of a condition are compared ignoring letter case.
- **FR-035**: A Terraform file over 512 KiB, or with templates nested more than 16 deep, MUST NOT be parsed. It is incomplete, and the private key rule still reads it.

FR-011 and FR-029 apply: titles and recommendations of `tls-policy-*-terraform` speak of a TLS policy, not of a listener.

**Safety and output**

- **FR-022**: No finding, report, error or log may hold key or secret material or a Terraform expression. No hash of a private key is written.
- **FR-024**: Every parser MUST be bounded in memory, time and nesting depth. A malformed file MUST NOT stop the scan or panic.
- **FR-025**: `cbom`, `json`, `html` and `sarif` MUST carry the new findings; as for any rule, `sarif` lists informational ones only with `--sarif-inventory`.
- **FR-026**: The same files MUST give byte-identical output, whatever the order of the walk or the number of threads.
- **FR-027**: The list of what is not measured, `docs/reference/limits.mdx`, `README.md` and `corpus/README.md` MUST be updated in the same change, and MUST name what stays out.
- **FR-028**: No text may state regulatory requirements, deadlines, fines or quantum timelines.

### Key Entities

- **Terraform declaration**: a resource type, an argument, its literal, default or unresolved value, and its line.
- **TLS policy entry**: a policy name, the protocol versions it permits, whether it permits RSA key exchange, and its ML-KEM class. Kept as data, with its source and the date it was read.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every row of the tables in FR-006 and FR-008 has at least one passing positive case and one passing negative case.
- **SC-002**: On the baseline folder, the key declared in `main.tf` is reported.
- **SC-003**: No byte sequence of 16 bytes or more from a test private key, in raw, hexadecimal or base64 form, appears in any output.
- **SC-005**: The golden outputs of the existing trees change only in the list of what is not measured and the searched languages.
- **SC-006**: 100% of the CBOMs with the new findings pass `torvon validate`.
- **SC-008**: Scanning a repository with none of the new files takes at most 5% longer than before, measured on the large input of `research.md` R10.

## Out of Scope

- Other Terraform providers, other AWS resources with a TLS setting (API Gateway, OpenSearch, Transfer Family), and Classic Load Balancer policies.
- Terraform modules followed across files, `.tf.json`, plan files and state files, the values of `.tfvars` files other than private keys, and the origin settings of CloudFront. A state file can hold private keys in clear text, so the list of what is not measured names it.
- CloudFormation, Kubernetes, Helm, Ansible, Nginx and Envoy.

## Assumptions

- `tree-sitter-hcl` 1.1.0 (Apache-2.0) can serve as the Terraform grammar. It parsed a sample resource with tree-sitter 0.27, the version in use; the plan still checks it on hostile input.
- The new findings can make a pipeline that uses `--fail-on` fail after an update, as any new rule can. The release notes say so and show `--lang` and `--exclude` as the ways to narrow a run.

## Sources

Read on 2026-12-23. The tables of the plan cite the exact page of each value.

- Terraform AWS provider: [`aws_kms_key`](https://registry.terraform.io/providers/hashicorp/aws/latest/docs/resources/kms_key), [`aws_kms_external_key`](https://registry.terraform.io/providers/hashicorp/aws/latest/docs/resources/kms_external_key), [`aws_acm_certificate`](https://registry.terraform.io/providers/hashicorp/aws/latest/docs/resources/acm_certificate), [`aws_acmpca_certificate_authority`](https://registry.terraform.io/providers/hashicorp/aws/latest/docs/resources/acmpca_certificate_authority), [`aws_lb_listener`](https://registry.terraform.io/providers/hashicorp/aws/latest/docs/resources/lb_listener)
- Terraform TLS provider: [`tls_private_key`](https://registry.terraform.io/providers/hashicorp/tls/latest/docs/resources/private_key)
- AWS: [load balancer security policies](https://docs.aws.amazon.com/elasticloadbalancing/latest/application/describe-ssl-policies.html), [KMS key specs](https://docs.aws.amazon.com/kms/latest/developerguide/symm-asymm-choose-key-spec.html), [ACM key algorithms](https://docs.aws.amazon.com/cli/latest/reference/acm/request-certificate.html), [private CA creation](https://docs.aws.amazon.com/privateca/latest/userguide/create-CA.html)
