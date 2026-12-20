# Security policy

## Supported versions

Before 1.0, only the latest release receives fixes.

## Reporting a vulnerability

Do not open a public issue. Report privately through GitHub: **Security**, then **Report a vulnerability** (<https://github.com/TorvonHQ/torvon/security/advisories/new>).

If you cannot use GitHub, write to <security@torvon.io>. Email is not encrypted, so send only what is needed to understand the problem.

Include the version (`torvon --version`), the platform, the steps to reproduce and the impact. Do not include real keys, certificates or private code. We aim to acknowledge reports within 5 business days and to keep you informed until a fix is released.

Things we treat as vulnerabilities include: key or certificate material in any output, any network access other than the connections and name lookups of `scan endpoint` to the targets given, any change to the scanned files other than the reports written to `--out`, and a crafted file that crashes the scan or makes it run without bound.

## Checking a release

Each release has a `SHA256SUMS` file:

```sh
sha256sum -c SHA256SUMS --ignore-missing
```

On Windows, compare `(Get-FileHash <file>).Hash` with the line for the file. This detects a damaged or mismatched download; it does not prove who published the release.

The archives of releases after v0.1.2 also carry a build provenance attestation. To check that an archive was built by a workflow of this repository, use the GitHub CLI:

```sh
gh attestation verify <file> --repo TorvonHQ/torvon
```

## Dependency alerts in `corpus/`

The `corpus/` folder holds example projects (`pom.xml`, `*.csproj`, `packages.config`, `package.json`) that the tests scan. They list libraries and versions on purpose, to check what the scanner reads. They are never built, installed or shipped, so a dependency alert on a path under `corpus/` is not a vulnerability in Torvon Scan. Alerts on the root `Cargo.toml` and `Cargo.lock` are real and are handled.
