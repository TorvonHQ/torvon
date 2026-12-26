# Torvon/Scan

[![Release](https://img.shields.io/github/v/release/TorvonHQ/torvon?sort=semver)](https://github.com/TorvonHQ/torvon/releases/latest)
[![CI](https://github.com/TorvonHQ/torvon/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/TorvonHQ/torvon/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/TorvonHQ/torvon)](LICENSE)

![Torvon/Scan scanning a repository from the command line](docs/images/torvon-scan-demo.gif)

Find cryptography use that built-in rules recognize in your code, and see which of it is marked as breakable by a quantum computer.

**Documentation: [docs.torvon.io](https://docs.torvon.io)**

- **Runs on your machine:** `scan repo` is read-only on the code it reads. `scan repo`, `validate`, `rules` and `langs` make no network call, and no command sends telemetry. `scan endpoint` connects only to the targets you name; point it only at hosts you are allowed to connect to.
- **Withholds secret values:** it is designed never to write key or certificate material to its reports. Reports still name your files and lines.
- **Open inventory format:** CycloneDX 1.6 CBOM, plus HTML, JSON and SARIF.
- **Shows where to look first:** marks quantum-vulnerable use and, when the call shows it, whether secrecy or signatures are at stake.
- **Says what it did not check:** no findings does not mean safe, and the reports list known limits, not all of them.

Torvon/Scan is an open source project of Torvon, licensed under Apache 2.0.

## Quick start

Install the latest release.

Linux, in a terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/TorvonHQ/torvon/main/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/TorvonHQ/torvon/main/install.ps1 | iex
```

The scripts download the release for your platform, check it against `SHA256SUMS` from the same release and stop if it does not match. This catches a damaged download, not a compromised release. They install to `~/.local/bin` on Linux and `%LOCALAPPDATA%\Programs\torvon` on Windows, where the script also adds that folder to your user PATH (set `TORVON_NO_PATH=1` to skip). `TORVON_INSTALL_DIR` changes the folder. To read a script before running it, open its link.

Then scan a checkout:

```sh
torvon scan repo ./my-service --format cbom,html --out ./report
```

### Manual download

Download the archive for your platform from [Releases](https://github.com/TorvonHQ/torvon/releases):

| Platform | File |
|---|---|
| Linux x86_64 | `torvon-x86_64-unknown-linux-musl.tar.gz` |
| Windows x86_64 | `torvon-x86_64-pc-windows-msvc.zip` |

In an empty folder, check it against `SHA256SUMS` from the same release, unpack it and run. Linux:

```sh
sha256sum -c SHA256SUMS --ignore-missing
tar -xzf torvon-x86_64-unknown-linux-musl.tar.gz torvon
./torvon --version
```

Windows, where the hash must equal the line for the file in `SHA256SUMS`:

```powershell
(Get-FileHash torvon-x86_64-pc-windows-msvc.zip).Hash
Expand-Archive torvon-x86_64-pc-windows-msvc.zip -DestinationPath torvon
.\torvon\torvon.exe --version
```

The summary goes to stderr:

```text
scanned 4 files, skipped 1 (not-source 1); 6 findings: 2 critical, 3 high, 0 medium, 0 low, 1 info; pqc-vulnerable 1; 0.1s
```

Open `report/torvon-report.html` to read the results.

## What is analyzed

- **Source code:** Java, C#, TypeScript and JavaScript (`torvon langs list`).
- **Terraform:** KMS keys, ACM certificates, private certificate authorities, load balancer listeners and CloudFront viewer policies of `hashicorp/aws`, keys of `tls_private_key`, and private keys written in `.tf`, `.tofu` and `.tfvars` files.
- **.NET configuration:** Kestrel endpoints and certificates and `machineKey` in `appsettings*.json`, `web.config` (including `web.*.config`) and `app.config`.
- **Dependency files:** Maven, Gradle, NuGet and npm (`package.json`, `package-lock.json`, `npm-shrinkwrap.json`), for a built-in list of cryptographic libraries.

`torvon rules list` shows the built-in rules.

## What is not analyzed

No findings does not mean that a repository is safe. Among other things, `scan repo` does not examine the following (for the network check, see [Endpoint scan](https://docs.torvon.io/reference/scan-endpoint#what-is-not-measured)):

- source code in other languages, including Go and Python;
- `yarn.lock` and `pnpm-lock.yaml`, npm lock files of version 1 and npm lock files over the size limit;
- committed key, keystore and certificate files;
- TLS and cryptography settings in Spring, server and infrastructure configuration;
- Terraform providers other than `hashicorp/aws` and `hashicorp/tls`, other resources of those two, values from other files or modules, `.tf.json`, plan and state files, and what `.tfvars` holds other than private keys;
- cryptography reached through wrappers, reflection or values built at run time;
- cloud and vault settings, compiled binaries, network traffic and runtime behavior.

The CBOM and the reports carry a longer list, which is not exhaustive either. The folders `.git`, `.terraform`, `node_modules`, `vendor`, `target`, `bin` and `obj` are skipped unless you pass `--no-default-excludes`.

Terraform files over 512 KiB are searched for private keys only. Files over 2 MiB, folders deeper than 32 levels, symbolic links and TypeScript declaration files are not analyzed. A file that takes over 5 seconds or exceeds 10,000 matches is only partly analyzed, and a file with syntax errors may be too. Check the summary line and the reports for skipped and incomplete files.

## Quantum-vulnerable marks

| Mark | Meaning |
|---|---|
| `pqc: vulnerable` | the rule matched use of an algorithm that a sufficiently large quantum computer could break |
| `pqc: post-quantum`, `pqc: hybrid` | a post-quantum or combined algorithm name was matched; says nothing about standardization, security or correct use |
| `pqc: not-flagged` | not marked, which does not mean not vulnerable |
| `track: A` | key exchange or encryption: secrecy is at stake |
| `track: B` | signature: authenticity is at stake |
| `status: collectable-today` | data could be recorded now and decrypted later |
| `status: long-lived-forgeable` | a signing key that a forged signature would rest on for a long time |

`track` and `status` appear only where a rule sets them. A missing `status` does not mean that data is safe from later decryption. Limits of this version:

- C# findings never carry `status`;
- .NET configuration findings are never marked vulnerable, and dependency entries carry no mark;
- post-quantum use is detected in Java, TypeScript, JavaScript and Terraform, for the APIs and values the built-in rules name;
- a TypeScript or JavaScript `sign` or `verify` call that names only a hash is not marked;
- `publicEncrypt` and similar calls are marked on any receiver;
- third-party JavaScript library calls (node-forge, elliptic, @noble/curves, @noble/post-quantum, tweetnacl, libsodium, node-rsa, jsrsasign, openpgp, ssh2, selfsigned; libsodium through `libsodium-wrappers` and `libsodium-wrappers-sumo`) are found only in a file that imports the library, and a method of the same name on a local object of another API in that file may be reported as that library's. The node-forge digest rules (`forge.md`) match any receiver named `forge`, import or not.

## Commands

```sh
torvon scan repo <PATH>      # scan a local checkout
torvon scan endpoint <HOST>  # check the TLS setup of a host you may connect to
torvon validate <FILE>       # check a CBOM: CycloneDX 1.6 schema and torvon: properties
torvon rules list            # built-in rules
torvon langs list            # accepted languages
```

`torvon scan repo --help` lists every option. Useful ones: `--format cbom,json,html,sarif`, `--out`, `--fail-on <level>`, `--lang`, `--exclude`, `--strict`.

| Exit code | Meaning |
|---|---|
| 0 | completed and no gate tripped. By default `--fail-on` is `none`, so findings do not change the exit code. Exit 0 is possible with files skipped, partly analyzed or none analyzed |
| 1 | a finding at or above `--fail-on`, or, with `--strict`, a source file or folder skipped or cut short by a size, depth, time or match limit, or unreadable, or, for `scan endpoint`, a target not measured |
| 2 | usage error, I/O error, internal failure or, for `validate`, an invalid document |

## Use in CI

GitHub Actions, with [Torvon/Scan Action](https://github.com/TorvonHQ/scan-action):

```yaml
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
      - uses: actions/checkout@v7
        with:
          persist-credentials: false # the scan needs no git credentials
      - uses: TorvonHQ/scan-action@v1
        with:
          fail-on: high
```

Inputs, examples (skipping paths, languages, monorepos) and troubleshooting: [GitHub Action guide](https://docs.torvon.io/guides/github-action).

GitLab CI:

```yaml
torvon:
  image: debian:stable-slim
  before_script:
    - apt-get update && apt-get install -y curl ca-certificates
  script:
    - base=https://github.com/TorvonHQ/torvon/releases/latest/download
    - tool=$(mktemp -d)
    - (cd "$tool" && curl -fsSLO "$base/torvon-x86_64-unknown-linux-musl.tar.gz" && curl -fsSLO "$base/SHA256SUMS" && sha256sum -c SHA256SUMS --ignore-missing && tar -xzf torvon-x86_64-unknown-linux-musl.tar.gz torvon)
    - '"$tool/torvon" scan repo . --format cbom --out report --fail-on high'
  artifacts:
    when: always
    paths: [report]
```

Reports name files and lines of your code. Decide who may read them before you store them. The action also shows findings in annotations and the job log.

## Build from source

Rust 1.90 or newer and a C compiler:

```sh
cargo build --release -p torvon-scan
scripts/check.sh    # format, lints, tests and file size
```

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities privately, as [SECURITY.md](SECURITY.md) explains.

## License

[Apache 2.0](LICENSE). See [NOTICE](NOTICE) for third-party material.
