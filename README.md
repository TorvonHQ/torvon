# Torvon Scan

[![Release](https://img.shields.io/github/v/release/TorvonHQ/torvon?sort=semver)](https://github.com/TorvonHQ/torvon/releases/latest)
[![CI](https://github.com/TorvonHQ/torvon/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/TorvonHQ/torvon/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/TorvonHQ/torvon)](LICENSE)

**Find the cryptography in your code and on your TLS hosts, and see which of it a quantum computer could break.**

One binary for Linux and Windows. No account, no telemetry, and the repository scan makes no network call.

[Documentation](https://docs.torvon.io) · [GitHub Action](https://github.com/TorvonHQ/scan-action) · [Releases](https://github.com/TorvonHQ/torvon/releases)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/scan-overview-dark.png">
  <img src="docs/images/scan-overview-light.png" width="900" alt="torvon scan repo reads your code, finds RS256 in src/token.ts line 8, and writes SARIF, an HTML report and a CycloneDX CBOM. torvon scan endpoint checks a TLS host, finds that RSA key transport is still accepted, and writes a CBOM and a text report.">
</picture>

## Quick start

**1. Install**

Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/TorvonHQ/torvon/main/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/TorvonHQ/torvon/main/install.ps1 | iex
```

**2. Scan a repository.** On a terminal this prints a report:

```sh
torvon scan repo .
```

To write the full HTML report and the CBOM, then open `report/torvon-report.html`:

```sh
torvon scan repo . --format html,cbom --out report
```

**3. Check a TLS host** that you are allowed to connect to:

```sh
torvon scan endpoint example.com --format text
```

The scripts check the download against the `SHA256SUMS` of the release. [Manual download, build provenance and uninstall](https://docs.torvon.io/installation).

## What you get

In code, each finding has a file, a line and what is at stake:

| Where | Found | What a quantum computer puts at stake |
|---|---|---|
| `src/token.ts:8` | `RS256` | **Signature.** A quantum computer that breaks RSA could forge these tokens |
| `src/PartnerChannel.java:6` | `RSA/ECB/OAEPWithSHA-256AndMGF1Padding` | **Secrecy.** A quantum computer that breaks RSA could decrypt data recorded before it |

On a host, you see what the server accepts. This is part of the report for our own site:

```text
── torvon.io:443 ── HIGH
  Key exchange
    negotiated     X25519MLKEM768
    accepted       X25519MLKEM768, X25519, secp256r1, secp384r1                OK
    RSA transport  not accepted                                                OK
    versions       TLS 1.0 not accepted, TLS 1.1 not accepted,                 OK
                   TLS 1.2 accepted, TLS 1.3 accepted
  Certificate
    key            ecdsa P-256                                                 MEDIUM
    signature      ecdsa-with-sha256
    subject        CN=torvon.io
    issuer         Google Trust Services WE1
    valid          2026-12-06T18:14:07Z to 2027-03-06T19:14:04Z
    sha256         6927689aa328ac1e2503079a2f6bbf6f77d4a1e20edf1f300437548dbcf3cd9a
    chain          valid, 3 certificates
    ca key         P-256, the issuer of the certificate                        HIGH
```

The inventory is a CycloneDX 1.6 CBOM, an open format that other tools can read. Repository scans also write SARIF, for GitHub code scanning, and both write JSON.

## Run it on every pull request

```yaml
# .github/workflows/torvon.yml
name: torvon
on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read
  security-events: write # upload findings to code scanning
  pull-requests: read # annotate changed files first

jobs:
  scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false # the scan needs no git credentials
      - uses: TorvonHQ/scan-action@fa672b830aabd3eec266f60d5fcb921f04ccc39f # v1.2.0
```

Findings do not fail the job until you set `fail-on`. See the [GitHub Action guide](https://docs.torvon.io/guides/github-action) or [GitLab CI](https://docs.torvon.io/guides/ci#gitlab-ci).

## What it covers

| Area | Reads |
|---|---|
| Source code | Java, C#, TypeScript and JavaScript |
| Dependencies | Maven, Gradle, NuGet and npm |
| .NET configuration | `appsettings*.json`, `web.config` and `app.config` |
| Terraform | AWS keys, certificates, load balancers and CloudFront, and `tls_private_key`. From v0.2.0 |
| TLS hosts | Key exchange groups, TLS versions, RSA key transport and certificates |

**No findings does not mean safe.** The scan does not read Go, Python, server configuration such as nginx, or compiled binaries, and it can miss cryptography behind wrappers. Every report that reads source files lists what was not measured. [All limits](https://docs.torvon.io/reference/limits).

## Your code and your secrets

- `scan repo` only reads your files and sends nothing.
- `scan endpoint` connects only to the hosts you name.
- Reports are designed never to contain key or certificate material. They do name your files, lines and hosts, so decide who may read them.

## Learn more

[Commands](https://docs.torvon.io/cli/commands) · [Options and exit codes](https://docs.torvon.io/cli/flags-and-exit-codes) · [CBOM format and quantum-vulnerable marks](https://docs.torvon.io/reference/cbom-format) · [Endpoint scan](https://docs.torvon.io/reference/scan-endpoint)

## Contributing

Bug reports, missed cryptography and new rules are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities privately, as [SECURITY.md](SECURITY.md) explains.

```sh
cargo build --release -p torvon-scan
scripts/check.sh    # format, lints, tests and file size
```

Building needs Rust 1.90 or newer and a C compiler.

## License

[Apache 2.0](LICENSE). See [NOTICE](NOTICE) for third-party material.
