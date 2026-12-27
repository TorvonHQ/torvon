# Feature Specification: Readable text report for `scan repo` and a useful `--verbose`

**Feature Branch**: `feature/010-scan-repo-text`

**Created**: 2026-12-27

**Status**: Draft

**Baseline**: `torvon 0.1.3 (fc255a7) cyclonedx-1.6 rules-303`

**Input**: User description: "`torvon scan repo .` prints a readable report on an interactive terminal, in the same language as the text report of `scan endpoint` (spec 006): a summary by algorithm, the findings with file and line, what was not measured and a result line. A spinner shows that the scan is running. Pipes, redirects, CI and `--out` keep the CBOM. `-v` must say something useful in `scan repo` and `scan endpoint`, or be removed from both."

## Baseline result

| Command                                      | Today                                                                                                                                                |
| -------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `torvon scan repo .` on a terminal           | The whole CBOM as one line of JSON on stdout, then one summary line on stderr                                                                        |
| `torvon scan repo . --format text`           | Exit 2, `--format text: arrives in a later release`, although `--help` lists `text`                                                                  |
| Any scan without `-v`                        | Nothing is shown until the end. A folder with one small file takes about 4 seconds on the test machine, most of it before the first file is analyzed |
| A folder with no file in a searched language | A CBOM with no finding and `warning: 0 files analyzed`, with no reason                                                                               |
| `torvon scan repo . -v`                      | Four lines: rules loaded, walking the tree, files found, files analyzed. They name no file and no cause                                              |
| `torvon scan endpoint <host> -v`             | The name of each probe as it starts, and never its answer                                                                                            |

`scan endpoint` already has the text report, its color rules, the spinner and the `torvon-report.txt` file name.

## Clarifications

### Session 2026-12-27

- Q: Does the default output change? → A: Only on an interactive terminal, when no format and no output directory is given. Everywhere else the default stays `cbom`.
- Q: Is `-v` kept or removed? → A: Kept, with a new purpose: it explains how the scan reached its result. In `scan repo`, what was not read or was read in part, and where the time went. In `scan endpoint`, the answer to each probe and its time. The lines that only name a stage or a probe are removed.
- Q: Does `-v` change the report? → A: No. It writes to stderr only, and does not lengthen the lists of the report.
- Q: Where does the one-line summary of stderr go? → A: It is left out when the text report goes to stdout: the result line has its counts, and `-v` has the skipped files and the time.
- Q: Are findings in test code hidden? → A: No. They are counted apart and listed after those in the rest of the code. They still count for `--fail-on`, as today.
- Q: When a scan reads dependency manifests or configuration files but no source file, does the report say that no source code was checked? → A: Yes. `Inventory` and `Not measured` stay as usual, and `Result` says that no source file was checked, lists the languages read and says that this is not a pass.
- Q: Does the section of findings only in tests have a limit of rules? → A: Yes, 10. The number left out is stated, with where to read them.
- Q: Does a folder named `spec` mark JavaScript and TypeScript files as test code at any depth? → A: Yes, any folder named `spec`, at any level.
- Q: Do `scan repo` and `scan endpoint` have the same default output? → A: Yes. Both print the text report on an interactive terminal and the CBOM everywhere else, with the same lines on stderr after it.
- Q: How is the wait before the report shown? → A: One line that moves through three numbered stages of `scan repo`; the stages are not stacked.
- Q: Is making the preparation of the rules faster part of this spec? → A: Yes. A scan prepares only the rules of the languages present.

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Understand the first scan without another tool (Priority: P1)

A person installs the tool, runs `torvon scan repo .` in their project and wants to know which algorithms were found, where, and how serious each one is.

**Why this priority**: It is the first command a new user runs, and today its answer cannot be read.

**Independent Test**: Render a fixed scan result and compare the text with a golden file.

**Acceptance Scenarios**:

