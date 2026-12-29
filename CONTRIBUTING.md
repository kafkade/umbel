# Contributing to umbel

umbel is at the concept stage. Bug reports, ideas, and discussion of the concept are
welcome in issues. Please discuss changes to scope, privacy, architecture, or how
people's data is kept or shared before opening a pull request.

Outside code isn't accepted yet: umbel is AGPL-3.0-only, and kafkade doesn't have a
rule for taking in outside code yet
([why](https://github.com/kafkade/kafkade-core/blob/main/docs/licensing.md#what-it-costs)).

## Principles

Care that listens and never nags, a calm design, free for everyone with no account, and
your data kept on your devices, encrypted. See
[AGENTS.md](AGENTS.md#product-constraints) for the constraints every change keeps. Don't
bring in code, text or care data from other plant apps, even where their licence would
allow it.

## Pull requests

- Start from an issue. Changes that touch stored data or formats, encryption, backups,
  sync or sharing, the network, a new user journey, or several PRs get a Spec Kit spec
  in `specs/` first; see [AGENTS.md](AGENTS.md#spec-driven-workflow). Cite the
  requirement IDs (V1-n) it describes.
- Title in conventional-commit form: `feat(care): …`, `fix(plants): …`, `docs: …`.
- Fill in the pull request template, including how you verified the change and on
  which device and OS build.
- Add user-facing changes under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
- Never include photos or lists of your own plants, secrets, or signing material.

## Checks

```sh
npm ci --ignore-scripts --no-fund --no-audit
npm run lint:markdown
```

App checks arrive with the Xcode project.

## Security

Report vulnerabilities privately; see [SECURITY.md](SECURITY.md).
