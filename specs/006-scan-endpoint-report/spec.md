# Feature Specification: Endpoint findings and structured text and HTML reports

**Feature Branch**: `feature/006-scan-endpoint-report`

**Created**: 2026-12-19

**Status**: Draft

**Input**: User description: "`torvon scan endpoint` reports every `kx-` finding that applies to a target, not only the most severe one. Today an accepted TLS 1.0 or 1.1 disappears when RSA key transport is also accepted. This changes FR-010 of spec 005. The text output gets a structured layout: a summary, one block per target with the same groups, guidance once per rule, what was not measured and a result line. The HTML report gets the same structure, with a summary table, a section per target and the certificate chain as a table. Out of scope: any change to `--strict`, and writing the names of a certificate."

## Clarifications

### Session 2026-12-19

- Q: Do the fix sentences stay as they are, or get shorter wording? → A: They stay as they are, the same in every format.
- Q: With many targets, does the text report show the full block of each one? → A: Yes. A new `--summary` flag leaves the blocks out.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See every problem of an endpoint in one run (Priority: P1)

A person scans a server that accepts both RSA key transport and TLS 1.0. Today the result names only RSA key transport. They disable it, scan again, and only then learn about TLS 1.0. They need both in the first run.

**Why this priority**: A finding that is measured and not reported reads as absent, so the endpoint looks better than it is.

**Independent Test**: Scan a local test server that accepts RSA key transport and TLS 1.0, and check that both findings appear.

**Acceptance Scenarios**:

1. **Given** a server that accepts RSA key transport and TLS 1.0 or 1.1, **When** it is scanned, **Then** the result has `kx-rsa-key-transport` and `kx-legacy-protocol`.
2. **Given** a server that accepts no ML-KEM group and accepts TLS 1.0 or 1.1, **When** it is scanned, **Then** the result has `kx-classical-only` and `kx-legacy-protocol`.
3. **Given** a server that accepts a hybrid ML-KEM group and RSA key transport, **When** it is scanned, **Then** the result has `kx-rsa-key-transport` and `kx-hybrid-mlkem`.
4. **Given** a server for which only one condition holds, **When** it is scanned, **Then** the result has the same single finding as before.

---

### User Story 2 - Read the same findings in every format (Priority: P2)

A team reads the text output in a terminal and stores the CBOM from the pipeline. Both must list the same findings for a target, in the same order.

**Why this priority**: Formats that disagree make the result hard to trust, but the main gain is User Story 1.

**Independent Test**: Scan one test server with several findings in each format and compare the rule ids and their order.

**Acceptance Scenarios**:

1. **Given** a target with three key exchange findings, **When** it is written as `cbom`, `json`, `text` and `html`, **Then** each format lists the three, and `json`, `text` and `html` list the most severe first.
2. **Given** `--fail-on` at any level, **When** a target is scanned before and after this change, **Then** the exit code is the same.

---

### User Story 3 - Find the worst endpoint and compare hosts in the text report (Priority: P2)

A person scans several endpoints and reads the text output. They want to see first which host is worst, then compare hosts line by line, and read each fix once.

**Why this priority**: Makes the findings usable when there is more than one target. It depends on User Story 1 to show all of them.

**Independent Test**: Render a fixed set of results with several targets and compare the text with a golden file.

**Acceptance Scenarios**:

1. **Given** several targets, **When** the text report is read, **Then** it starts with one summary line per target, the worst first.
2. **Given** any measured target, **When** its block is read, **Then** it has the groups Key exchange, Certificate and Terminator, with the same labels in the same order as the other blocks.
3. **Given** a rule that applies to several targets, **When** the report is read, **Then** its explanation and fix appear once, with the targets it applies to.
4. **Given** a target that could not be measured, **When** the report is read, **Then** it appears in the summary and in its own block as failed, with the reason, and says that nothing was measured.
5. **Given** `--summary`, **When** several targets are scanned, **Then** the report has the summary and the findings, and no target block.
6. **Given** output that is not a terminal, `--no-color` or `NO_COLOR`, **When** the text is written, **Then** it holds no color codes and says the same.

---

### User Story 4 - Share a report that can be read in a browser (Priority: P3)

A person writes the HTML report and sends it to whoever runs the servers. That reader finds the worst endpoint, follows a link to it, sees what was measured and what to change, and can print the page.

**Why this priority**: The same information as the text report, for a reader who did not run the scan. It reuses what User Stories 1 and 3 define.

**Independent Test**: Render a fixed set of results, compare the page with a golden file and open it in a browser in light mode, dark mode and print preview.

**Acceptance Scenarios**:

