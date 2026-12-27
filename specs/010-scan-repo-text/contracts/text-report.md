# Contract: text report of `scan repo`

People read this output; it may change between versions. The values below are examples from an invented project.

## Default format

The same for `scan repo` and `scan endpoint`.

| stdout | `--format` or `TORVON_FORMAT` | `--out` or `TORVON_OUT` | `CI` or `GITHUB_ACTIONS` | Format |
|---|---|---|---|---|
| any | given | any | any | the one given |
| terminal | none | none | none | `text` |
| terminal | none | none | set | `cbom` |
| pipe or file | none | none | any | `cbom` |
| any | none | given | any | `cbom` |

## With findings

```text
Torvon Scan 0.1.3 · repo · 42 source files (ts 40, js 2)

── Summary ──
  ALGORITHM               QUANTUM-VULNERABLE       CODE  TESTS  WORST
  RS256                   signature                   6      9  HIGH
  RSA                     signature, undetermined     1      2  HIGH
  signature with SHA-256  signature                   1      0  HIGH
  MD5                     -                           1      0  MEDIUM
  ES256                   signature                   0      1  HIGH · tests only

── Findings in code ──

  HIGH  Quantum-vulnerable token signature algorithm  (jwt-asymmetric-algorithm-ts)
    RS256  src/auth/issue.ts:18
    RS256  src/auth/refresh.ts:31
    RS256  src/auth/verify.ts:12
    RS256  src/partner/client.ts:44
    RS256  src/partner/token.ts:9
    + 1 more here, 10 more in tests
    fix: A signature scheme that a sufficiently large quantum computer could forge is in
         use. Plan a move to a post-quantum signature.

  ...

── Findings only in tests ──
  HIGH  Key length fixed in code  (hardcoded-key-length-ts)
    2 places in 1 file, first test/keys.test.ts:7

── Inventory ──
  pq or hybrid:
    ML-KEM-768             src/kem.ts:12  + 1 more
    P-256 in a hybrid KEM  src/hybrid.js:57
  also in use:
    SHA-256                src/hash.ts:8
  declared:     jose 5.9.6, node-forge 1.3.1

── Not measured ──
  - 1 file had syntax that could not be read in full; findings there may be missing.
  - Source code in languages other than Java, C#, TypeScript and JavaScript, including Go
    and Python.
  - Cryptography reached through wrappers, aliases, reflection, strings built at run time
    or values the scan cannot resolve.
  - Committed key, keystore and certificate files.
  - 20 more limits, listed by --format html

── Result ──
  <n> quantum-vulnerable: <n> in code, <n> in tests
  <counts by severity>   exit <code> (--fail-on <level>)[ · failed by --strict]
```

- Only severity words carry color, with the codes of `scan endpoint`.
- The columns of the summary are as wide as their content. `CODE` and `TESTS` are aligned right.
- The algorithm comes before the place. `<file>:<line>` is never split or cut.
- The three limits are sentences that `json` already lists under `coverage.not_measured`, unchanged. The number that follows is the rest of that list.
- Left out of the summary: `  and <n> more`. Left out of the findings: `  and <n> more rules, listed by --format html`. `Findings only in tests` stops at 10 rules and ends with the same line.

## With no finding above informational

`Summary` and both `Findings` sections are left out. `Inventory`, when it has content, and `Not measured` stay.

```text
── Result ──
  No finding above informational. This does not show that nothing is vulnerable.
  no findings   exit 0 (--fail-on none)
```

The last line has the informational count when there is any.

## With nothing read

Only when no file was read and no entry is incomplete.

```text
Torvon Scan 0.1.3 · repo · 0 source files

── Nothing to scan ──
  No source file in a language that Scan reads was found.
  Languages read: java, csharp, ts, js, terraform.
  Files skipped: 50.
  This is not a pass: nothing was checked.

── Result ──
  0 files analyzed   exit 0 (--fail-on none)
```

With `--lang`, the languages read are the ones asked for.

## With no source file read, but manifests, configuration or incomplete entries

When there are incomplete entries, the first line of `Not measured` counts them by reason: `1 entry was not fully analyzed (too-large 1); findings there may be missing.` `Inventory` and `Not measured` stay, and so do `Summary` and the `Findings` sections when they have content. `Result` has these lines in place of `No finding above informational`:

