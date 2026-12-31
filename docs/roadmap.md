# Roadmap

Stages come from [docs/concept.md](concept.md#roadmap). Each stage is a GitHub milestone
with a tracking issue, and each item is one PR-sized issue. GitHub is the source of
truth for status; this file is a summary.

**North star:** care for your house plants and garden, free, open source and private.
umbel earns trust as a calm daily care app for house plants (the alpha, then 1.0 for
everyone), then lets two people share the care, reaches every Apple device, grows its
care library with the people who use it, and steps outside into the garden.

## Order of work

The ordered list of what to build, with priorities, is the GitHub issue
[Roadmap: from the alpha to the garden (#55)](https://github.com/kafkade/umbel/issues/55).
When a session ends with loose ends, its handoff issue goes first in that list. This file
keeps the stages, the release plan and the settled decisions.

## Marking issues

Every issue says how it's delivered, in its **Delivery** section and in labels:

- **`spec`:** needs a Spec Kit feature before it's built. The whole alpha is spec 001;
  later features each get their own with `/speckit-specify`. The triggers are in
  [AGENTS.md](../AGENTS.md#spec-driven-workflow).
- **`semver:major`, `semver:minor`, `semver:patch`, `semver:none`:** the version bump
  the change implies (none for docs, CI, research and tooling).
- **`release`:** completing this issue cuts a release. Each milestone's tracking issue
  carries it; feature issues ship in their milestone's release, not on their own.

## Stages

| Stage | Milestone | Tracking issue | Release (type) |
| --- | --- | --- | --- |
| Alpha | Alpha — v1: daily care | [#21](https://github.com/kafkade/umbel/issues/21) | 0.1.0 (minor), for the maintainer's iPhone |
| 1.0 | 1.0 — public release | [#30](https://github.com/kafkade/umbel/issues/30) | 1.0.0 (major), the first public release |
| 1.1 | 1.1 — care for two | [#36](https://github.com/kafkade/umbel/issues/36) | 1.1.0 (minor) |
| 1.2 | 1.2 — on every device | [#41](https://github.com/kafkade/umbel/issues/41) | 1.2.0 (minor) |
| 1.3 | 1.3 — the care library grows | [#47](https://github.com/kafkade/umbel/issues/47) | 1.3.0 (minor) |
| 1.4 | 1.4 — the garden | [#52](https://github.com/kafkade/umbel/issues/52) | 1.4.0 (minor) |
| Later | Later — beyond | none | minor each, when scheduled |

### Alpha: v1: daily care

umbel as the maintainer's daily care app for house plants on iPhone: V1-1 to V1-9 in
[docs/concept.md](concept.md#v1-daily-care), specified in spec 001. Inputs first
(care data sources, mockups, name clearance), then the architecture and data model ADRs
and the spec, then the app shell and CI, then daily care, then proof.

**Exit:** the maintainer uses umbel daily and signs off
([#20](https://github.com/kafkade/umbel/issues/20)). Real data waits for kafkade-core's
Phase 4.

### 1.0: public release

The App Store, free, with **Data Not Collected**; backups, export and deletion through
kafkade-core; a first run; umbel.kafkade.com; the brand rollout. No new care features.

**Exit:** App Review passes and the 1.0 sign-off
([#29](https://github.com/kafkade/umbel/issues/29)) is recorded.

### 1.1: care for two

Own-device sync, then one library shared by two people on different Apple accounts,
paired by QR code, with who did what. Blocked on kafkade-core's sync phase and
[kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48).

**Exit:** two iPhones on different Apple accounts share one library and stay in sync.

### 1.2: on every device

The Apple Watch companion, widgets and Shortcuts, and iPad and Mac layouts.

### 1.3: the care library grows

The library's format and attribution, in-app requests, the reviewed enrichment pipeline,
updates without tracking, and suggested corrections. A candidate, needing its own spec:
suggesting a plant's kind from a photo taken with the camera or chosen from Photos, as a
way into the library search (the maintainer, 2026-12-29); how it identifies a plant
without sending the photo anywhere is the spec's first question.

### 1.4: the garden

Outdoor plants and beds, weather-aware care without tracking, sowing, frost dates and a
harvest log.

## Settled

| Question | Decision |
| --- | --- |
| Platforms | iPhone first, then iPad and Mac, with a companion Apple Watch app |
| v1 scope | House plants only; the garden is 1.4 |
| Price | Free, no premium tier, no in-app purchases |
| Accounts and servers | None. No umbel account, no kafkade server |
| Data | The person's own: encrypted at rest, backups, export and deletion through kafkade-core; never sold or shared |
| Sharing | Two people on different Apple accounts, through kafkade-core ([kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48)) |
| Care data | A built-in library written by umbel from sources free to read, use and reference, with attribution; your own edits, in-app requests and a reviewed agent pipeline |
| AI | Later, optional, with the person's own key |
| Architecture | SwiftUI over a small pure Rust core and a Rust store on kafkade-core, UniFFI ([ADR 0001](adr/0001-app-architecture.md)) |
| Data | Encrypted state plus an append-only event log; schedule computed; read-only CC0 care library ([ADR 0002](adr/0002-data-model.md)) |
| Care library | YAML in this repository, built into a read-only database; its own versions; signed `library-vN` releases ([ADR 0003](adr/0003-care-library.md)) |
| Code | No code copied from other projects |
| Licence | AGPL-3.0-only with the kafkade names policy |
| Work | Spec Kit with the kafkade preset; agents never commit |

Open: the request channel
([#43](https://github.com/kafkade/umbel/issues/43)) and the weather source
([#49](https://github.com/kafkade/umbel/issues/49)).

## Parked

Not planned. Proposed on 2026-12-29 from the privacy promise; the maintainer hasn't
confirmed this list yet.

- Social features, community feeds or plant sharing with strangers.
- Shop links, affiliate offers or anything sold through the app.
- Any feature that needs an account, a kafkade server or analytics.