1. **Given** several targets, **When** the page is opened, **Then** a summary table lists them worst first, and each name links to its section.
2. **Given** a certificate chain, **When** its section is read, **Then** each certificate the server sent is a row of a table, leaf first, with its whole SHA-256 fingerprint.
3. **Given** a rule that applies, **When** the findings table is read, **Then** it has the severity, title, rule id, affected targets, explanation, references and fix.
4. **Given** the page opened with no network, **When** it is read, **Then** nothing is missing: it has no script and loads nothing.

---

### Edge Cases

- The group answers cannot decide between hybrid, pure and classical only: no group finding is reported, and the findings for RSA key transport and old TLS versions are still reported.
- A TLS version was not measured: it produces no `kx-legacy-protocol` finding and is listed as not measured.
- RSA key transport was not measured: it produces no finding and is listed as not measured.
- A target that was not measured at all (any status other than `ok`): no finding.
- A server with `kx-large-client-hello`: it keeps that finding beside the others, placed by its severity.
- Two findings of the same severity: their order is the order of the taxonomy, the same in every run.
- Some checks of a measured target did not finish: each is shown as not measured with its reason, never as "no" or "OK", and the target is marked `partial` in the text.
- The provider was not identified: the block says so, and that the origin may not have been measured (FR-016a of spec 005).
- The server asked for a client certificate, or sent no certificate: the block says what was observed and nothing more.
- A host name or a list too long for the line: the list wraps and the name is written whole.
- A single target: the same layout, with a summary of one line.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A measured target MUST get one finding for each of these conditions that holds: RSA key transport accepted (`kx-rsa-key-transport`); no ML-KEM group accepted (`kx-classical-only`); TLS 1.0 or TLS 1.1 accepted (`kx-legacy-protocol`); a hybrid ML-KEM group accepted (`kx-hybrid-mlkem`); a pure ML-KEM group accepted and no hybrid group (`kx-pure-mlkem`); an ML-KEM group accepted and the browser offer completed with a classical group (`kx-mlkem-not-negotiated`, FR-016 of spec 013).
- **FR-002**: `kx-classical-only`, `kx-hybrid-mlkem` and `kx-pure-mlkem` MUST remain exclusive of one another: a target gets at most one of them.
- **FR-003**: One condition MUST NOT hide another. A finding for one condition is reported whatever the others are.
- **FR-004**: A condition that was not measured MUST NOT produce a finding.
- **FR-005**: The findings of a target MUST be ordered by severity, the most severe first, and by the order of the taxonomy between equal severities, in `json`, `text` and `html`. `cbom` keeps its own fixed order, by place and rule id.
- **FR-006**: Every output format MUST list the same findings of a target. `text` and `html` MUST use the same words for the same answer: a group or version that the server did not accept reads "not accepted", never "refused", which is already a target status, and a group offer that was reset or timed out reads "no answer". `json` and `cbom` keep their codes.
- **FR-007**: Severities, rule ids, fix sentences, exit codes, the existing flags and the names of CBOM properties MUST NOT change.
- **FR-008**: The user documentation and FR-010 of spec 005 MUST describe the new behavior and no longer say that a target gets only the most severe finding.

**Text report**

These apply to `text`. The layout of `json` and `cbom` does not change.

