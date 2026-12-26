# Tasks: Scan Terraform

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: required (constitution, principle V). In each block, write the test or corpus case,
see it fail, then implement.

## Phase 1: Setup

- [X] T001 Record the SC-008 baseline before any code changes: make the two inputs of R10 outside the repository and keep them for T038
- [X] T002 Add `tree-sitter-hcl = "1.1.0"` to `crates/torvon-detect/Cargo.toml`; run `cargo test -p torvon-arch-tests`, `cargo deny check` if installed, and `scripts/third-party-licenses.sh` as its header describes

## Phase 2: Foundational (language `terraform`, no finding yet)

- [X] T003 Write failing tests: `.tf` and `.tofu` classify as Terraform and `A.TF` does not, in `crates/torvon-detect/src/language/source_language_tests.rs`; `terraform` is an accepted searched language, in `crates/torvon-cbom/src/contract/coverage.rs`
- [X] T004 Add `Language::Terraform => "terraform"` after `Js` in `crates/torvon-rules/src/rule.rs`, its extensions `tf`, `tofu` in `crates/torvon-rules/src/file_scope.rs`, and update the language lists in `crates/torvon-rules/src/rule.rs` tests, `crates/torvon-rules/tests/it/catalogue.rs` and `RULE_LANGUAGE_VALUES`
- [X] T005 Add `SourceLanguage::Terraform` to `crates/torvon-detect/src/language/source_language.rs`, the grammar `tree_sitter_hcl::LANGUAGE` and the helper pattern `(comment) @comment` to `crates/torvon-detect/src/language/grammar.rs`; adjust the helper-pattern test so Terraform is expected to capture only comments
- [X] T006 Add `terraform` to `LANGUAGE_IDS` in `crates/torvon-cbom/src/contract/coverage.rs`
- [X] T007 [P] Write a failing walk test (a `.tf` under `.terraform/` is skipped, and read with default excludes off) in `crates/torvon-vfs/tests/it/directory_walk.rs`, then add `.terraform` to `DEFAULT_FOLDERS` in `crates/torvon-vfs/src/directory/exclude_set.rs`
- [X] T008 Name `.terraform` in the `--no-default-excludes` help in `crates/torvon-scan/src/args/scan_repo.rs`; review and accept the insta snapshots under `crates/torvon-scan/src/snapshots/` and `crates/torvon-scan/tests/it/snapshots/`

**Checkpoint**: `cargo test` passes for `torvon-rules`, `torvon-detect`, `torvon-vfs`, `torvon-cbom`, `torvon-scan`.

## Phase 3: User Story 1, quantum-vulnerable cryptography declared in Terraform (P1)

**Goal**: KMS keys, certificates, private CAs, `tls_private_key`, listeners and embedded private
keys are reported with file and line.

**Independent test**: scan a folder with only `.tf` files, one resource per row of the tables in
FR-006 and FR-008, and compare with the tables.

### 3a. Embedded private key (regex rule, works on the present engine)

- [X] T009 [P] [US1] Add corpus cases in `corpus/terraform/hardcoded-private-key-terraform/`: positives for a heredoc, an indented `<<-` heredoc and a one-line string with `\n`; negatives for `file("server.key")`, a public key, a PEM header with no body and a certificate. Use a made-up base64 body, never a real key, as the Java cases do
- [X] T010 [US1] Create `crates/torvon-rules/rules/terraform.toml` with `schema = 1` and the rule `hardcoded-private-key-terraform` (copy the pattern, `redact`, `search` and `anti_pattern` of `hardcoded-private-key-java`; a `title` and a recommendation for Terraform), and register the file in `crates/torvon-rules/src/builtin_catalogue.rs`; add `Lang::Terraform` to `crates/torvon-scan/src/args/choices.rs` (the language now has a rule), expect `terraform` in the `langs list` test of `crates/torvon-scan/tests/it/rules_list.rs`, accept the help snapshots; add the new ids to `crates/torvon-rules/tests/snapshots/previous_rules.txt` with `TORVON_BLESS=1 cargo test -p torvon-rules --test it previous_rules` and confirm the diff only adds lines; re-bless the existing golden files with `TORVON_BLESS=1` (detect `golden::`, scan `report_golden::`) and confirm only the searched languages changed; `cargo test` passes for `torvon-rules`, `torvon-detect` and `torvon-scan`

### 3b. Declaration format (`torvon-rules`)