1. **Given** an interactive terminal and no `--format`, **When** a repository with findings is scanned, **Then** stdout has the text report and no JSON.
2. **Given** a finding, **When** the report is read, **Then** its algorithm, file and line are on one line, under the title and id of its rule.
3. **Given** a rule that fired in many places, **When** the report is read, **Then** its guidance appears once, at most five places are listed, and the number left out is stated.
4. **Given** findings in test code and in other code, **When** the report is read, **Then** the two are counted apart and the findings outside tests come first.
5. **Given** `--format text`, **When** the output is a pipe or a file, **Then** the same text is written, with no color codes.

---

### User Story 2 - Keep every script working (Priority: P1)

A team reads the CBOM from stdout in a pipeline. The new default must not reach them.

**Why this priority**: The CBOM on stdout is the public contract of the command.

**Independent Test**: Run the baseline and the new version with stdout redirected, and compare the bytes with `SOURCE_DATE_EPOCH` set.

**Acceptance Scenarios**:

1. **Given** stdout is a pipe or a file and no `--format`, **When** a repository is scanned, **Then** stdout is the CBOM, byte for byte as before.
2. **Given** `CI` or `GITHUB_ACTIONS` is set, **When** a repository is scanned without `--format`, **Then** the output is the CBOM, even on a terminal.
3. **Given** `--format` or `TORVON_FORMAT`, **When** a repository is scanned on a terminal, **Then** the format asked for is written.
4. **Given** `--out` or `TORVON_OUT` and no format, **When** a repository is scanned, **Then** `torvon.cbom.json` is written, as before.
5. **Given** any of these cases, **When** the scan ends, **Then** the exit code is the same as before.

---

### User Story 3 - Know that the scan is running (Priority: P2)

A person starts a scan and sees, before any work begins, that it is running and what it is doing.

**Why this priority**: Several seconds of silence read as a hang. The report is useful without this, so it comes second.

**Independent Test**: Drive the progress line with fixed events into a buffer, and check its text, its order and that it is erased.

**Acceptance Scenarios**:

1. **Given** stderr is a terminal, **When** a scan starts, **Then** a progress line appears before the rules are prepared and changes with each stage.
2. **Given** a scan that ends or fails, **When** anything else is written, **Then** the progress line was erased first.
3. **Given** `-q`, CI or a redirected stderr, **When** a repository is scanned, **Then** there is no spinner.

---

### User Story 4 - Not mistake silence for a pass (Priority: P2)

A person scans a project with no findings, or one in a language that the tool does not search.

**Why this priority**: An empty answer reads as "nothing is wrong", which the scan did not show.

**Independent Test**: Render a result with no finding and one with no analyzed file, and compare each with a golden file.

**Acceptance Scenarios**:

1. **Given** analyzed files and no finding above informational, **When** the report is read, **Then** it says so, says that this does not show that nothing is vulnerable, and lists what was not measured.
2. **Given** no file in a searched language, **When** the report is read, **Then** it says that nothing was checked, lists the languages searched and counts the files skipped.
3. **Given** files with parse errors or not fully analyzed, **When** the report is read, **Then** it says that findings there may be missing.
4. **Given** dependency manifests or configuration files read and no source file, **When** the report is read, **Then** `Result` says that no source file was checked, lists the languages read and says that this is not a pass.

---

### User Story 5 - Find out why something is missing (Priority: P2)

A person expected a finding, or a different answer from a server, and did not get it. They repeat the command with `-v` to learn why.

**Why this priority**: The counts of today say that something was not read, not what. Without this, `-v` has no reason to exist.

**Independent Test**: Scan a tree with one file of each case and a local TLS server, and compare stderr with golden files after replacing the times.

**Acceptance Scenarios**:

1. **Given** a source file whose syntax could not be read in full, **When** `scan repo -v` runs, **Then** its path is listed.
2. **Given** files of kinds that are not read, **When** `scan repo -v` runs, **Then** they are counted by extension, so that a skipped `.pem` is noticed.
3. **Given** a slow scan, **When** `scan repo -v` runs, **Then** the time of each stage and the slowest files are shown.
4. **Given** a server that refuses a group with a TLS alert and one that drops the connection, **When** `scan endpoint -v` runs, **Then** the two answers read differently.
5. **Given** several targets probed at once, **When** `scan endpoint -v` runs, **Then** the lines of one target are together.
6. **Given** any scan, **When** it runs with and without `-v`, **Then** stdout, the files written and the exit code are the same.