- **FR-009**: The report MUST have, in this order: a header with the tool version and the number of targets; a summary; one block per target; the findings by rule; what was not measured; the result.
- **FR-010**: The header MUST NOT carry a date or a time.
- **FR-011**: The summary MUST have one line per target, with the kind of key exchange, the leaf key and the worst severity, ordered from worst to best and then by target, with failed targets last. A failed target MUST read `FAILED`. The blocks MUST follow the same order.
- **FR-012**: A block of a measured target MUST show, in this order: the negotiated group, the accepted groups, RSA key transport and the accepted versions; the leaf key and signature algorithm, subject, issuer name, validity, the whole SHA-256 fingerprint, the chain verdict and the number of certificates, the `ca key` line (FR-012 of spec 013); the provider and its evidence; the rule ids of its findings.
- **FR-013**: A fact that supports a finding MUST carry its severity at the right of the line. `OK` MAY appear only on four lines: accepted groups, RSA key transport, accepted versions and leaf key; and only when everything the line states was measured and supports no finding above informational. A leaf key of an algorithm that gets no finding carries no marker. The `ca key` line carries the severity of a P-256 finding (spec 013). The `negotiated`, `signature` and `chain` lines carry the severity of their findings (FR-013 of spec 013). The chain verdict, validity and every other line never read `OK`.
- **FR-014**: Each rule that applies MUST appear once, most severe first, with its severity, id, title, affected targets, one sentence on why it matters and its fix. The fix is the sentence written in `json` and `cbom`.
- **FR-015**: Each unmeasured item MUST appear once, naming its targets when it does not apply to all. A group that got no answer or was not measured on a target is one of these items, so it is read even without the target blocks.
- **FR-016**: The result MUST count reached and failed targets and findings by severity, and state the exit code and the `--fail-on` level in effect. When `--strict` made the exit code 1, the line MUST say so.
- **FR-017**: Color MUST be used only when the output is a terminal and neither `--no-color` nor `NO_COLOR` is set. No meaning MAY depend on color alone.
- **FR-018**: No value MAY be cut short. Text that comes from the server MUST be cleaned of control characters as it is today.
- **FR-019**: Titles and explanations MUST NOT state regulatory requirements, deadlines, fines or quantum timelines, nor what other products offer.
- **FR-020**: The certificates above the leaf are no longer listed in `text`; `json`, `cbom` and `html` MUST keep listing them.
- **FR-021**: `-v` keeps its meaning: the stages of the scan on stderr.
- **FR-031**: Without `--summary`, the report MUST show the block of every target, whatever their number. With `--summary`, it MUST show the header, the summary, the findings by rule, what was not measured and the result, and no target block. A target that failed or is `partial` MUST still read so in its summary line.
- **FR-032**: `--summary` changes only `text`. Given without `text` among the formats, it MUST be a usage error (exit 2). It MUST NOT change the findings or the exit code of a scan.

**HTML report**

- **FR-022**: The page MUST have, in this order: a header, with the Torvon mark already published in the documentation; a summary table with the findings counted by severity; the findings by rule; one section per target; what was not measured.
- **FR-023**: The header MUST state when the scan ran, the tool version, the number of targets, reached and failed, the exit code and the `--fail-on` level. The date and time count as run metadata.
- **FR-024**: The summary table MUST show per target: worst severity, negotiated group, RSA key transport, TLS 1.0 and 1.1, leaf key and provider, ordered as in FR-011.
- **FR-025**: The findings table MUST show what FR-014 requires, plus links to the public documents that support each explanation. The links MUST come from data built into the tool, never from the server.
- **FR-026**: A section of a measured target MUST show: the address probed, the addresses not probed and the server name sent; the groups separated into hybrid, pure ML-KEM and classical, the protocol versions and RSA key transport; the certificate chain as a table with subject, issuer, key, signature algorithm, validity and whole SHA-256 fingerprint; the provider and its evidence, with how to reach the origin when it was not measured.
- **FR-027**: The names listed in a certificate (subject alternative names) MUST NOT be written.
- **FR-028**: Failed targets, checks that did not finish, an unidentified provider and a requested client certificate MUST appear as in the text report.
- **FR-029**: The page MUST be one self-contained file with no script and nothing fetched. Every value from a server MUST be escaped, and section anchors MUST NOT be built from host names.
- **FR-030**: The page MUST be readable in light mode, dark mode and print. Severity MUST be written as a word, not shown by color alone.

### Key Entities

- **Key exchange finding**: One condition of a target, with its rule id, severity and fix. A target has zero or more.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For every test server, 100% of the conditions that hold appear as findings, and none that does not hold.
- **SC-002**: The exit code is unchanged for every test server at every `--fail-on` level.
- **SC-003**: A person learns of RSA key transport and of old TLS versions from one scan instead of two.
- **SC-004**: 100% of CBOMs from `scan endpoint` still validate with `torvon validate`.
- **SC-005**: In a report of several targets, the worst target is on the first summary line.
- **SC-006**: Each fix sentence appears exactly once in a text report, whatever the number of targets.
- **SC-009**: With `--summary`, the number of lines does not grow by a block for each target added.
- **SC-007**: Two runs against servers in the same state give byte-identical text, and HTML that differs only in the date and time.
- **SC-008**: From the top of the HTML page, the section of the worst target is one click away.

## Assumptions

- The measurements already collected are enough; no new connection to the target is made.
- The change is a fix and not a breaking change: the shape of each output stays, and a target may now list more findings.
- A CBOM of a server with several conditions will differ from one written by an earlier version. The release notes say so through the entry of the changelog.
- The text output is meant for people and is not part of the public contract; programs read `cbom` or `json`.
- The findings fix and the layout are delivered in one pull request.
- Lines of text aim at 90 columns.
- Examples, test fixtures and documentation use reserved names and addresses (`example.com`, 192.0.2.0/24), never real hosts.
- The meaning of `--strict` does not change.
- `--summary` is an added flag: it is announced as a feature, and breaks no existing use.
