# Research: Terraform scanning

All pages read on 2026-12-23.

## R1. How Terraform rules are expressed

**Decision**: a new rule pattern kind, `declaration`, evaluated over the syntax tree.

**Rationale**: the spec needs defaults for absent arguments, a second argument deciding the
track (`key_usage`), a condition on a sibling (`protocol`, `domain_name`) and a finding for a
value that cannot be read. A tree-sitter query cannot state absence.

**Rejected**: queries plus Rust special cases (the tables would live in code); a separate
detector outside `LanguageEngine` (repeats limits, line numbers and sorting).

## R2. Grammar

**Decision**: `tree-sitter-hcl` 1.1.0.

Probed with tree-sitter 0.27 outside the repository. `resource` is `block (identifier)
(string_lit) (string_lit) (body ...)`. A plain string is `literal_value (string_lit)`; an
interpolated string is `template_expr`; a conditional, a traversal and a call have their own
node kinds, so "literal" is decidable from the node kind.

Hostile input: 100,000 nested interpolations, parentheses or blocks, a 200,000 byte heredoc
identifier and 1 MB of random bytes all returned a tree without a crash. The random bytes
were the slowest case, so the limit of time per file applies and the file is incomplete.

Deeply nested templates were later found to use far more memory than their size, so a file
over 512 KiB, or with templates nested more than 16 deep, is not parsed (FR-035).

**Consequences**: the tree walk must be iterative, because nesting depth is not bounded by the
grammar. `scanner.c` uses `assert`, so a mutation test is part of the suite.

## R3. Provider facts

