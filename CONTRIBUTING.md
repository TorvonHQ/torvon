# Contributing to Torvon Scan

Torvon Scan is an open source project of Torvon. Issues and pull requests are welcome.

## Before your first pull request

Read the [Contributor License Agreement](CLA.md). It lets the maintainer also license your contribution under other terms, including proprietary ones. A pull request is merged only after its author accepts it, once, with this comment on the pull request:

> I have read CLA.md and I agree to it.

## Issues

Say what you ran, what you expected and what happened, with the output of `torvon --version`. Do not paste real keys, certificates, passwords or private code; reduce the case to a small invented example. Report vulnerabilities as [SECURITY.md](SECURITY.md) explains.

## Pull requests

- Fork the repository and branch from `main`.
- The title follows [Conventional Commits](https://www.conventionalcommits.org/): it becomes the commit on `main` and decides the next version.
- A new or changed rule needs at least one positive and one negative example in `corpus/`.
- No network access and no telemetry. Findings, reports and errors never contain key or certificate material.
- `scripts/check.sh` passes.