```text
── Result ──
  No source file was checked. This is not a pass for the source code.
  Languages read: java, csharp, ts, js, terraform.
  no findings   exit 0 (--fail-on none)
```

The last line has the counts when there is any finding. With `--lang`, the languages read are the ones asked for.

## stderr

| Run | During the scan | After the report |
|---|---|---|
| terminal, `text` on stdout | spinner | the line that shows how to write the full report, when `text` was the default |
| terminal, other format or `--out` | spinner | summary line of `scan repo` or closing count of `scan endpoint`, as today |
| `CI` set or stderr redirected | nothing | as the row that applies |
| `-q` | nothing | nothing |

`-v` adds the lines below, written before the report, in every row but the last. `scan repo -v -q` is a usage error, as today.

## Stages of `scan repo`

One line on stderr, under the conditions of the spinner, redrawn as the scan moves on and erased at the end:

```text
⠋ [1/3] Finding files · 0.0s
⠙ [2/3] Preparing rules · js, 2 of 2 · 0.6s
⠴ [3/3] Reading files · 21 of 44 · 0.1s
```

- The time is that of the stage, not of the scan.
- A console without braille has `| / - \` for the spinner and `-` for `·`.

`scan endpoint` keeps its line: `[i/N] host:port · probe k/K: <name>`.

## The line after the default text report

The line that shows how to write the full report repeats the path given and every one of `--lang`, `--exclude`, `--no-default-excludes`, `--max-file-size`, `--max-depth`, `--file-timeout`, `--max-matches`, `--strict` and `--fail-on` that differs from its default:

```text
Full report: torvon scan repo . --format html,cbom --out report
```

A path, glob or name that a shell could read as something else is replaced by a placeholder. In `scan endpoint` it shows each target as `host:port` (the path and the query of a URL are never repeated) and `--targets` as given, and every one of `--sni`, `--ca-file`, `--timeout`, `--concurrency`, `--no-http-probe`, `--strict` and `--fail-on` that differs from its default:

```text
Full report: torvon scan endpoint example.com --format html,cbom --out report
```

## `scan repo -v`

```text
walk      64 files found in 0.0s
rules     136 of 303 prepared for ts, js in 0.6s
read      42 source files and 2 dependency files in 0.3s
            30 had nothing that a rule looks for
            5 were checked and gave no finding
            7 have findings
partial   1 file has syntax that could not be read in full; a finding there may be missing
            src/legacy/crypto.js
stopped   1 file was not fully analyzed
            src/generated/schema.ts (time-limit)
not read  20 files of a kind that Scan does not read
            .md 9, .json 6, .pem 3, type declarations 2
skipped   2 entries: too-large 1, special 1
slowest   src/generated/schema.ts 0.1s, src/auth/issue.ts 0.0s, src/partner/client.ts 0.0s
total     4.1s
```

With no language to prepare, the second line is `rules     none needed`. A line whose count is zero is left out, except `walk`, `rules`, `read` and `total`. A file written adds `wrote     <name>`. The three numbers under `read` add up to the source files; dependency and configuration files are only counted in the `read` line. `skipped` counts, by reason, what the walk did not offer.

## `scan endpoint -v`

```text
[1/2] a.example:443 at 192.0.2.10: 13 probes in 0.4s
  X25519MLKEM768             accepted, TLS 1.3             31 ms
  MLKEM1024                  not accepted: TLS alert       28 ms
  secp384r1                  no answer: connection reset   27 ms
  browser default            used X25519MLKEM768, TLS 1.3  45 ms
  TLS 1.0                    not accepted: TLS alert       26 ms
  ...
[2/2] b.example:443: the name did not resolve
```

The words are the same as in the text report: `not accepted` for an answer, `no answer` for a reset or a timeout. The whole set:

- `accepted`, with `, TLS <version>` when a handshake completed
- `used <group>, TLS <version>` for the browser default
- `not accepted`, alone or with `: TLS alert`, `: connection closed` or `: older version`
- `no answer: connection reset`, `no answer: timeout`
- `no connection: refused`, `unreachable`, `timed out` or `not TLS`
- `no usable answer`, when an answer came that says nothing
- `not run`
