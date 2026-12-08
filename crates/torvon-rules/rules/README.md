# Rule files

Detection rules written as data. One file per language, named `<language>.toml` (`java`, `csharp`, `ts`, `js`). A language may also have a `<language>-config.toml` for configuration files (`csharp-config.toml`: `appsettings*.json`, `web*.config`, `app.config`); its rules set `grammar = "json"` or `"xml"` and a `files` scope of file names. The files are embedded in the binary at build time; the tool never reads rules from the scanned target, the working directory or the network.

## Adding a rule file

1. Create `<language>.toml`. It starts with `schema = 1`, then one `[[rule]]` table per rule.
2. Add one line for the file in `src/builtin_catalogue.rs`.
3. Every rule needs at least one positive and one negative example in the corpus. The repository tests fail if an example is missing.

The loader in `torvon-rules` checks the format, the fields and the limits. The severity of each anti-pattern is held by the repository test `catalogue_parity`.

A rule for a configuration file keeps its examples as `positive-NN.json` or `positive-NN.config` (the grammar's extensions); the test harness runs them under a synthetic file name (`appsettings.json`, `web.config`). A rule that finds a secret sets `redact = true`, so no value reaches any output. Rule files are checked against the sonar-cryptography catalogue as `corpus/ATTRIBUTION.md` records.

A rule that can report above `info` states `title`: at most 80 characters, the short name an alert shows in code scanning. It is true of everything the rule matches, so it names no single algorithm when the rule matches several. A repository test fails without it.

Every rule states `pqc`, and a `vulnerable` rule states `family`. A rule is `vulnerable` only when its match proves it.

## Known libraries

A file may also hold `[[library]]` tables, for the packages found in dependency manifests. Fields, all required: `id`, `package-type` (`maven`, `npm` or `nuget`), `name`, `packages`, `recommendation`, `positive`, `negative`. A library has no severity, track, status or algorithm. Ids are unique among rules and libraries, and a package is listed by one library only (`NuGet` ids ignore letter case). Examples are `libraries/<id>/positive-NN/<manifest file>` and `negative-NN`, under the corpus root; a negative uses a near name.