- [X] T011 [US1] Write failing loader tests in a new `crates/torvon-rules/tests/it/loader_declaration.rs` (register it in `main.rs`): a valid `[[declaration]]`, rule of `kind = "declaration"` with `value` and `usage`, one with `policy`, one with `on = "unresolved"`, a `[[tls_policy]]`; two providers with the same policy name; refused: unknown declaration id, a declaration or policy without `provider`, a mapping that mixes providers, `default` without `source` and `read`, two of `value`/`policy`/`on`, bad `match` expression, duplicate declaration id or policy name, `declaration` kind on a language other than `terraform`. Formats are in [contracts/rule-format.md](contracts/rule-format.md)
- [X] T012 [P] [US1] Implement the `Declaration` type and its loader in `crates/torvon-rules/src/declaration.rs` (fields in [data-model.md](data-model.md))
- [X] T013 [P] [US1] Implement the `TlsPolicy` type and its loader in `crates/torvon-rules/src/tls_policy.rs`
- [X] T014 [US1] Add `Pattern::Declaration` with mappings (declarations, usage, value entries), policy class and `on` in `crates/torvon-rules/src/rule_declaration.rs`; wire it in `rule_pattern.rs`, the consistency checks in `rule_consistency.rs`, and the new top-level tables in `rule_text.rs`, `rule_loader.rs` and `rule_set.rs` (expose `declarations()` and `tls_policies()` on `RuleSet` as `libraries()` is, with empty defaults)

### 3c. Reading a Terraform file (`torvon-detect`)

- [X] T015 [US1] Write failing unit tests for reading resources in `crates/torvon-detect/src/engine/terraform/blocks.rs`: resource type, block line, attributes, nested block, literal `locals`, a `local` defined twice, a file with syntax errors, 100,000 nested blocks without stack overflow. Then implement with an iterative tree walk that checks the file clock
- [X] T016 [US1] Write failing tests for `Literal`, `Default`, `Unresolved` and `Absent` in `crates/torvon-detect/src/engine/terraform/value.rs`, then implement: plain string, number, literal heredoc and same-file literal `local` are literal; `var.x`, conditional, call, interpolation are unresolved; `null` is absent; an absent argument with an unresolved `when_value` sibling is unresolved

The tests below are written before the evaluator. They stay red until 3e.

- [X] T017 [P] [US1] In a new `crates/torvon-detect/tests/it/hostile_terraform.rs`: deep nesting, unterminated strings and heredocs, random bytes and a fixed set of mutations of the corpus files finish without panic; a file over the time limit is incomplete and the scan goes on
- [X] T018 [P] [US1] In `crates/torvon-scan/tests/it/scan_terraform.rs` (new, register in `main.rs`): marker strings placed in variable names, expressions, interpolations and a key body appear in no output of any format; no window of 16 bytes of the made-up key body appears in any output as text, hexadecimal or base64 (SC-003); two runs over the same tree give byte-identical output (the command has no thread option, so T024 covers `ScanOptions::threads` 1 and 8); `--lang java` reads no `.tf`; `--strict` exits 0 on valid files; `torvon validate` accepts the CBOM (SC-006)
- [X] T019 [US1] Implement the six-step evaluation of [data-model.md](data-model.md) for `value` rules and `on = "unresolved"` in `crates/torvon-detect/src/engine/terraform/evaluate.rs`; add `Matcher::Declaration` in `language_engine.rs` and call it from `file_matcher.rs`, within the match and time limits. No provider, resource type, argument or value in the Rust code; prove it with a test that loads a made-up provider from TOML text and gets its findings (FR-029)
- [X] T020 [US1] Add the note taken from embedded data to `RawFinding` in `crates/torvon-detect/src/engine/found.rs` (part of the sort and repeat key), and append it to the recommendation in `crates/torvon-detect/src/assembly/cbom_assembly.rs`

### 3d. KMS, ACM, private CA and `tls_private_key`

