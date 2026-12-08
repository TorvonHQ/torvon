# Data model

## Rule (`torvon-rules`)
| Field | Type | Rule |
|---|---|---|
| `title` | optional text | 1 to 80 characters; required by test when the rule can report above `info`; true of all it matches |

## Report (`torvon-report`)
| Field | Type | Meaning |
|---|---|---|
| `rule_titles` | rule id to title | taken from the rule set of the scan |
| `above_informational_left_out` | count | findings above informational beyond the model limit |

The findings JSON and HTML do not read either field.

## SARIF reporter
| Field | Type | Meaning |
|---|---|---|
| `include_inventory` | boolean, default false | set by `--sarif-inventory` |

## SARIF mapping
| Severity | level | security-severity | Listed |
|---|---|---|---|
| critical | error | "9.5" | yes |
| high | error | "8.0" | yes |
| medium | warning | "5.5" | yes |
| low | note | "2.0" | yes |
| informational | note | none | only with `--sarif-inventory` |
