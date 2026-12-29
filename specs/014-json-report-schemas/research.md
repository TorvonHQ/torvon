# Research: Versioned JSON Reports

## 1. How a published list stays open and a tested list stays closed

**Decision**: write each known value list as `"type": "string", "examples": [...]`. The strict copy used by tests replaces `examples` with `enum`.

**Rationale**: `examples` is a standard annotation, ignored by validation. One list, one place.

**Alternatives**: `anyOf: [{enum}, {type: string}]` (noisier, confuses code generators); prose in `description` (the test would have to parse text); a second strict schema file (two files drift).

## 2. How fields stay open and stay checked

**Decision**: remove `additionalProperties: false` from the published schemas. The strict copy adds it to every object that has `properties` and no `additionalProperties`.

**Rationale**: maps keyed by data (`by_language`, `groups`, `versions`) have no `properties` or already say what their values are, so they stay open.

## 3. What `tool` is in the endpoint report

**Decision**: the line of `version_line::tool_line(rule count)`, the same count `--version` prints: `torvon <version> (<revision>) cyclonedx-1.6 rules-<n>`. `torvon-scan` builds it and passes it in `RunFacts`; `tool_version` stays for the text and HTML reports.

**Rationale**: "same text as the repo JSON" means identical for the same build.

**Alternatives**: counting endpoint rules (a different text); building the line in `torvon-report` (it does not know the revision).

## 4. Which endpoint values get a list

**Decision**: lists only for values fixed by the code: `status`, `severity`, acceptance answers (`rsaKeyTransport`, `versions` values), `validation.result`, `terminator.kind`. Group names, TLS version names, rule ids, class names and certificate algorithm names are plain strings. The exact values are read from the code when the schema is written.

## 5. Identical copies on Windows

**Decision**: `.gitattributes` sets `text eol=lf` for `crates/torvon-report/schemas/*-v1.schema.json` and `docs/schemas/**`; `check-docs.sh` compares with `cmp`.

**Rationale**: same approach as `crates/torvon-cbom/schemas/**`.

## 6. Whether `$schema` is required

**Decision**: optional in the findings schema, required in the endpoint schema.

**Rationale**: findings reports of schema 1 written before the field existed stay valid, as a new field keeps the number. The endpoint report had no number before, so every report of endpoint schema 1 has the field.

## 7. Open points

- Mintlify serving `.json` files at `/schemas/...` can only be confirmed after a deploy.
- The documentation page says which versions lack these fields.
