# Research: decisions for spec 010

## R1. Where the text report is built

- **Decision**: a `TextReporter` in `torvon-report` that implements `Reporter`. The exit code, the `--fail-on` word, the `--strict` result and the color switch are fields of the reporter, set by the command.
- **Rationale**: `Report` already holds the findings, the groups, the coverage and the post-quantum counts. `scan endpoint` passes the same facts in `RunFacts`.
- **Alternatives**: rendering in `torvon-scan` (business logic in the composition root); adding the exit code to `Report` (the other formats do not need it).

## R2. Layout code shared with the endpoint report

- **Decision**: move `heading` and `Paint` to `torvon-report/src/text_layout/` and add a word wrap there. The endpoint output does not change; its golden files prove it.
- **Rationale**: FR-006 and FR-017 ask for the same headings and colors.

## R3. Order of the stages

- **Decision**: keep the order of the code: walk the tree, then prepare the rules, then analyze. The spinner says `walking the tree`, `preparing <n> rules`, `analyzing <done> of <total> files`. The contract had the first two the other way round and is corrected.
- **Rationale**: a path that cannot be read fails at once. Preparing first would delay that error by the whole preparation (about 5 s for one small file with the release binary of `8c23480` on the test machine). FR-019 still holds: the first frame is drawn before the rules are prepared.

## R4. First frame within 100 ms

- **Decision**: draw the first frame as soon as `scan repo` starts. The built-in rules are read before the arguments are parsed and stay there.
- **Rationale**: `torvon langs list`, which reads the rules and does nothing else, ends in about 90 to 105 ms, process start included. The margin is small, so quickstart measures it.
- **If it fails**: move the reading of the rules after the start of the spinner; the version line needs only their number.

## R5. Progress of the files

- **Decision**: the scan reports every file, and the spinner keeps the highest number. `progress_step` and `MAX_COUNT_LINES` are removed.
- **Rationale**: they limited printed lines, which FR-029 removes. With them the spinner would show `0` until file 1000.

## R6. The default format

- **Decision**: `--format` loses its clap default. When the list is empty after the environment is applied, one pure function picks `text` or `cbom` from three facts: stdout is a terminal, `CI` or `GITHUB_ACTIONS` is set, `--out` is given.
- **Rationale**: clap cannot tell a default from a value given. The function is testable without a terminal.

## R7. Facts that the scan drops today

- **Decision**: a `ScanDetail` in `ScanOutcome`, beside `ScanSummary`: how the source files split (nothing to look for, no finding, with findings), the first 20 files read in part, the unread files by extension, and the three slowest files.
- **Rationale**: `ScanSummary` holds the counts and the exit policy. These facts serve only `-v`.
- **Notes**: "nothing to look for" is the early return of the prefilter in `LanguageEngine::analyze`, which needs a flag to say so. Unread files have no path in their outcome, so `tally` reads it from `source.files()`, which is in the same order.

## R8. Entries skipped by the walker

- **Decision**: `scan repo -v` gets a `skipped` line with the walker counts by reason.
- **Rationale**: a `.pem` above the size limit is skipped by the walker, which names only source and dependency files. It would be in no list and in no extension count, and US5 exists so that such a file is noticed.

## R9. Answers of the endpoint probes

- **Decision**: a closed enum, `ProbeAnswer`, in `torvon-endpoint`:

| Case | Words |
|---|---|
| handshake completed, one group offered | `accepted, TLS 1.3` |
| handshake completed, browser offer | `used X25519MLKEM768, TLS 1.3` |
| version or RSA transport accepted | `accepted` |
| alert | `not accepted: TLS alert` |
| closed without an answer | `not accepted: connection closed` |
| older version answered | `not accepted: older version` |
| any other refusing answer | `not accepted` |
| reset | `no answer: connection reset` |
| timeout | `no answer: timeout` |
| no connection | `no connection: refused`, `unreachable`, `timed out` or `not TLS` |
| not run | `not run` |

