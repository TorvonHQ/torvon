# Rule files

Detection rules written as data. One file per language, named `<language>.toml` (`java`, `csharp`, `ts`, `js`). A language may also have a `<language>-config.toml` for configuration files (`csharp-config.toml`: `appsettings*.json`, `web*.config`, `app.config`); its rules set `grammar = "json"` or `"xml"` and a `files` scope of file names. The files are embedded in the binary at build time; the tool never reads rules from the scanned target, the working directory or the network.

## Adding a rule file

1. Create `<language>.toml`. It starts with `schema = 1`, then one `[[rule]]` table per rule.
2. Add one line for the file in `src/builtin_catalogue.rs`.
3. Every rule needs at least one positive and one negative example in the corpus. The repository tests fail if an example is missing.

The loader in `torvon-rules` checks the format, the fields and the limits. The severity of each anti-pattern is held by the repository test `catalogue_parity`.

A rule for a configuration file keeps its examples as `positive-NN.json` or `positive-NN.config` (the grammar's extensions); the test harness runs them under a synthetic file name (`appsettings.json`, `web.config`). A rule that finds a secret sets `redact = true`, so no value reaches any output. Rule files are checked against the sonar-cryptography catalogue as `corpus/ATTRIBUTION.md` records.

A rule that can report above `info` states `title`: at most 80 characters, the short name an alert shows in code scanning. It is true of everything the rule matches, so it names no single algorithm when the rule matches several. A repository test fails without it.

Every rule states `pqc`, and a `vulnerable` rule states `family`. A rule is `vulnerable` only when the code its pattern matches states the algorithm and its family.

A `vulnerable`, `post-quantum` or `hybrid` rule may state `track`; only a `vulnerable` rule states `status`.

## `by_algorithm` entries

When the algorithm name decides the track, status or primitive, a rule lists `[[rule.by_algorithm]]` entries after its pattern. Each entry has `match`, a regular expression over the whole name with letter case ignored, and sets at least one of `track`, `status` and `primitive`. The first entry that matches a finding's algorithm applies; a value it leaves unset, and every value of a finding no entry matches, stays the rule's own. Only a query rule that captures `@algorithm` has entries, at most 32. Each entry passes the checks the rule's own values pass: a status needs a track, track A goes with `collectable` and track B with a forgeable status, and a primitive belongs to an algorithm asset. Unlike a `family` table, where a name that matches no pattern or several gives `unknown`, the first matching entry wins, so order them from the most specific.

```toml
[[rule.by_algorithm]]
match = 'x25519|x448|dh'
track = "A"
status = "collectable"
primitive = "key-agree"
```

## Rules that need an import

A TypeScript or JavaScript rule may list npm packages in `imports`, under `[rule.pattern]`. It then runs only on a file that imports one of them, or a path under one (`@noble/curves` covers `@noble/curves/ed25519.js`): through `import … from`, `import "…"`, `import x = require(…)`, `export … from`, `require(…)` or `import(…)` with a string. The context words still apply first.

Such a rule may capture the root name of a call's receiver as `@import_receiver`. A hit is dropped when that name is bound only by imports of packages the rule does not list, so `jwt.sign(…)` with `jwt` from `jsonwebtoken` is not taken for a `node-forge` signature. A rule over a generic method name (`sign`, `verify`, `encrypt`, `decrypt`, `derive`) captures it. A name held in a variable is not followed: a method of another library's object kept in a local variable can still be reported.

## Query restrictions

A query does not put a text predicate (`#eq?`, `#match?`, `#any-of?`) on a capture inside an optional or repeated node: when the node is present but the predicate fails, tree-sitter drops the whole match, not the capture. Write the two shapes as alternatives instead. When two alternatives can match the same nodes and one captures everything the other does, tree-sitter keeps only the larger match, and loses both if its predicate then fails; give the smaller alternative a capture of its own (`@object` in the Web Crypto rules).

A rule may state `algorithm` and `algorithm_match` together and capture `@algorithm` in some alternatives only. A hit without the value then gives way to a hit of the same rule on the same node that captured one, so `algorithm` is the value when none is written (`selfsigned-certificate`: the written `keyType`, else `RSA`). A captured value the scan cannot resolve gives no finding.

## Known libraries

A file may also hold `[[library]]` tables, for the packages found in dependency manifests: `libraries-java.toml`, `libraries-dotnet.toml` and `libraries-npm.toml`. Fields, all required: `id`, `package-type` (`maven`, `npm` or `nuget`), `name`, `packages`, `recommendation`, `positive`, `negative`. A library has no severity, track, status or algorithm. Ids are unique among rules and libraries, and a package is listed by one library only (`NuGet` ids ignore letter case). Examples are `libraries/<id>/positive-NN/<manifest file>` and `negative-NN`, under the corpus root; a negative uses a near name.

## Material

A rule with `asset = "material"` states `material` (`initialization-vector`, `nonce`, `password`, `secret-key` or `other`) and no `primitive`. A `by_algorithm` entry may also set `name`, `asset` and `material`, so one rule reports each of its classes as what it is; the matched text stays on the finding as the name as written.

## Equivalent names

`algorithm-names.toml` lists, per `[[name]]`, a `canonical` name, the `written` names that mean it and optionally one `language`. A lookup ignores letter case and nothing else. A written name under two canonical names for one language is refused.

## Declaration rules (Terraform)

A rule with `kind = "declaration"` reads the arguments of resources. No resource, argument, value or policy name is in Rust code: a new provider is new data, in its own files.

- `[[declaration]]`: `id`, `provider`, `resources`, `argument`, and optionally `block`, `default` (with `source` and `read`), `quiet` values that give no finding, `when_present`, `when_value` (sibling values ignore letter case), `forced` and `policy_set`.
- `[[tls_policy]]`: `provider`, optionally `set`, `name`, `min_version`, `rsa_key_exchange`, `mlkem`, `source` and `read`.
- A rule pattern takes one of: `[[rule.pattern.mapping]]` (declarations of one provider, `value` entries and, optionally, a `usage` argument), `policy` with `declarations` for a listener rule, or `on = "unresolved"` for a value that cannot be determined.

Rule ids, titles and recommendations do not name a provider. `match` and `quiet` expressions cover the whole value and respect letter case.
