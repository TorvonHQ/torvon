# Feature Specification: Mintlify documentation site

**Feature Branch**: `001-mintlify-docs`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Montar uma pasta docs na raiz do repositório, estruturada para ser publicada no Mintlify: docs.json, páginas MDX (introdução, quickstart, instalação, uso da CLI, flags e códigos de saída, formato do CBOM e propriedades torvon:, detectores e regras, CI), seguindo as decisões fixas do CLAUDE.md."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install and run a first scan (Priority: P1)

A developer who has never used Torvon Scan opens the documentation, installs the tool, scans a repository and understands the result.

**Why this priority**: Getting from zero to a first report is the main job of the site. Without it nothing else matters.

**Independent Test**: A reader who knows nothing about the tool follows the introduction, installation and quickstart pages only, and reaches a written report without leaving the site.

**Acceptance Scenarios**:

1. **Given** a reader on the introduction page, **When** they read it, **Then** they learn what the tool does, what it does not check, and are pointed to the quickstart.
2. **Given** a reader on Linux or Windows, **When** they follow the installation page, **Then** they find the install command for their platform, the manual download with checksum verification, and how to confirm the version.
3. **Given** an installed tool, **When** they follow the quickstart, **Then** they scan a sample repository and open the report formats the page names.

---

### User Story 2 - Look up commands, flags and exit codes (Priority: P2)

A user or CI author needs the exact command, flag or exit code meaning.

**Why this priority**: The command names, flags and exit codes are the public contract, and CI use depends on them.

**Independent Test**: Each flag and exit code on the reference pages matches the output of the released tool's help screens.

**Acceptance Scenarios**:

1. **Given** a user on the CLI reference, **When** they look for a flag, **Then** they find its purpose, accepted values and default.
2. **Given** a user on the exit codes page, **When** they read it, **Then** they see 0 clean, 1 findings at or above `--fail-on`, 2 tool error.

---

### User Story 3 - Understand the CBOM and the rules (Priority: P2)

A security engineer needs to know how to read the CBOM, the `torvon:` properties, and which languages and rules are covered and which are not.

**Why this priority**: Consumers of the inventory need the contract and the stated limits to use it correctly.

**Independent Test**: Every `torvon:` property the tool emits is documented, and the page on rules lists the covered languages and the known limits.

**Acceptance Scenarios**:

1. **Given** a CBOM file, **When** the reader looks up a `torvon:` property, **Then** the CBOM page explains its meaning and values.
2. **Given** a reader on the detectors page, **When** they read it, **Then** they see the five languages, how rules are written as data, and what the rules do not measure.

---

### User Story 4 - Run the scan in CI (Priority: P3)

A team adds the scan to a pipeline and fails the build on a chosen severity.

**Why this priority**: Useful once the basics are understood.

**Independent Test**: The example pipeline on the CI page runs unchanged and its result follows the exit codes page.

**Acceptance Scenarios**:

1. **Given** a CI author on the CI page, **When** they copy the example, **Then** it installs, scans, uploads the report and fails on the severity set by `--fail-on`.

---

### User Story 5 - Publish the site (Priority: P1)

A maintainer connects the repository to Mintlify and the site builds and shows every page.

**Why this priority**: The folder has no value if the host cannot publish it.

**Independent Test**: Mintlify's validation of the folder reports no errors, and every page in the navigation opens.

**Acceptance Scenarios**:

1. **Given** the `docs` folder, **When** Mintlify's local validation and preview run, **Then** there are no configuration errors and no broken links.
2. **Given** the navigation, **When** compared with the page files, **Then** each page is reachable and no page is orphaned.

---

### Edge Cases

- A command or flag in the docs differs from the tool's real help output: the docs must be corrected, since the tool is the source of truth.
- A page example needs a key, certificate or secret: use a placeholder that is clearly not real, or none.
- A reader asks about regulation, deadlines or quantum timelines: the site states none and says nothing about them.
- A later release adds a flag or property: the page that owns it must be updated in the same change.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The repository MUST have a `docs` folder at the root that Mintlify can publish without changes.
- **FR-002**: The folder MUST contain the site configuration with name, navigation, theme and the link to the source repository.
- **FR-003**: The site MUST have pages for: introduction, quickstart, installation, CLI usage, flags and exit codes, CBOM format and `torvon:` properties, detectors and rules, and CI.
- **FR-004**: Every page in the navigation MUST exist, and every page MUST be in the navigation.
- **FR-005**: Install instructions MUST match the install scripts, the release file names and the checksum step documented in the README.
- **FR-006**: Flags, command names and exit codes MUST match the released tool exactly.
- **FR-007**: The CBOM page MUST document every `torvon:` property the tool emits, and state that the output follows CycloneDX 1.6.
- **FR-008**: The detectors page MUST list the supported languages and link to the statement of what the rules do not measure.
- **FR-009**: The site MUST state that no findings does not mean safe.
- **FR-010**: The site MUST state that the scan is read-only, offline and sends no telemetry.
- **FR-011**: The site MUST NOT state regulatory requirements, deadlines, fines or quantum timelines.
- **FR-012**: No page MAY contain key, certificate or secret material, including in sample output.
- **FR-013**: The CI page MUST give at least one complete pipeline example using `--fail-on` and the exit codes.
- **FR-014**: Each page MUST have a title and a short description.
- **FR-015**: The docs folder MUST be kept in sync with the tool: a change to a flag, exit code or `torvon:` property updates its page in the same change.

### Key Entities

- **Page**: One topic, with a title, a description and a place in the navigation.
- **Navigation**: The ordered grouping of pages shown to the reader.
- **Reference fact**: A flag, exit code, `torvon:` property or supported language, owned by exactly one page.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A new reader reaches a first report in under 10 minutes using only the site.
- **SC-002**: Mintlify's validation of the folder reports 0 errors and 0 broken links.
- **SC-003**: 100% of the flags and exit codes in the tool's help output appear on the reference pages, and none appear that the tool lacks.
- **SC-004**: 100% of the `torvon:` properties in a sample CBOM are documented.
- **SC-005**: A text search of the folder finds 0 regulatory, deadline, fine or quantum-timeline statements, and 0 key or certificate blocks.
- **SC-006**: Every navigation entry opens an existing page, and every page file is in the navigation.

## Assumptions

- Mintlify is the host and its current documentation format applies; its quickstart is the reference for structure.
- Pages are written in English, like the README, with names for pages that stay stable.
- The README remains the short entry point; the site expands it and does not replace it.
- Logo, favicon and brand colors are not defined yet; neutral defaults are used until supplied.
- The tool's own help output and the README are the sources for facts; where they disagree, the tool wins.
- Connecting the repository to a Mintlify account is done by the maintainer and is outside this feature.
- Versioned docs per release and translations are out of scope.
