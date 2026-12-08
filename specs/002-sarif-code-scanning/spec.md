# Feature Specification: SARIF output ready for GitHub code scanning

**Feature Branch**: `feature/002-sarif-code-scanning`

**Created**: 2026-12-07

**Status**: Draft

**Input**: Make `torvon.sarif` work with code scanning: severity labels, short rule titles, and inventory entries left out unless a flag asks for them.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Triage findings by severity (Priority: P1)

A security engineer uploads `torvon.sarif` with GitHub's standard upload step and sees alerts sorted and labelled by severity, like those of other scanners.

**Why this priority**: Without a severity label every alert reads as Error, Warning or Note, and triage does not work.

**Independent Test**: A public test repository scans its root, uploads the file unchanged, and the alerts show Critical, High, Medium or Low.

**Acceptance Scenarios**:

1. **Given** a finding with severity critical, high, medium or low, **When** it is shown as an alert, **Then** its label is Critical, High, Medium or Low respectively.
2. **Given** alerts from a scan, **When** the user filters by the tag `pqc-vulnerable`, **Then** only the quantum-vulnerable findings remain.
3. **Given** an alert, **When** the user opens it, **Then** the tool shows as `torvon` with its version and an information address.

---

### User Story 2 - Read the alert list (Priority: P1)

A developer scans the alert list and understands each entry from its title, without opening it.

**Why this priority**: Today the title is the whole recommendation, cut off in the list.

**Independent Test**: With default settings, every alert in the test repository has a short title; opening it shows the full recommendation.

**Acceptance Scenarios**:

1. **Given** default settings and an alert, **When** it is listed, **Then** its title is the short title of its rule.
2. **Given** an alert, **When** it is opened, **Then** the full recommendation and the message with the algorithm are shown.

---

### User Story 3 - Findings become alerts, inventory on request (Priority: P1)

A developer who uses only the command line, with no extra filtering step, gets alerts for findings and none for inventory entries, and can ask for the inventory with a flag.

**Why this priority**: Every result becomes an alert, so inventory entries bury the findings.

**Independent Test**: With default settings, a repository that has only inventory entries and declared libraries uploads a file with 0 alerts, while its CBOM still lists them.

**Acceptance Scenarios**:

1. **Given** default settings and a scan with informational entries and declared libraries, **When** the SARIF is written, **Then** it contains none of them and no rule that only they use.
2. **Given** the same scan, **When** the CBOM, JSON and HTML are written, **Then** they are unchanged.
3. **Given** default settings and a complete scan whose only omissions from the SARIF are informational, **When** the SARIF is written, **Then** the run is not marked as partial.
4. **Given** `--sarif-inventory`, **When** the SARIF is written, **Then** it also lists the informational findings and declared libraries, as `note` results with no security severity.

---

### Edge Cases

- With default settings, a scan with only informational entries: the SARIF is valid and has no results and no rules.
- A rule whose findings have different severities: it shows the highest one.
- A finding with no known line: it points to line 1.
- Post-quantum and hybrid uses are informational today, so they appear in the SARIF only with `--sarif-inventory`; they are always in the CBOM, JSON and HTML.
- `--fail-on` set to informational: the exit code is as today, whether or not the SARIF lists those entries.
- `--sarif-inventory` without the `sarif` format: accepted, with no effect.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each rule in the SARIF with a result above informational MUST carry a numeric security severity inside the code scanning range of its label: critical, high, medium or low. A rule takes the highest severity among its results.
- **FR-002**: Every rule in the SARIF MUST carry the tag `security`, and `pqc-vulnerable` when its findings are quantum-vulnerable.
- **FR-003**: Each rule that can report above informational MUST have a short title, written as rule data, true of everything the rule matches. The title is shown as the alert title; the recommendation stays as the full description and help.
- **FR-004**: A rule that can report above informational and has no title MUST fail the build.
- **FR-005**: The tool component MUST state its semantic version and an information address.
- **FR-006**: By default the SARIF MUST NOT list informational findings, declared libraries, or rules that only they use.
- **FR-007**: The flag `--sarif-inventory`, off by default, MUST put them back. Inventory results carry no security severity, and their rules need no title.
- **FR-008**: Leaving inventory entries out MUST NOT count as findings left out and MUST NOT mark the run as partial.
- **FR-009**: Every result MUST have a file and a start line; one with no known line MUST point to line 1.
- **FR-010**: The SARIF MUST be valid against the official SARIF 2.1.0 schema.
- **FR-011**: The CBOM, JSON and HTML outputs, the `torvon:` properties, exit codes, command names and existing flags MUST NOT change. The only new flag is `--sarif-inventory`.
- **FR-012**: No title or other SARIF text MAY contain key, certificate or secret material, or state regulatory requirements, deadlines, fines or quantum timelines.
- **FR-013**: The docs site MUST say what the SARIF contains, what it leaves out, and that for correct alert paths the repository root is the folder to scan.

### Key Entities

- **Rule descriptor**: A rule as code scanning sees it: ID, title, description, help, security severity, tags.
- **Result**: One finding at a file and line, tied to one rule.
- **Inventory entry**: A recognized use or declared library of informational severity; kept in the other outputs, in the SARIF only on request.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the alerts in the test repository show the severity label that matches the finding.
- **SC-002**: 100% of the alerts above informational show a title of at most 80 characters.
- **SC-003**: 0 informational entries become alerts with default settings; with `--sarif-inventory`, 100% of them are listed (within the result limit).
- **SC-004**: 100% of the golden SARIF files validate against the official schema, and the test upload has 0 warnings.
- **SC-005**: 0 differences in the golden CBOM, JSON and HTML files.

## Out of Scope

- Long help with fix examples and a link per rule.
- Alert paths when a sub-folder is scanned.
- Upload categories, fingerprints and columns.

## Assumptions

- The upload uses GitHub's standard upload step, which computes the fingerprints that are missing.
- Today 134 of the 182 detection rules have a severity above informational and need a title.
- The information address is `https://github.com/TorvonHQ/torvon`.
- Changing which entries the SARIF lists is visible to current readers of the file and is noted in the release.
- Titles are in English, like the rest of the tool.
