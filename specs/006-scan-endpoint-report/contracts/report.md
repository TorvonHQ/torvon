# Contract: command and reports

## Command
`--summary`: `text` only, leaves out the target blocks. Without `text` in `--format`: exit 2, `--summary applies to --format text`. No other argument or exit code changes.

## text
Sections, in order: header; `Summary`; one block per target; `Findings`; `Not measured`; `Result`.

```text
Torvon Scan <version> · endpoint · <n> targets
── Summary ──
  HOST   KEY EXCHANGE   CERTIFICATE   WORST
── <host:port> ── <SEVERITY|FAILED> [· partial]
  Key exchange   negotiated, accepted, RSA transport, versions, not measured
  Certificate    key, subject, issuer, valid, sha256, chain
  Terminator     provider, note
  findings       rule ids
── Findings ──
  <SEVERITY>  <id>  <title> / hosts / why / fix
── Not measured ──
── Result ──
  <reached> reached · <failed> failed · <counts by severity>   exit <code>
```

`KEY EXCHANGE` reads `hybrid`, `pure`, `classical` or `unknown`, with ` + RSA kt` when RSA key transport is accepted. A severity or `OK` sits at column 80; `OK` only on the accepted groups, RSA transport, versions and key lines (FR-013). `Result` adds that `--strict` failed the run when it did. Lists wrap before column 90. Values are never cut.

## html
Order: header with mark and run facts; summary table and counts; findings table; one `<section id="target-N">` per target (connection, key exchange, certificate chain, terminator); not measured. CSP stays `default-src 'none'; style-src 'unsafe-inline'`.

## json
Shape unchanged. `findings` may hold more entries, most severe first.

## cbom
Shape and order unchanged. A component may carry more `torvon:finding:` entries.
