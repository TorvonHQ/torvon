# manifest

Dependency manifests. One file's name and bytes in, declarations of known libraries out. `NuGet`, Maven and Gradle files.

- `format`: which names are manifests, and `--lang`.
- `reading`: one file within its limits; one arm per format.
- `dotnet_project`, `nuget_lock`, `pom`, `version_catalog`, `gradle` (over `gradle_lexer`): the declarations of each format.
- `xml`: elements of a tree, walked with its own stack.
- `version`: the only version text kept.
- `catalogue`: exact package identifiers to library entries.