---

### User Story 6 - Recognize the `spec` folder as test code (Priority: P3)

A JavaScript project keeps its tests in `spec/`. A helper there, `spec/helper.js`, is reported today as production code, because only names such as `helper.spec.js` are recognized.

**Why this priority**: The new report puts code before tests, so a wrong mark becomes visible. It is a separate fix and touches every format.

**Independent Test**: Classify a table of paths.

**Acceptance Scenarios**:

1. **Given** a JavaScript or TypeScript file under a folder named `spec`, **When** it is scanned, **Then** its findings are marked as test code in every format.
2. **Given** a Java, C# or Terraform file under a folder named `spec`, **When** it is scanned, **Then** its mark is the same as before.

---

### Edge Cases

- All findings are in tests: the summary says `tests only` on each line and there is no `Findings in code` section.
- One rule fired in tests and in other code: the rule is listed once, under `Findings in code`, with the number of places in tests.
- One rule has two recommendations, for example by key size: each is its own entry.
- A finding has no line: the file is written alone.
- A rule has no title: its id takes the place of the title.
- A path is longer than the line: it is written whole. The algorithm comes before it, so it is always in view.
- A path has control or bidirectional characters: they are made visible, as in the other reports.
- More rules, algorithms or places than the report lists: the number left out is stated, with where to read them.
- A signature rule that names only its digest: the line reads `signature with SHA-256`, so the digest is not presented as the vulnerable part.
- Post-quantum or hybrid use: it is listed in the inventory apart from the rest, with no claim that it is correct.
- `--strict` fails the run: the result line says so.
- Only dependency manifests or configuration files were read: the report shows what they gave, without `Nothing to scan`, and `Result` says that no source file was checked (FR-032).
- The reader closes the pipe early: a quiet end, as today.

## Requirements _(mandatory)_

### Functional Requirements

**Choice of output**

- **FR-001**: `scan repo` and `scan endpoint` MUST accept `text` in `--format`, alone or with others, under the same rules as the other formats. With `--out`, the file of both is `torvon-report.txt`.
- **FR-002**: In `scan repo` and `scan endpoint`, the default MUST be `text` only when all of these hold: stdout is a terminal; neither `--format` nor `TORVON_FORMAT` is given; neither `--out` nor `TORVON_OUT` is given; neither `CI` nor `GITHUB_ACTIONS` is set. In every other case it MUST stay `cbom`.
- **FR-003**: The help screens of both commands MUST state both defaults.
- **FR-004**: `cbom`, `json`, `html`, `sarif` and the exit codes MUST NOT change, except as FR-030 states.

**Text report**