- **Rationale**: FR-025. `Outcome::Refused` already holds the behaviour. The first-reply probe returns only `Acceptance`, so it also returns how the offer ended; the reports keep reading `Acceptance` and do not change.
- **Alternative**: printing the sentences of `NotMeasured` (they vary and do not tell a reset from a timeout).

## R10. Spinner and verbose lines together

- **Decision**: one generic spinner with `set_text` and `print_above(lines)`: erase, write, redraw, under one lock. The choice becomes two independent switches: spinner (terminal, no `-q`, no CI) and verbose lines (`-v`, no `-q`).
- **Rationale**: FR-019, FR-021 and FR-023.

## R11. What the quantum risk applies to

- **Decision**: for a vulnerable finding: primitive `signature` gives `signature`; `pke` gives `encryption`; `key-agree` or `kem` gives `key exchange`; otherwise track B gives `signature`, track A `key exchange`, and no track `undetermined`.
- **Rationale**: the primitive is what the match proves; the track also holds encryption under key exchange.

## R12. A signature that names only its digest

- **Decision**: primitive `signature` with a hash name (`SHA-`, `SHA3-`, `MD2`, `MD4`, `MD5`, `RIPEMD`, and no `with`) is shown as `signature with <name>`.
- **Rationale**: the name catalogue states no primitive.

## R13. Order of the summary

- **Decision**: algorithms outside tests before those only in tests; then worst severity, vulnerable first, more findings outside tests, name.
- **Rationale**: it gives the order of the contract example and is total, so the cut at 8 is stable (SC-006).

## R14. The three known limits

- **Decision**: three named constants in `torvon-detect`, used inside `NOT_MEASURED`.
- **Rationale**: choosing them by position would break when the list grows.

## R15. The path in the `Full report:` line

- **Decision**: written as given, quoted when it has a space, followed by the options that change the scan or the exit code. Globs follow the same rule and are also quoted when they have a glob character. A path with a control or hidden character is replaced by `<PATH>`.
- **Rationale**: the cleaning function of the reports doubles backslashes, which would print a Windows path that does not work when copied.

## R16. Prepare only the languages present

- **Decision**: after the walk, take the grammars of the files found, limited by `--lang`, and build an engine for those only. Configuration grammars (XML, JSON, Terraform) count when such files are present.
- **Rationale**: on the release binary, preparation was the whole 9.5 s of a 4-file scan on 2026-12-27.
- **Care**: `coverage.searched_languages` is derived from the built engines today. It has to come from the rules, or FR-037 is broken.
- **Open**: how much of the time is each grammar, the separate check of each query rule, and TypeScript compiled for both TS and TSX. Measure before claiming SC-009. Preparing the grammars in parallel is the next step if one language alone is over 1 s.

- **Measured** (release, test machine, 2026-12-27, 303 rules): java 0.4 s, csharp 0.9 s, js 0.9 s, the TS grammar 1.8 s, the TSX grammar 1.8 s, TS with TSX 3.6 s, Terraform under 0.1 s, java with ts and js 3.0 s. SC-009 holds for every language but TypeScript; next step not decided.

## R17. One line for the stages

- **Decision**: the stages share the spinner line; a completed one leaves nothing.
- **Rationale**: nothing has to be erased above the cursor, so no ANSI sequence is needed, and `-v` has the counts and times.

## R18. One default for both commands

- **Decision**: `scan endpoint` uses `commands/output_format.rs`. The format is resolved before the check that `--summary` applies to `text`, so `--summary` works on a terminal with no `--format`.


## R19. Changes from the review

- The `-v` lines are written in `torvon-report` (`explain/`); `torvon-scan` keeps the probes of a running target and writes to stderr.
- The spinners are `repo_spinner.rs` and `endpoint_spinner.rs`; the facts about prepared rules are `PreparedRules`, apart from `ScanDetail`.
- The `Full report:` line shows a target as `host:port` and replaces a value a shell could run.