- [X] T021 [P] [US1] Corpus in `corpus/terraform/kms-asymmetric-key-terraform/` and `corpus/terraform/kms-post-quantum-key-terraform/`: every value family of FR-006, both resources, each `key_usage`, including an SM2 key with no `key_usage` (track A) and an ECC key with no `key_usage` (no track); negatives: no key spec, `SYMMETRIC_DEFAULT`, `HMAC_256`, `var.spec`, the same argument on a resource of another provider
- [X] T022 [P] [US1] Corpus in `corpus/terraform/certificate-key-terraform/`, `private-ca-key-terraform/` and `private-ca-post-quantum-key-terraform/`: RSA, EC, SM2, ML-DSA; `key_algorithm` inside `certificate_authority_configuration`; ACM default with `domain_name`; negatives: ACM import without `domain_name`, other provider
- [X] T023 [P] [US1] Corpus in `corpus/terraform/tls-private-key-terraform/` and `corpus/terraform/unresolved-value-terraform/`: `RSA` with and without `rsa_bits`, `ECDSA` with and without `ecdsa_curve`, `ED25519`; unresolved by variable, conditional, call, interpolation and an unknown literal; negatives: literal `local`, default values
- [X] T024 [US1] Write failing tests in a new `crates/torvon-detect/tests/it/scan_terraform.rs` (register in `main.rs`) asserting line, rule id, algorithm, key size, severity, pqc, track and status for the rows of FR-006 and the defaults of FR-009 (User Story 1, scenarios 3, 4 and 5), no track for an ECC key with no `key_usage` (FR-007), a recommendation that says the value may be a default (FR-009) and one that ends with the resource type and argument for an unresolved value (FR-010), context `test` under `tests/`, and the same findings with `ScanOptions::threads` 1 and 8 (FR-026)
- [X] T025 [US1] Add the declarations and the six declaration rules of FR-006 plus `unresolved-value-terraform` to `crates/torvon-rules/rules/terraform.toml`, with the declarations in `terraform-aws.toml` and `terraform-tls.toml` (registered in `builtin_catalogue.rs`), with sources from R3 in [research.md](research.md), algorithm names from [contracts/findings.md](contracts/findings.md), titles and recommendations; add the new ids to `crates/torvon-rules/tests/snapshots/previous_rules.txt` with `TORVON_BLESS=1 cargo test -p torvon-rules --test it previous_rules` and confirm the diff only adds lines; tests of T024 and the oracle pass

### 3e. Listener policies

- [X] T026 [P] [US1] Create `crates/torvon-rules/rules/terraform-tls-policies-aws.toml` (`provider = "aws"`) with the 47 entries of R5 in [research.md](research.md) (full names with the `ELBSecurityPolicy-` prefix, source URL and read date), register it in `builtin_catalogue.rs`, and test in `loader_declaration.rs` that it holds 47 entries
- [X] T027 [P] [US1] Corpus in `corpus/terraform/tls-policy-<class>-terraform/` for the five classes of FR-008: positives for `aws_lb_listener` and `aws_alb_listener`; negatives: `HTTP`, `TCP`, `UDP`, no `protocol`, a policy of another class
- [X] T028 [US1] Extend `crates/torvon-detect/tests/it/scan_terraform.rs` (failing first) with User Story 1 scenarios 1 and 2, the default `2016-08` (three findings on the block line), an unknown policy name, an unresolved `protocol` with and without `ssl_policy`, and `QUIC`; assert that every listener finding recommends `torvon scan endpoint` (FR-011), that a default says so (FR-009) and that an unresolved one names the resource type and argument (FR-010)
- [X] T029 [US1] Implement protocol and policy lookup in `crates/torvon-detect/src/engine/terraform/listener.rs` (R4 in research.md); the finding's algorithm is the policy name from the table, never text from the file
- [X] T030 [US1] Add the listener declarations to `terraform-aws.toml` and the five `tls-policy-*-terraform` rules to `crates/torvon-rules/rules/terraform.toml`, each with a `title` and a recommendation naming `torvon scan endpoint` (FR-011); `family` is `rsa` for `tls-policy-rsa-key-transport-terraform` (class `rsa-key-exchange`) and `elliptic-curve` for `tls-policy-classical-only-terraform`, the only two with `pqc = "vulnerable"`; add the new ids to `crates/torvon-rules/tests/snapshots/previous_rules.txt` with `TORVON_BLESS=1 cargo test -p torvon-rules --test it previous_rules` and confirm the diff only adds lines; tests of T028 and the oracle pass

### 3f. Reports

- [X] T031 [US1] Write failing tests in `crates/torvon-report/tests/it/sarif.rs`, `html.rs` and `findings_json.rs`: two findings of one rule with different notes keep their own text; the SARIF rule descriptor uses the rule's recommendation without a note
- [X] T032 [US1] Group by rule id and recommendation in `crates/torvon-report/src/model/groups.rs`; collect the catalogue recommendations in `crates/torvon-report/src/model/report.rs`, as `rule_titles` is, and use them in `crates/torvon-report/src/sarif/rule_value.rs` (R7)

