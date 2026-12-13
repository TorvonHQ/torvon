# Data model: JavaScript/TypeScript detection gaps

Types that change or appear, by crate, lowest layer first. Field names are the Rust names; TOML names are in [contracts/rule-format.md](contracts/rule-format.md).

## torvon-cbom

No type changes. Already present and used as is:

- `Primitive`: `pke`, `key-agree`, `kem`, `signature`, `unknown`.
- `Status::CollectableToday` (`collectable-today` in output), mapped from the rule value `collectable`.
- `PackageType::Npm`, with scoped-name checks in `LibraryFinding::check_package`.
- `LibraryFinding.context`: the manifest file's context, for npm as for the other formats (research D-12).

## torvon-rules

### `AlgorithmVariant` (new, `src/algorithm_variant.rs`)

One `[[rule.by_algorithm]]` entry.

| Field | Type | Rule |
|---|---|---|
| `pattern` | `String` | Required. A regular expression over the whole algorithm name, letter case ignored. Same length limit and compile check as a `family` pattern. |
| `track` | `Option<Track>` | Overrides the rule's track for matching names. |
| `status` | `Option<Status>` | Overrides the rule's status. |
| `primitive` | `Option<Primitive>` | Overrides the rule's primitive. |

Validation (in `rule_consistency.rs`, per entry, with the rule's value standing in for a field the entry does not set):

- at least one of `track`, `status`, `primitive` is set;
- the rule has `algorithm_match` or a predicate-bound `@algorithm` capture (a rule with one fixed algorithm needs no variants);
- `primitive` only when `asset = "algorithm"`;
- the effective `status` needs an effective `track`; track A goes with `collectable`, track B with a forgeable status (same check as the rule);
- `track` or `status` only when the rule's `pqc` allows it (next section);
- at most 32 entries per rule (`rule_limits.rs`).

### `Rule` (changed)

| Field | Change |
|---|---|
| `by_algorithm: Vec<AlgorithmVariant>` | New, empty by default. Order kept: first match wins. |
| `imports: Vec<String>` | New, empty by default. Read from `[rule.pattern] imports`. Allowed only when `language` is `ts` or `js`. Each name is an npm package name (scoped or not), checked with the npm package-name rule of `library_check.rs`. |

`Rule::new` sets both empty, so existing code that builds rules in memory keeps working.

### Consistency change

`pqc_faults`: `track` is accepted when `pqc` is `vulnerable`, `post-quantum` or `hybrid`. `status` still needs `vulnerable`. The same applies to each `by_algorithm` entry.

### Library catalogue

`rules/libraries-npm.toml`, `package-type = "npm"`, one `[[library]]` per library, registered in `builtin_catalogue.rs`. Ids `library-npm-<name>`. Package list in [contracts/rules-js-ts.md](contracts/rules-js-ts.md#npm-libraries).

## torvon-detect

### `VariantResolver` (new, `engine/variant_resolver.rs`)

Compiled from `rule.by_algorithm` at engine build, like `FamilyResolver`. `resolve(&self, algorithm) -> Resolved { track, status, primitive }`: the first matching entry's fields over the rule's own.

### `RawFinding` (changed, `engine/found.rs`)

| Field | Change |
|---|---|
| `track: Option<Track>` | New. Resolved per finding. |
| `status: Option<Status>` | New. Resolved per finding. |
| `primitive: Option<Primitive>` | New. Resolved per finding; `None` for non-algorithm assets. |

`sort_key` is unchanged: the new fields derive from rule and algorithm, which the key already holds.

`assembly/cbom_assembly.rs` reads these three fields from `RawFinding` instead of `raw.rule`.

### `ImportGate` (new, `engine/import_gate.rs`)

- A helper pattern added to the combined query of `ts` and `js` engines captures `@import_source`: the string of an `import_statement` or `export_statement` source, and the first string argument of a `require` or `import` call.
- `ImportSet`: the module names of one file, quotes stripped, collected during the query run, each with the local names its import binds (default, namespace, named, destructured `require`).
- `foreign_receiver(rule_imports, receiver, file_imports) -> bool`: true when `receiver` is bound by an import of a module the rule does not list; the hit is then dropped.
- `allows(rule_imports, file_imports) -> bool`: true when the rule lists no imports, or when a listed name equals a file import or is a prefix of it followed by `/`.
- `file_matcher::applies` calls it after the file scope and context words.

### Site preference (changed, `engine/site_dedup.rs`)

Two hits of the same rule at the same site keep the one with more resolved captures (key size present over absent). Needed by the WebCrypto query rewrite (research D-03).

### Manifest formats (changed, `manifest/`)

| Item | Change |
|---|---|
| `ManifestFormat::NpmManifest` | New. Name `package.json`. Package type npm. |
| `ManifestFormat::NpmLock` | New. Names `package-lock.json`, `npm-shrinkwrap.json`. Package type npm. |
| `MANIFEST_NAMES` | Grows from 8 to 11 entries. |
| `npm_manifest.rs` | New. Declarations of the four dependency objects. |
| `npm_lock.rs` | New. Declarations of the `packages` map, lockfileVersion 2 and 3. |
| Path check | A manifest path with a `node_modules` segment is not read. |

`Declaration`, `LibraryMatch` and `library_assembly` do not change.

### Not-measured list (changed, `scan/not_measured.rs`)

Four entries change, so the list stays true of what is read:

- "package.json and the TypeScript and JavaScript lock files" → "yarn.lock and pnpm-lock.yaml, and npm lockfiles over the size limit"
- "Transitive dependencies, except those listed in packages.lock.json" → "Transitive dependencies, except those listed in packages.lock.json and package-lock.json"
- "…apart from the .NET configuration and dependency files that are read" → "…apart from the .NET configuration files and the dependency files that are read"
- "Post-quantum algorithms in languages other than Java" → "Post-quantum algorithms in languages other than Java, TypeScript and JavaScript"

## State changes

None. The scan stays a pure function of the tree and the built-in rules.
