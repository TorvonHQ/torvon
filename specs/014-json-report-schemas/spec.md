# Feature Specification: Versioned JSON Reports

**Feature Branch**: `bugfix/014-json-report-schemas`

**Created**: 2026-12-29

**Status**: Draft

**Input**: User description: "Version the JSON reports of Torvon Scan: fix the findings schema, validate the real output against it, version the endpoint JSON, point each report to its schema, publish the schemas with the docs, accept unknown fields, and document when the number changes."

## Clarifications

### Session 2026-12-29

- Q: Should the published schemas accept new values, such as a language that does not exist yet? → A: Yes. The published schemas accept any text in value lists and name the known values as annotations; the strict test check keeps the lists closed.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A real findings report passes its own schema (Priority: P1)

A consumer validates `torvon.findings.json` against the published findings schema before loading it. Today a real report is rejected, because the schema does not know `terraform`.

**Why this priority**: It is a defect. A consumer that validates cannot use the report at all.

**Independent Test**: Validate every findings reference output of the corpus against the findings schema; none is rejected.

**Acceptance Scenarios**:

1. **Given** a repository with Terraform files, **When** the report is validated against the findings schema, **Then** it passes.
2. **Given** a future change that makes a reference output differ from the schema, **When** the tests run, **Then** they fail and name the file and the mismatch.

---

### User Story 2 - The endpoint report is a versioned contract (Priority: P2)

A consumer of the endpoint JSON reads which format number and which tool produced it, and validates it against a schema of its own.

**Why this priority**: The endpoint report has no number and no schema, so a consumer cannot tell a breaking change from an addition.

**Independent Test**: Produce an endpoint report; it carries the number, the tool line and the schema address, and passes the endpoint schema.

**Acceptance Scenarios**:

1. **Given** an endpoint scan, **When** the JSON report is written, **Then** the top level has `"schema": 1`, `"tool"` with the same text as the repository report, and `"$schema"`, and every field that existed before has the same name and value.
2. **Given** a target that was not reached, **When** the report is validated, **Then** it passes.
3. **Given** a group name, TLS version or rule id that the tool did not have when the schema was written, **When** the report is validated, **Then** it passes.

---

### User Story 3 - A consumer finds the schema and relies on the rule (Priority: P3)

A consumer follows the address in the report to the schema, and reads in the public documentation what may change without a new number.

**Why this priority**: It depends on the two stories above and turns the schemas into something a third party can rely on.

**Independent Test**: The documentation site serves each schema at the address the report carries, and one page states the versioning rule.

**Acceptance Scenarios**:

1. **Given** either report, **When** the consumer opens its `"$schema"` address after the docs are deployed, **Then** they get the schema whose `"$id"` is that address.
2. **Given** a report from a newer tool with an extra field, **When** it is validated against the published schema, **Then** it passes.
3. **Given** a contributor changes a schema and not its published copy, **When** the docs check runs, **Then** it fails and names the file.
4. **Given** a contributor adds a report field or a new listed value and does not add it to the schema, **When** the tests run, **Then** they fail.
5. **Given** a report from a newer tool with a new value, such as a new language, **When** it is validated against the published schema, **Then** it passes.

### Edge Cases

- A scan with no finding, no library and no file read produces a report that passes its schema.
- A run where every target fails (null address, null negotiated group, empty groups and versions) passes the endpoint schema.
- Terminator shapes differ (identified provider or unknown); both pass.
- The strict check in the tests must not reject keys that are data and not fields, such as language names, group names and TLS versions.
- A machine without network access runs the scan and the tests; nothing fetches a schema address.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The findings schema MUST accept `terraform` wherever it lists languages. The findings number stays 1.
- **FR-002**: The tests MUST validate every findings reference output of the corpus against the findings schema, and MUST fail if there is none to validate.
- **FR-003**: The endpoint JSON MUST add `schema` (1) and `tool` (same text as the repository JSON) at the top level. No existing field is renamed, removed or changes meaning.
- **FR-004**: There MUST be an endpoint schema with its own number, independent of the findings number. It MUST NOT restrict group names, TLS versions or rule ids to a closed list.
- **FR-005**: The tests MUST validate every endpoint JSON reference output against the endpoint schema.
- **FR-006**: Both reports MUST carry `$schema` at the top level, and each schema MUST declare the same address as `$id`:
  - `https://docs.torvon.io/schemas/findings/v1.json`
  - `https://docs.torvon.io/schemas/endpoint/v1.json`
- **FR-007**: No command and no test fetches those addresses.
- **FR-008**: Each schema MUST be published with the documentation at the path of its address, as an exact copy of the source schema, and the docs check MUST fail when a copy differs or is missing.
- **FR-009**: The published schemas MUST NOT reject a field or a listed value they do not know: a value list accepts any value of the same type and names the known values as annotations. The tests MUST still reject a field or a listed value that the schema does not describe. The `schema` number itself stays fixed.
- **FR-010**: The public documentation MUST state: the number changes when a field is removed or changes meaning; new fields and new values keep it; consumers must ignore what they do not know.
- **FR-011**: The same input MUST give the same report, byte for byte. No finding id, repository or commit data, or timestamp is added.

### Key Entities

- **Findings report**: the JSON result of a repository scan; has a format number, a tool line and a schema address.
- **Endpoint report**: the JSON result of an endpoint scan; same three top-level fields, numbered on its own.
- **Schema**: the description of one report format at one number; kept with the source and published with the docs.
- **Reference output**: a committed example report that the tests compare against.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the reference JSON reports, findings and endpoint, pass their schema.
- **SC-002**: Updated reference outputs differ from the previous ones only by the new top-level fields.
- **SC-003**: A report with one added unknown field, or one unknown listed value, passes the published schema and fails the strict test check.
- **SC-004**: A one-character difference between a schema and its published copy makes the docs check fail.
- **SC-005**: The project quality gate passes, with no new dependency.

## Out of Scope

Finding ids, repository or commit data, and timestamps.

## Assumptions

- "Same text as the repository JSON" means the same `tool` line for the same tool version.
- If validating the reference outputs shows a mismatch other than `terraform`, it is fixed in the schema, not by changing the report.
- Adding top-level fields is an addition, not a breaking change.
- The documentation host serves the copied `.json` files at those paths. This can only be confirmed after a deploy.