- **FR-005**: The report MUST have these sections, in this order, leaving out one that would be empty: header; `Summary`; `Findings in code`; `Findings only in tests`; `Inventory`; `Not measured`; `Result`. When no file was read and no entry is incomplete, `Nothing to scan` takes the place of all sections between the header and `Result`.
- **FR-032**: When no source file was analyzed and `Nothing to scan` does not apply, because manifests or configuration files were read or entries are incomplete, `Not measured` MUST count the incomplete entries by reason and `Result` MUST say that no source file was checked, list the languages read and say that this is not a pass. It MUST NOT say `No finding above informational`. Counts of findings from those files stay.
- **FR-006**: Headings, indentation, severity words, colors and wrapping MUST follow the text report of `scan endpoint`. The exact layout is in [contracts/text-report.md](contracts/text-report.md).
- **FR-007**: The header MUST state the tool version, the number of source files analyzed and how many per language. The report MUST NOT carry a date, a time or an elapsed time.
- **FR-008**: The summary MUST have one line per algorithm with a finding above informational: its name, what the quantum risk applies to (`signature`, `key exchange`, `encryption` or `undetermined`; `-` when the finding is not marked vulnerable), the number of findings outside tests and in tests, and the worst severity outside tests. An algorithm found only in tests MUST show its worst severity followed by `tests only`, after all others.
- **FR-033**: A finding of a key, certificate, protocol or other material is listed like an algorithm, by the name its asset has in the CBOM. A name `unspecified` is written with its kind, for example `protocol (unspecified)`. This holds for `Summary`, the findings and `Inventory`.
- **FR-009**: `-` MUST NOT be explained as "safe". The report MUST NOT use `OK` or an equivalent word for any finding or for the absence of findings.
- **FR-010**: `Findings in code` MUST have one entry per rule and recommendation, most severe first and, between equal severities, those marked vulnerable first. The severity and the order of an entry come from its places outside tests. An entry has the severity, title and id of the rule, up to five places outside tests, the number of places left out, the number in tests, and the recommendation once.
- **FR-011**: `Findings only in tests` MUST have, per rule and recommendation, the severity, title, id, number of places and files, and the first place.
- **FR-012**: `Inventory` MUST list the informational algorithms, post-quantum and hybrid ones apart, one line each with the first place it was found (code before tests) and the count of the others, at most 10 names in each group. A curve found as the classical part of a hybrid KEM MUST be named as such. The declared libraries follow, with their versions when known, each once, at most 10. Whatever is left out MUST be counted.
- **FR-013**: `Not measured` MUST state first what is particular to the run (parse errors, entries not fully analyzed), then the three known limits that the contract names, then how many more there are and where to read them.
- **FR-014**: `Result` MUST state the number of quantum-vulnerable findings, in code and in tests; the findings by severity, tests and libraries included; the exit code; and the `--fail-on` level. When `--strict` made the exit code 1, it MUST say so.
- **FR-015**: At most 8 algorithms, 20 rules in `Findings in code`, 10 rules in `Findings only in tests` and 5 places per rule are listed. Whatever is left out MUST be counted in the report. The limits are the same on a terminal and in a file, and no flag changes them.
- **FR-016**: The report MUST NOT contain source text, key, certificate or secret material. Paths and package names MUST be cleaned of control characters and never cut short.
- **FR-017**: Color MUST follow the rules of `scan endpoint` and MUST NOT appear in a file. No meaning MAY depend on color alone.
- **FR-018**: No text MAY state regulatory requirements, deadlines, fines or quantum timelines.

**Standard error**

- **FR-019**: When stderr is a terminal, and neither `-q`, `CI` nor `GITHUB_ACTIONS` applies, a scan MUST show the spinner of `scan endpoint`, whatever the format. Its first frame MUST be written before the rules are prepared.
- **FR-020**: The progress of `scan repo` MUST be one line, redrawn in place, that names the stage in progress of three numbered ones (`[1/3] Finding files`, `[2/3] Preparing rules`, `[3/3] Reading files`) with the time of that stage. Stage 2 names the language being prepared and counts the languages. Stage 3 counts the files read out of the total, and the number MUST NOT go back.
- **FR-021**: The spinner MUST be erased before anything else is written, errors included. A completed stage leaves no line.
- **FR-022**: In both commands, the closing line on stderr (the summary line of `scan repo`, with its `0 files analyzed` warning, and the closing count of `scan endpoint`) MUST be left out when the text report goes to stdout. In every other case it stays as today. When `text` was the default, one line on stderr MUST show how to write the full report to files, repeating the options that change what is scanned or the exit code. `-q` leaves out all of these.

**Preparation of the rules**

- **FR-036**: A scan MUST prepare only the rules of the languages present in the files found, limited by `--lang`. When there is none, stage 2 reads `none needed`.
- **FR-037**: FR-036 MUST NOT change the findings, the searched languages in the coverage, any report format or the exit code.
- **FR-038**: Every built-in rule MUST still be checked by the tests, since a scan no longer compiles all of them.

**Verbose**