### 3g. Golden tree

- [X] T033 [US1] Add `corpus/trees/terraform-mixed/` (quickstart sample plus one resource per rule), golden tests in `crates/torvon-detect/tests/it/golden.rs` and `crates/torvon-scan/tests/it/report_golden.rs`, bless with `TORVON_BLESS=1` and review every line of the new files

**Checkpoint**: the commands of [quickstart.md](quickstart.md) give the expected table.

### 3h. Additions: `.tfvars` and CloudFront (run before T038 and T039)

- [X] T042 Failing tests: a private key in `*.tfvars`, in a heredoc and in one line with escaped line breaks, gives one critical finding on its line; no other rule fires on the file; `--lang java` does not read it (`crates/torvon-detect/tests/it/scan_terraform.rs`)
- [X] T043 Add `tfvars` to the Terraform language in `crates/torvon-rules/src/file_scope.rs` and `crates/torvon-detect/src/language/source_language.rs`, with positives and negatives in `corpus/terraform/hardcoded-private-key-terraform/`
- [X] T044 [P] Failing tests in `loader_declaration.rs` for `forced`: accepted with `argument`, `values` and `value`, refused when one is missing
- [X] T045 Add `forced` to `crates/torvon-rules/src/declaration.rs` and the 9 policies of R12 to `terraform-tls-policies-aws.toml`
- [X] T046 Failing tests in `scan_terraform.rs` for FR-031 to FR-033: each class, the default, the default certificate with a stronger value written, an unresolved `cloudfront_default_certificate`, a `dynamic` block, an unknown name, a distribution without TLS argument
- [X] T047 Implement `forced` and the `dynamic` block case in `crates/torvon-detect/src/engine/terraform/value.rs`
- [X] T048 Add the CloudFront declaration to `terraform-aws.toml`, list it in the five `tls-policy-*-terraform` rules, make their titles and recommendations speak of a TLS policy, add corpus cases, and re-bless `previous_rules.txt` (the changed lines are rules not yet released)
- [X] T049 Update `corpus/trees/terraform-mixed/`, the goldens, the not-measured list and `docs/`, `README.md` and `corpus/README.md`

## Phase 4: Documents and review

- [X] T034 Update the list in `crates/torvon-detect/src/scan/not_measured.rs`: name other Terraform providers, other AWS resources with a TLS setting, modules across files, `.tf.json`, `.tfvars`, plan and state files (a state file can hold private keys in clear text), `.terraform` among skipped folders, and keep certificate and keystore files as not read; re-bless goldens and confirm only this list and the searched languages changed (SC-005)
- [X] T035 [P] Update `docs/reference/limits.mdx`, `docs/reference/detectors-and-rules.mdx`, `docs/reference/cbom-format.mdx`, `docs/cli/commands.mdx`, `docs/cli/flags-and-exit-codes.mdx`, `docs/guides/github-action.mdx` (excluded folders), and `specs/001-mintlify-docs/contracts/fact-sources.md`; run `scripts/check-docs.sh`
- [X] T036 [P] Update `README.md`, `corpus/README.md` (what the Terraform rules do not measure) and the detector list in `CLAUDE.md` and `.specify/memory/constitution.md` (version 1.3.0, with the date and why)
- [X] T038 SC-008: repeat the runs of T001 on the same two inputs, never on the current `corpus/trees`; over 5% on the large input is a defect
- [X] T039 Run `scripts/check.sh`, then the `security-reviewer`, `architecture-reviewer`, `rules-reviewer` and `claim-checker` reviews, and fix what they find

## Dependencies

- Phase 1, then Phase 2, then Phase 3, then Phase 4.
- Inside Phase 3: 3a needs only Phase 2. 3b, then 3c, then 3d and 3e. 3f needs T020. The safety tests in 3c are written before evaluation and pass after 3e.
- T034 changes goldens, so it follows T033.

## Parallel work

- Corpus: T009, T021, T022, T023, T027.
- T012 with T013. T026 with T027. T017 with T018. T035 with T036.

## Implementation strategy

1. **First checkpoint**: T001 to T010. A committed key in a `.tf` file is reported.
2. **Second**: through T025. Keys and certificates.
3. **Third**: through T030. Listeners, the reason for the story.
4. **Finish**: reports, safety, documents and the measured criteria. One pull request.
