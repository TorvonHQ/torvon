---
name: add-rule
description: Add or change a Torvon Scan detection rule, with its corpus examples and the tests that go with it. Use when asked to detect a new cryptographic API, anti-pattern or library, or to fix a false positive or false negative.
---

# Add a detection rule

Rules are data. They live in `crates/torvon-rules/rules/<language>.toml` (`java`, `go`, `csharp`, `ts`, `js`; `csharp-config.toml` for configuration files; `libraries-*.toml` for known libraries in manifests). Read `crates/torvon-rules/rules/README.md` and `corpus/README.md` first. Precision comes before recall: a rule reports only what its match proves.

## Steps

1. **Write the examples first.** Under `corpus/<language>/<rule-id>/` add `positive-01.<ext>` (code the rule must flag) and `negative-01.<ext>` (a near miss it must not flag, never an empty file). Two or more of each is better. Numbers have two digits. Invent every key, password and certificate value; use an obvious placeholder.
2. **Write the rule** in the language file: `[[rule]]` with `id` (ending in the language, for example `...-java`), `language`, `pqc`, `severity` or `anti_pattern`, `asset`, `recommendation`, the `positive` and `negative` example paths, and a `[rule.pattern]` query. A rule that can find a secret sets `redact = true`. A `vulnerable` rule also states `family`.
3. **Keep twins in step.** A `ts` rule and its `js` twin carry the same query text. Change both. `crates/torvon-detect/tests/it/ts_js_twins.rs` checks it.
4. **Severity.** The severity of an anti-pattern is held by `crates/torvon-detect/tests/it/catalogue_parity.rs`. Update it when you add an anti-pattern.
5. **New rule file only:** add one line for it in `crates/torvon-rules/src/builtin_catalogue.rs`.
6. **Run the tests, one crate at a time** (the full suite is slow in debug builds):
   - `cargo test -p torvon-rules`
   - `cargo test -p torvon-detect --test it oracle::` (every rule runs over its own examples)
   - `cargo test -p torvon-detect --test it -- catalogue_parity:: ts_js_twins:: attribution::`
7. **Goldens.** If a golden changes, find out why before blessing: `TORVON_BLESS=1 cargo test -p torvon-detect --test it golden::` (and `-p torvon-scan --test it report_golden::`). Read the diff by hand.
8. **Blind spots.** If the rule leaves a known case unseen, add it to the list in `corpus/README.md`.
9. **Attribution.** If anything came from another catalogue, list it in `corpus/ATTRIBUTION.md` and name it in the rule's `references`.
10. Run `scripts/check.sh --fast`, then the `rules-reviewer` agent, then commit as `feat(rules): ...` or `fix(rules): ...` (rule data a user can see).

## Do not

- Match on a comment, a string that is not an API use, or a name any user type could share.
- State a law, deadline, fine or standards-body requirement in a `recommendation`. Say what the code does and what to change.
- Put real key or certificate material in an example or a message.
