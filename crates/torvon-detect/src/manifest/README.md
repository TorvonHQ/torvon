# manifest

Dependency manifests. One file's name and bytes in, declarations of known libraries out. `NuGet`, Maven, Gradle and npm files.

- `format`: which names are manifests (never one under `node_modules`), and `--lang`.
- `reading`: one file within its limits; one arm per format.
- `dotnet_project`, `nuget_lock`, `pom`, `version_catalog`, `gradle` (over `gradle_lexer`), `npm_manifest`, `npm_lock`: the declarations of each format.
- `json`: strings and objects of a JSON tree, for the lock and package readers.
- `xml`: elements of a tree, walked with its own stack.
- `version`: the only version text kept.
- `catalogue`: exact package identifiers to library entries.
