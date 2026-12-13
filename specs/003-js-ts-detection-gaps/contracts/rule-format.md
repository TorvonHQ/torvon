# Contract: rule file additions

Two optional additions to `[[rule]]` in `crates/torvon-rules/rules/*.toml`. Every existing rule file stays valid without edits. `schema` stays `1`.

## `[[rule.by_algorithm]]`

Sets `track`, `status` or `primitive` for the findings whose algorithm name matches.

```toml
[[rule]]
id = "key-pair-generator-quantum-vulnerable-ts"
# … fields as today; the rule's own track, status and primitive are the defaults
primitive = "unknown"
algorithm_match = '''(rsa|rsa-pss|dsa|dh|ec|ed25519|ed448|x25519|x448)'''

[[rule.by_algorithm]]
match = 'rsa-pss|dsa|ed25519|ed448'
track = "B"
primitive = "signature"

[[rule.by_algorithm]]
match = 'x25519|x448|dh'
track = "A"
status = "collectable"
primitive = "key-agree"
```

| Key | Required | Value |
|---|---|---|
| `match` | yes | Regular expression over the whole name, letter case ignored. At most `MAX_PATTERN_CHARS`. |
| `track` | no | `"A"` or `"B"`. |
| `status` | no | `"collectable"`, `"forgeable-long-lived"`, `"forgeable-ephemeral"`. |
| `primitive` | no | Any CBOM primitive the loader accepts today. |

Semantics:

1. Entries are tried in file order; the first whose `match` matches the finding's algorithm applies.
2. A key the entry does not set keeps the rule's value. A finding no entry matches keeps all of the rule's values.
3. `match` sees the algorithm after constant resolution and the text guard, the same name `family` sees.

Loader refusals (each a `RuleProblem` naming the rule and `by_algorithm`):

| Condition | Kind |
|---|---|
| Unknown key in an entry, or `match` missing | `BadValue` / `MissingField` |
| No `track`, `status` or `primitive` in an entry | `MissingField` |
| `match` too long or does not compile | `OverLimit` / `BadPattern` |
| Rule has a fixed `algorithm` and no `@algorithm` capture | `Inconsistent` |
| Effective status without effective track, or track/status pairing wrong | `Inconsistent` |
| `track` with `pqc = "not-flagged"`; `status` with any `pqc` other than `vulnerable` | `Inconsistent` |
| `primitive` on a rule whose `asset` is not `algorithm` | `BadValue` |
| More than 32 entries | `OverLimit` |

## `imports` under `[rule.pattern]`

```toml
[rule.pattern]
kind = "query"
expression = '''…'''
context_any = ["nacl"]
imports = ["tweetnacl", "tweetnacl-ts"]
```

| Key | Value |
|---|---|
| `imports` | Non-empty list of npm package names. Only on `language = "ts"` or `"js"`. Each name passes the npm name check of the library loader. |

Semantics: the rule runs on a file only if the file imports a listed package. A file imports `p` when one of these has the source `p` or `p/<anything>`:

- `import … from "p"`, `import "p"`, `import x = require("p")`;
- `export … from "p"`;
- `require("p")`;
- `import("p")` with a string argument.

`context_any` and `context_all` still apply and still act as the cheap pre-filter; `imports` is checked after them.

### `@import_receiver` capture

A rule with `imports` may capture the root identifier of a call's receiver as `@import_receiver`. The engine drops the hit when that identifier is a local name bound by an import of a module the rule does not list (`jwt` from `import jwt from "jsonwebtoken"` in a rule for `node-forge`). An `@import_receiver` capture on a rule without `imports` is refused by `query_rule::check`. Every library rule over a generic method name (`sign`, `verify`, `encrypt`, `decrypt`, `derive`) captures it.

## Query restriction (engine check)

A query that puts a text predicate (`#eq?`, `#any-of?`, `#match?`) on a capture inside an optional or repeated node is refused by `query_rule::check` with "a predicate on the quantified capture @<name> drops the whole match". Research D-03 explains why.

## Rule-file README

`crates/torvon-rules/rules/README.md` documents both additions and the query restriction, in the style of its current sections.
