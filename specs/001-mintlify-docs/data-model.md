# Data Model: Mintlify documentation site

## Page
- **Fields**: path (no extension), title, description (frontmatter, required by FR-014), group, owner of reference facts.
- **Rules**: starts at H2 (the title comes from frontmatter); appears exactly once in navigation; links use root-relative paths without `.mdx`.

## Navigation
- **Fields**: ordered groups, each an ordered list of page paths.
- **Rules**: every path has a file; every page file is listed (FR-004, SC-006).
- Groups: Get started (index, quickstart, installation), CLI (commands, flags-and-exit-codes), Reference (cbom-format, detectors-and-rules, limits), Guides (ci).

## Reference fact
- **Kinds**: flag, exit code, `torvon:` property, supported language, command.
- **Rule**: owned by one page, linked from the others. Owners: flags and exit codes -> `cli/flags-and-exit-codes`; `torvon:` properties -> `reference/cbom-format`; languages -> `reference/detectors-and-rules`; not-analyzed list -> `reference/limits`; commands -> `cli/commands`.
- **Source**: the file in `contracts/fact-sources.md`.
