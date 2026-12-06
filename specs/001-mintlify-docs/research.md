# Research: Mintlify documentation site

## R1. Minimum configuration for Mintlify
- **Decision**: `docs/docs.json` with `$schema` `https://mintlify.com/docs.json` and the four required fields `name`, `theme`, `colors.primary`, `navigation`. Theme `mint`; neutral primary color until a brand color exists.
- **Rationale**: Mintlify's quickstart lists exactly these as required. Page references in `navigation` have no extension.
- **Alternatives**: `mint.json` (legacy, converted by the CLI); a split config with `$ref` (needless for 9 pages).

## R2. Where the folder lives
- **Decision**: `docs/` at the repository root, with `docs.json` inside it; the maintainer sets the docs directory to `docs` in Mintlify's Git settings.
- **Rationale**: Mintlify supports a docs subdirectory and wants `docs.json` at the docs directory root. The exact name of the dashboard field was not shown on the page and is confirmed when connecting.
- **Alternatives**: Docs at repository root (clutters a Rust workspace).

## R3. Validation tooling
- **Decision**: Use `npx mint validate` and `npx mint broken-links` locally; Node.js 20.17 or newer, not 25. They are not run by the Rust gates.
- **Rationale**: Both are documented Mintlify CLI commands; `validate` also warns on a page whose first H1 repeats its title, so pages start at H2.
- **Alternatives**: Adding Node to `scripts/check.sh` (a toolchain the repo does not otherwise need); `check-docs.sh` therefore stays shell only and the `mint` runs are a documented manual or optional CI step.

## R4. Keeping facts in sync
- **Decision**: Sources of truth are the help snapshots in `crates/torvon-scan/tests/snapshots/`, the README, `crates/torvon-rules/rules/README.md`, `corpus/README.md` and the report golden files. `scripts/check-docs.sh` checks that every flag and possible value in the `scan repo` snapshot appears in `docs/cli/flags-and-exit-codes.mdx`.
- **Rationale**: Meets SC-003 and FR-015 without a generator. Snapshots are already reviewed by hand on every change.
- **Alternatives**: Generate pages from help output (more machinery than 9 pages justify); hand check only (drifts).

## R5. Discrepancy: Go
- **Finding**: CLAUDE.md lists Go among detectors, but the README, the `--lang` values (`java, csharp, ts, js`) and the rules folder (no Go file) show Go is not analyzed in this version.
- **Decision**: Docs state the languages the released tool accepts: Java, C#, TypeScript, JavaScript, and say Go is not analyzed. The spec's FR-006 puts the tool above other text.
- **Follow-up**: Tell the maintainer so CLAUDE.md can be corrected; not changed here.

## R6. Exit-code wording
- **Finding**: The root help lists 0, 1, 2; the README adds `--strict` to exit 1 and notes `validate` exits 2 on an invalid document.
- **Decision**: One table in `flags-and-exit-codes.mdx`, taken from the README table, with the per-command differences from the help snapshots.

## R7. `torvon:` properties
- **Finding**: Properties seen in the code include `torvon:contract-version`, `cyclonedx-version`, `files-analyzed`, `files-with-parse-errors`, `searched-languages`, `key-size`, and the indexed families `finding:N:*` (file, line, language, rule-id, severity, context, track, status, extra), `incomplete:N:*` (file, reason) and `not-measured:N`. Some matches are from tests only.
- **Decision**: The task that writes the CBOM page lists properties from a real sample CBOM produced by `torvon scan repo` on `corpus/`, not from this grep.
- **Alternatives**: Copy from tests (may include test-only keys).

## R8. Claims the site must not make
- **Decision**: `check-docs.sh` greps a short forbidden list (regulation names, "deadline", "fine", "years until", "Q-Day" and similar), then the `claim-checker` agent reviews the pages. Quantum-vulnerable marks are described as what a rule matched, with the README's wording.
- **Rationale**: CLAUDE.md fixed decision and constitution VI.