| Fact | Source |
|---|---|
| `aws_kms_key` `customer_master_key_spec` defaults to `SYMMETRIC_DEFAULT`, `key_usage` to `ENCRYPT_DECRYPT`; no `key_spec` argument | [kms_key](https://github.com/hashicorp/terraform-provider-aws/blob/main/website/docs/r/kms_key.html.markdown) |
| `aws_kms_external_key` uses `key_spec`, same defaults | [kms_external_key](https://github.com/hashicorp/terraform-provider-aws/blob/main/website/docs/r/kms_external_key.html.markdown) |
| ACM default `RSA_2048` (the provider page states none) | [request-certificate](https://docs.aws.amazon.com/cli/latest/reference/acm/request-certificate.html) |
| Private CA: `key_algorithm` is required, inside `certificate_authority_configuration` | [acmpca](https://github.com/hashicorp/terraform-provider-aws/blob/main/website/docs/r/acmpca_certificate_authority.html.markdown) |
| `ssl_policy` defaults to `ELBSecurityPolicy-2016-08`; required for `HTTPS` and `TLS`; `protocol` defaults to `HTTP` on an application load balancer; `aws_alb_listener` is the same resource | [lb_listener](https://github.com/hashicorp/terraform-provider-aws/blob/main/website/docs/r/lb_listener.html.markdown) |
| `tls_private_key`: `algorithm` required (`RSA`, `ECDSA`, `ED25519`); `rsa_bits` 2048, `ecdsa_curve` `P224` | [private_key](https://github.com/hashicorp/terraform-provider-tls/blob/main/docs/resources/private_key.md) |
| KMS key specs, including `ECC_NIST_EDWARDS25519` and `ML_KEM_*` | [KMS key specs](https://docs.aws.amazon.com/kms/latest/developerguide/symm-asymm-choose-key-spec.html) |

AWS requires `key_usage` for an asymmetric key and does not accept `ENCRYPT_DECRYPT` for
elliptic curve specs other than SM2
([CreateKey](https://docs.aws.amazon.com/kms/latest/APIReference/API_CreateKey.html), read on
2026-12-24), so an `ECC_*` key left with that default has no track.

The provider pages do not list `ML_KEM_*` for the two KMS resources. The rule keeps them: a
value nobody writes costs nothing, and a new provider version is covered. The full list of
private CA algorithms in the API reference was not read; the rule matches by prefix.

## R4. Behaviour the spec leaves to the tables

- No `protocol` and no `ssl_policy`: the documented protocol default is `HTTP`, so no finding.
- `protocol` of `TCP_UDP`, `QUIC` or `TCP_QUIC`: treated as `TCP`, no policy finding.
- A literal `ssl_policy` with an unresolved `protocol`: the policy is evaluated.
- A literal `ssl_policy` with no `protocol`: the protocol is `HTTP`, so no finding.
- A literal value that no rule matches and that is not a known quiet value: unresolved.

## R5. The policy table

**Decision**: one table for application and network load balancers. It is derived from the
HTML tables of [ALB policies](https://docs.aws.amazon.com/elasticloadbalancing/latest/application/describe-ssl-policies.html)
and [NLB policies](https://docs.aws.amazon.com/elasticloadbalancing/latest/network/describe-ssl-policies.html):
"Protocols by policy" for versions, "Ciphers by policy" for RSA key exchange (a suite that
starts with neither `ECDHE-`, `DHE-` nor `TLS_`), "Key exchange groups by policy" for ML-KEM.
The names present on both pages have the same versions and ciphers.

`2015-05` is on the network page only, and no group table lists it; it is classed `none`.

Names are written without the `ELBSecurityPolicy-` prefix. `min` is the lowest TLS version.

| Policy | min | RSA key exchange | ML-KEM |
|---|---|---|---|
| 2015-05 | 1.0 | yes | none |
| 2016-08 | 1.0 | yes | none |
| FS-1-1-2019-08 | 1.1 | no | none |
| FS-1-2-2019-08 | 1.2 | no | none |
| FS-1-2-Res-2019-08 | 1.2 | no | none |
| FS-1-2-Res-2020-10 | 1.2 | no | none |
| FS-2018-06 | 1.0 | no | none |
| TLS-1-1-2017-01 | 1.1 | yes | none |
| TLS-1-2-2017-01 | 1.2 | yes | none |
| TLS-1-2-Ext-2018-06 | 1.2 | yes | none |
| TLS13-1-0-2021-06 | 1.0 | yes | none |
| TLS13-1-0-FIPS-2023-04 | 1.0 | yes | none |
| TLS13-1-0-FIPS-PQ-2025-09 | 1.0 | yes | hybrid |
| TLS13-1-0-PQ-2025-09 | 1.0 | yes | hybrid |
| TLS13-1-1-2021-06 | 1.1 | yes | none |
| TLS13-1-1-FIPS-2023-04 | 1.1 | yes | none |
| TLS13-1-2-2021-06 | 1.2 | no | none |
| TLS13-1-2-CNSA2-INTEROP2-FIPS-PQ-2026-07 | 1.2 | no | pure |
| TLS13-1-2-Ext0-FIPS-2023-04 | 1.2 | no | none |
| TLS13-1-2-Ext0-FIPS-PQ-2025-09 | 1.2 | no | hybrid |
| TLS13-1-2-Ext0-RFC9151-FIPS-2023-07 | 1.2 | yes | none |
| TLS13-1-2-Ext1-2021-06 | 1.2 | yes | none |
| TLS13-1-2-Ext1-FIPS-2023-04 | 1.2 | yes | none |
| TLS13-1-2-Ext1-FIPS-PQ-2025-09 | 1.2 | yes | hybrid |
| TLS13-1-2-Ext1-PQ-2025-09 | 1.2 | yes | hybrid |
| TLS13-1-2-Ext2-2021-06 | 1.2 | yes | none |
| TLS13-1-2-Ext2-FIPS-2023-04 | 1.2 | yes | none |
| TLS13-1-2-Ext2-FIPS-PQ-2025-09 | 1.2 | yes | hybrid |
| TLS13-1-2-Ext2-PQ-2025-09 | 1.2 | yes | hybrid |
| TLS13-1-2-FIPS-2023-04 | 1.2 | no | none |
| TLS13-1-2-FIPS-PQ-2025-09 | 1.2 | no | hybrid |
| TLS13-1-2-PQ-2025-09 | 1.2 | no | hybrid |
| TLS13-1-2-RFC9151-FIPS-2023-07 | 1.2 | no | none |
| TLS13-1-2-RFC9151-INTEROP1-FIPS-2023-07 | 1.2 | no | none |
| TLS13-1-2-RFC9151-INTEROP2-FIPS-2023-07 | 1.2 | no | none |
| TLS13-1-2-RFC9151-INTEROP3-FIPS-2023-07 | 1.2 | no | none |
| TLS13-1-2-RFC9151-INTEROP4-FIPS-2023-07 | 1.2 | yes | none |
| TLS13-1-2-Res-2021-06 | 1.2 | no | none |
| TLS13-1-2-Res-FIPS-2023-04 | 1.2 | no | none |
| TLS13-1-2-Res-FIPS-PQ-2025-09 | 1.2 | no | hybrid |
| TLS13-1-2-Res-PQ-2025-09 | 1.2 | no | hybrid |
| TLS13-1-3-2021-06 | 1.3 | no | none |
| TLS13-1-3-CNSA2-INTEROP1-FIPS-PQ-2026-07 | 1.3 | no | pure |
| TLS13-1-3-FIPS-2023-04 | 1.3 | no | none |
| TLS13-1-3-FIPS-PQ-2025-09 | 1.3 | no | hybrid |
| TLS13-1-3-PQ-2025-09 | 1.3 | no | hybrid |
| TLS13-1-3-RFC9151-FIPS-2023-07 | 1.3 | no | none |

## R11. `.tfvars` files

The syntax is the one of `.tf`, so the grammar and the private key rule work as they are: the
extension is added to the language. They hold no `resource` block, so no declaration rule fires.

## R12. CloudFront viewer policies

Read on 2026-12-25:
[supported protocols and ciphers](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/secure-connections-supported-viewer-protocols-ciphers.html),
[`ViewerCertificate`](https://docs.aws.amazon.com/cloudfront/latest/APIReference/API_ViewerCertificate.html) and
[`aws_cloudfront_distribution`](https://github.com/hashicorp/terraform-provider-aws/blob/main/website/docs/r/cloudfront_distribution.html.markdown).

- The provider documents `TLSv1` as the default of `minimum_protocol_version`.
- AWS sets the policy to `TLSv1` when `CloudFrontDefaultCertificate` is true, whatever is given.
- RSA key exchange is read from the cipher table: a row without `ECDHE` among the TLS 1.2 ciphers.
- "Quantum-safe key exchanges are only supported with TLS 1.3." The page lists `X25519MLKEM768`
  and `SecP256r1MLKEM768` and does not map them to policies. Every policy offers TLS 1.3, so
  each is recorded as `hybrid`. This is a reading of the page, not a statement in it.
- `SSLv3` also permits TLS 1.0, which its row records as the lowest TLS version. SSL 3.0 itself
  gives no finding of its own.

| Policy | Lowest TLS version | RSA key exchange | ML-KEM |
|---|---|---|---|
| SSLv3 | 1.0 | yes | hybrid |
| TLSv1 | 1.0 | yes | hybrid |
| TLSv1_2016 | 1.0 | yes | hybrid |
| TLSv1.1_2016 | 1.1 | yes | hybrid |
| TLSv1.2_2018 | 1.2 | yes | hybrid |
| TLSv1.2_2019 | 1.2 | no | hybrid |
| TLSv1.2_2021 | 1.2 | no | hybrid |
| TLSv1.2_2025 | 1.2 | no | hybrid |
| TLSv1.3_2025 | 1.3 | no | hybrid |

## R6. What a finding names

**Decision**: a policy finding has asset kind `protocol` and, as its algorithm, the policy name
taken from the table. An unresolved finding has algorithm `unspecified`; its recommendation
ends with the resource type and argument from the declaration table. A finding from a default
says that the value may be a default.

**Rationale**: the reader sees which policy to change, and no byte of the source is copied.

## R7. Reports with a recommendation that varies

HTML and JSON group findings by rule id and show the first recommendation, and the SARIF rule
descriptor takes the first one too. With R6 that text can differ within a rule.

**Decision**: group by rule id and recommendation; the SARIF descriptor uses the rule's own
recommendation from the catalogue, passed in as the titles are today.

**Rejected**: a new finding field and `torvon:` property for the detail, which changes the
contract and every report for one rule's needs.

## R8. Contract

`torvon:searched-languages` gains `terraform`. `torvon validate` of 0.1.3 and earlier refuses an
unknown id. No existing CBOM stops being valid, so this is not marked as breaking; the release
notes say so.

## R10. Performance (SC-008)

A release build, before and after, in alternating runs over two inputs made once from
`corpus/trees` before any code change, so neither holds a `.tf` file: **large**, 100 copies of
the trees, where the limit of 5% applies, and **small**, one copy. SC-008 holds on the large
input.
