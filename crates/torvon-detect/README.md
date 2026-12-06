# torvon-detect

Matches detection rules against the syntax trees of source files and turns the matches into findings and CBOM content.

## Boundary

- In: a `FileSource` (files offered by `torvon-vfs`), a `RuleSet` (rules from `torvon-rules`) and scan options.
- Out: CBOM content (`torvon-cbom` types) and a scan summary.
- Does not: read the filesystem itself, parse rule files, print, or write output. Reading is `torvon-vfs`, rule text is `torvon-rules`, output formats are `torvon-report` and `torvon-scan`.

## Build requirement

The Java, Go, TypeScript (with TSX), JavaScript and C# grammars are C code built by the `cc` crate, so a C compiler must be on the PATH at build time (MSVC build tools on Windows, `cc` or `gcc` on Linux).

## Layout

- `language/`: which language a path is, and the grammar for it.
- `engine/`: one compiled rule set per language, matching, limits, captured values.
- `analysis/`: one file in, raw findings and a file outcome out.
- `manifest/`: dependency manifests, known by file name, to declarations of known libraries (`NuGet`, Maven and Gradle files).
- `scan/`: many files in parallel, ordering, summary.
- `assembly/`: raw findings to assets, occurrences and findings of the CBOM.

A from-scratch build of the TypeScript and JavaScript grammars took 28.7 s and added about 5 MB to the executable.

C# is one grammar for the rule language `csharp` (a spike build took about 6.6 s and added a 5.8 MB static library).

TypeScript, TSX and JavaScript are three grammars for two rule languages: `ts` rules run on `.ts`, `.tsx`, `.mts` and `.cts` files (TypeScript and TSX grammars), `js` rules on `.js`, `.jsx`, `.mjs` and `.cjs`. Declaration files (`.d.ts`, `.d.mts`, `.d.cts`) are counted and never read. What the TypeScript rules do not measure is listed in `corpus/README.md`.


What the C# rules do not measure is listed in `corpus/README.md` (section "C# trees and what the rules do not measure").
