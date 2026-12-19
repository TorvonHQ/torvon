# Contract: command line

## `torvon scan endpoint [TARGET]... [OPTIONS]`

At least one of `TARGET` or `--targets` is required, otherwise exit 2.

| Option | Default | Meaning |
|---|---|---|
| `TARGET...` | | host, `host:port`, `[v6]`, `[v6]:port`, `https://host[:port][/path]` |
| `--targets FILE` | | one target per line; blank lines and `#` comments ignored; `sni=NAME` may follow a target; an invalid line is reported with its line number |
| `--sni NAME` | | server name for a single target; usage error (exit 2) with more than one target |
| `--format cbom\|json\|text\|html` | `cbom` | repeat or comma-separate as in `scan repo`. `html` is Phase 2. `sarif` is refused: exit 2, "SARIF describes source files" |
| `--out DIR` | | directory for output files, created if missing, as in `scan repo` |
| `--fail-on LEVEL` | as `scan repo` | exit 1 when a finding is at or above LEVEL |
| `--strict` | off | exit 1 when a target is not measured (status other than `ok`) |
| `--timeout DURATION` | `5s` | per connection |
| `--concurrency N` | `4` | targets probed in parallel; at least 1 |
| `--ca-file FILE` | system store | PEM trust anchors, read through `torvon-vfs`; replaces the system store |
| `--no-http-probe` | off | Phase 2; in Phase 1 no HTTP request is ever sent, so the flag is accepted and has no effect, and the help says so |
| `-v/--verbose` | off | plain stage lines on stderr; same events as the spinner |
| global `-q/--quiet`, `--no-color` | | as today |

More than 10,000 targets: exit 2 before any connection, message names the limit.

### Exit codes

| Code | When |
|---|---|
| 0 | completed; no finding at or above `--fail-on`; with `--strict`, every target `ok` |
| 1 | a finding at or above `--fail-on`, or, with `--strict`, a target not measured |
| 2 | usage error, I/O error, refused format, internal failure |

An `invalid` target and an `unreachable` target are both "not measured": exit 0 without `--strict`, exit 1 with it.

### Standard output and error

- Reports go to standard output or `--out`, as in `scan repo`. Output is byte-identical for the same server state except run metadata (FR-021).
- The text output has one verdict line per target, in sorted order, in the form `<host:port>: <class> (<severity>); client negotiates <group>` (US1). With a single target it is the first line of the output.
- The text output ends with the list of checks not measured (FR-026) and the coverage statement of `corpus/README.md` for endpoints.
- Messages never contain certificate bytes, key bytes, or unsanitised server text.

### Progress (FR-028, research R8)

| Condition | Output on stderr |
|---|---|
| stderr is a terminal, not `CI`/`GITHUB_ACTIONS`, not `-q`, not `-v` | spinner: one line, `\r`, padded with spaces, no ANSI, 80 ms |
| `-v` | plain lines, same events |
| `-q`, `CI`, `GITHUB_ACTIONS`, redirected stderr | nothing |

Frames: braille `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`; `| / - \` when `WT_SESSION` is unset on Windows. Texts: `reading N targets`, then `[i/N] host:port · probe k/K: <probe> · 1.2s`. `i` never decreases. The line is erased before any other output. The elapsed time is shown on stderr only.

## Other commands

`scan repo`, `validate`, `rules`, `langs`: no change in arguments, output or exit codes. `--help` snapshots (insta) of the root and of the new commands are added; existing snapshots change only by the two new lines in the root listing.
