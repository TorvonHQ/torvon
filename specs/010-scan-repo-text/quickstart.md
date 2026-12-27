# Quickstart: checking spec 010

## Prerequisites

```powershell
cargo build --release
$torvon = ".\target\release\torvon.exe"
$env:SOURCE_DATE_EPOCH = "1700000000"
```

Build the baseline (`fc255a7`) in a separate worktree to compare outputs.

## Automated

```bash
cargo test -p torvon-detect
cargo test -p torvon-report
cargo test -p torvon-scan
scripts/check.sh
```

## By hand, in a real terminal

| Check | Command | Expected |
|---|---|---|
| Report (US1) | `& $torvon scan repo corpus/trees/java-mixed` | the sections of the [contract](contracts/text-report.md), no JSON |
| Pipe unchanged (US2, SC-002) | `scan repo <tree> > new.json`, same with the baseline | same bytes apart from the tool version and FR-030 marks |
| CI on a terminal | `$env:CI = "1"`, scan, then remove it | the CBOM |
| Stages (US3) | scan any tree | one line that moves through three numbered stages; erased before the report |
| One language (SC-009) | scan `corpus/trees/java-mixed` with `-v` | `rules` names `java` only, in under 1 s |
| Endpoint default | `& $torvon scan endpoint <a host you may scan>` | the text report and the `Full report:` line, no JSON and no closing count |
| First frame (SC-005) | record the terminal, or time `scan repo` up to the first byte of stderr | under 100 ms; if not, see research R4 |
| Nothing read (US4) | scan a folder with only `a.py` | `Nothing to scan`, exit 0 |
| Manifest only (FR-032) | scan a folder with only `build.gradle` naming a known library | `No source file was checked` |
| File | `scan repo <tree> --format text --out out` | `out/torvon-report.txt`, no escape codes |
| Repo `-v` (US5) | tree with a broken `.js`, a `.pem` and a `.md` | paths and counts as in the contract; stdout unchanged |
| Endpoint `-v` | `scan endpoint <a host you may scan> -v` | one block per target, one answer and time per probe |
