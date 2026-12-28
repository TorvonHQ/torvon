# Contributing to Torvon Scan

Torvon Scan is an open source project of Torvon. Issues and pull requests are welcome.

Everyone taking part in the project follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Before your first pull request

Read the [Contributor License Agreement](CLA.md). It lets the maintainer also license your contribution under other terms, including proprietary ones. A pull request is merged only after its author accepts it, once, with this comment on the pull request:

> I have read CLA.md and I agree to it.

## Issues

Say what you ran, what you expected and what happened, with the output of `torvon --version`. Do not paste real keys, certificates, passwords or private code; reduce the case to a small invented example. Report vulnerabilities as [SECURITY.md](SECURITY.md) explains.

## Pull requests

- Fork the repository and branch from `main`, naming the branch as [Branch names](#branch-names) says.
- The title follows [Conventional Commits](https://www.conventionalcommits.org/): it becomes the commit on `main` and decides the next version.
- A new or changed rule needs at least one positive and one negative example in `corpus/`.
- No telemetry. Only `scan endpoint` uses the network, only to the targets given, and only through `torvon-net`. Findings, reports and errors never contain key or certificate material.
- `scripts/check.sh` passes.

## Branch names

`<type>/NNN-short-name`, in lowercase with hyphens, for example `feature/002-sarif-code-scanning`. `NNN` is the number of the spec in `specs/`; a change without a spec leaves it out, for example `docs/exclude-examples`.

| Type | For |
|---|---|
| `feature` | new behavior |
| `bugfix` | a fix that ships with the next release |
| `hotfix` | an urgent fix to a released version |
| `docs` | documentation only |
| `chore` | build, CI, dependencies, refactoring and tests |

Branches created by tools (release-plz, Dependabot) keep their own names.

## Documentation site

The `docs/` folder is a [Mintlify](https://www.mintlify.com/docs) site. A change to a flag, an exit code or a `torvon:` property updates its page in `docs/` in the same pull request. State only what the released tool does; no regulatory requirement, deadline, fine or quantum timeline, and no key or certificate material.

- Check it with `scripts/check-docs.sh` (part of `scripts/check.sh`). To preview and validate with the Mintlify CLI (see the Mintlify CLI documentation for the supported Node.js versions), run `npx mint dev`, `npx mint validate` and `npx mint broken-links` inside `docs/`.
- `docs/changelog.mdx` is generated from `CHANGELOG.md`. Do not edit it; run `scripts/changelog-page.sh`. The version shown in the navigation bar is written to `docs/docs.json` by `scripts/docs-version.sh`. After a release is merged, run both in the next pull request, which fails the docs check until you do.
- Maintainers publish it by installing the Mintlify GitHub App for this repository in the Mintlify dashboard (Git Settings), then setting the branch to `main` and the docs directory to `docs`. No secret or API key is stored in the repository.