- **FR-023**: `-v` MUST change only stderr, in `scan repo` and `scan endpoint`. `TORVON_VERBOSE=1` keeps acting as `-v` in `scan repo` only. `-q` with `-v` stays as today: a usage error in `scan repo`, and `-q` wins in `scan endpoint`. `-q` wins over `TORVON_VERBOSE`. The spinner is shown as without `-v` and is erased before each block of lines.
- **FR-024**: `scan repo -v` MUST state: the files found; the rules prepared; how many source, dependency and configuration files were read, with the source files split into those with nothing that a rule looks for, those checked with no finding and those with findings; the files read in part, by path; the entries not fully analyzed, by path and reason; the files not read, counted by extension; the entries the walk skipped, counted by reason; the three slowest files; the time of each stage and of the whole scan; and the files written.
- **FR-025**: `scan endpoint -v` MUST state, for each target, the address probed, the number of probes and their total time, and then one line per probe with its name, its answer and its time. An answer MUST be one of a fixed set of words that tells apart accepted, a TLS alert, a dropped connection, a timeout and a probe that did not run.
- **FR-026**: The lines of a target MUST be written together when the target is done. A target with no probe MUST have one line with the reason.
- **FR-027**: Lists of paths MUST stop at 20 entries and extensions at 8, stating how many more there are.
- **FR-028**: The lines MUST NOT contain source text, key, certificate or secret material, nor text sent by a server. Paths and extensions MUST be cleaned of control characters.
- **FR-029**: The stage lines `loaded`, `walking`, `found` and `analyzed`, and the line that names a probe as it starts, MUST be removed.

**Test code**

- **FR-030**: A JavaScript or TypeScript file under a folder named `spec`, at any depth, MUST be marked as test code. Files of other languages MUST NOT change: `spec` is a common package name in Java. This changes `torvon:finding:<n>:context` in the CBOM and the equivalent mark in the other formats. It changes no severity and no exit code.

**Documentation**

- **FR-031**: The pages `quickstart`, `cli/commands`, `cli/flags-and-exit-codes` and `reference/scan-endpoint` and the README MUST describe the text report, both defaults in each command, the stages of a scan and what `-v` shows, and the notice that `text` is not delivered MUST be removed.

### Key Entities

- **Algorithm line**: the findings above informational that share a displayed algorithm name, with their counts in and out of tests.
- **Rule entry**: the findings of one rule that share a recommendation. It exists today as the group of the HTML report.
- **Place**: a file and, when known, a line, with its mark as test code or not.

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: On a terminal, a person can name the most severe algorithm and one file and line where it is used from `torvon scan repo .` alone.
- **SC-002**: With stdout redirected, 100% of the default outputs are byte-identical to the baseline, apart from the marks of FR-030 and the tool version.
- **SC-003**: The exit code is unchanged for every corpus tree at every `--fail-on` level, with and without `--strict`.
- **SC-004**: For every corpus tree, the counts in `Result` equal those of the `json` report.
- **SC-005**: The first progress line appears within 100 ms of the start on a terminal.
- **SC-006**: Two scans of the same tree give byte-identical text.
- **SC-007**: With `-v`, 100% of the files that the report counts as not read in full are named, up to the limit of FR-027.
- **SC-008**: Each recommendation appears once per entry, whatever the number of places.
- **SC-009**: On the test machine, stage 2 takes less than 1 s for a project in one language (baseline: 3.8 s).

## Out of scope

- The numbered stages in `scan endpoint`, which keeps its one line per target and probe.
- New flags, a list of every place in `text`, and snippets of source code.
- Changing how a signature that names only its digest is written in the CBOM. The text report only words it differently.

## Assumptions

- Two facts of `-v` are counted today but not kept by path or by extension: the files with syntax errors and the files of a kind that is not read. The scan has to keep them.
- The verbose output is meant for people and is not part of the public contract.
- The report model that `json` and `html` use already has every fact needed, except the exit code and the `--fail-on` level, which the command knows.
- The text report is meant for people and is not part of the public contract. Programs read `cbom`, `json` or `sarif`.
- The new default is announced as a breaking change in both commands, because a program that runs one of them inside a pseudo-terminal without `--format` gets text instead of the CBOM. `--format cbom` restores it.
- The whole feature, FR-030 included, is delivered in one pull request.
- Lines of text aim at 90 columns.
- Test fixtures and examples use invented projects, never the findings of a real one.
