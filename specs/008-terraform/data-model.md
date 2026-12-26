# Data model: Terraform scanning

## Data embedded in the binary (`torvon-rules`)

### Declaration

One argument the scan reads.

| Field | Meaning | Rule |
|---|---|---|
| `id` | name used by rules | unique |
| `provider` | Terraform provider, such as `aws` or `tls` | required |
| `resources` | resource types, aliases included | at least one |
| `block` | nested block that holds the argument | optional |
| `argument` | argument name | required |
| `default` | value when the argument is absent | optional, only a documented one |
| `source`, `read` | page of the default and the date | required with `default` |
| `quiet` | value patterns that give no finding | optional |
| `when_present` | the default applies only if this sibling is set | optional |
| `when_value` | the argument is read only if this sibling has one of these values, or is unresolved | optional |

Added for FR-032 and FR-033:

- `forced`: optional, `{ argument, values, value }`. When the argument, read in the same block,
  is one of `values`, the value is `value`, whatever is written; the finding says that another
  argument fixes it.
- A declaration with `block` whose resource has a `dynamic` block of that name is unresolved.

### Declaration rule

A rule with `kind = "declaration"`. It has the fields of any rule, and:

- one of: `mapping` entries, a `policy` class with `declarations`, or `on = "unresolved"`,
  which takes no list and applies to every declaration.
- a mapping: `declarations` (ids, all of one provider), `value` entries and, optionally,
  `usage`. Each provider has its own mappings, because value and usage names differ.
- a value entry: `match` (whole value), `algorithm`, size (from a named group or a sibling
  argument with its default), and per usage: algorithm name, primitive, track, status.
- `usage`: the sibling argument that decides track and status, with its default.

### TLS policy

| Field | Values |
|---|---|
| `provider` | the provider of the declarations that look it up |
| `name` | full policy name, unique within its provider |
| `min_version` | `1.0`, `1.1`, `1.2`, `1.3` |
| `rsa_key_exchange` | boolean |
| `mlkem` | `none`, `hybrid`, `pure` |

The table has one `source` and `read` date per source page.

## Values built during a scan (`torvon-detect`)

### Resource

Type, block line, attributes and nested blocks. Built per file, dropped with it. `locals`
with a literal value are kept by name; a name defined twice is unresolved.

### Resolved value

```text
Literal(text, line)   written in the file, or a literal local of the same file
Default(text)         argument absent, documented default; line of the resource block
Unresolved(line)      anything else
Absent                no argument and no default
```

An absent argument whose `when_value` sibling is unresolved is `Unresolved`, not `Default`:
the default may not apply.

`null` counts as an absent argument. The text of a value never leaves the evaluator: what is
reported comes from the matching data entry, plus a key size that passes the existing number
guard.

### Finding

The existing `RawFinding`, plus an optional note taken from embedded data (resource type and
argument, or "may be a default"). The assembly appends the note to the rule's recommendation.
The note is part of the sort and repeat key, so two unresolved arguments on one line stay two.

## Evaluation per resource

1. For each declaration of the resource type, resolve the value. `when_value` or
   `when_present` not met: skip.
2. `Absent`: nothing.
3. `Unresolved`: the `on = "unresolved"` rule.
4. A value that matches rules: one finding per matching rule.
5. A value that matches `quiet`: nothing.
6. Any other value: the `on = "unresolved"` rule.
