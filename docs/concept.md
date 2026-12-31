# umbel concept

umbel is a free, open-source app for caring for house plants and home gardens, by
kafkade. iPhone first, then iPad and Mac, with a companion Apple Watch app. This document
records why umbel exists, what it does better than what's there today, the scope of the
first version, and the decisions the maintainer has made. Order of work: the
[roadmap](roadmap.md).

Status: concept, 2026-12-29. Nothing about the data model or the tech stack is decided
yet; those are the first ADRs ([#2](https://github.com/kafkade/umbel/issues/2),
[#3](https://github.com/kafkade/umbel/issues/3)).

## Why

The maintainer looks after 15 to 20 house plants at any time, and shares their care with
their husband. They have used Planta, the best-known plant-care app, and think it can be
done much better.

### What frustrates the maintainer about Planta

From the maintainer, 2026-12-29:

- **A paywall:** core features are locked behind a premium subscription.
- **Watering schedules feel wrong or too rigid.**
- **It doesn't learn from what you actually observe,** such as dry soil or droopy leaves.
- **Snoozing or skipping a task is clumsy.**
- **Weak outdoor and garden support:** beds, seasons, weather.
- **No data export:** your data feels locked in.
- **It needs an account and its cloud.**
- **Slow, cluttered and full of upsells.**
- **A poor iPad, Mac and Watch experience.**
- **Hard to track history, photos or growth.**
- In the maintainer's words: "The design of the app feels a little bit clunky. I would
  like an app that is better designed, more fluid, has less clutter, and could help the
  user to care for their plants."
- **Sharing care is hard:** the maintainer wants to enrol their husband's phone so both
  phones keep the same plants, settings and history in sync, without either of them
  creating an account on a server and without sharing an iCloud account.

Planta is a reference for what people expect, never a source of code, text, data or
design. umbel writes its own care data, crediting sources that are free to read, use
and reference ([#7](https://github.com/kafkade/umbel/issues/7)), never scraped or copied
from another app.

## What umbel does better

The pillars every feature answers to:

1. **Everything free, no account.** No premium tier, no upsell, no sign-up.
   AGPL-3.0-only.
2. **Care that listens.** When a task is due, umbel asks "soil still damp?" and moves the
   next date. Each plant's rhythm is learned from its history, and care follows the
   seasons; later, the weather for outdoor plants, and optionally soil sensors.
3. **Calm, fluid design.** One Today list. Done, snooze or skip in one gesture, with an
   optional reason. No clutter, no streaks, no nagging.
4. **Care for two, with no server.** Pair a second phone by scanning a QR code: both
   phones stay in sync and show who did what, so no plant is watered twice. It works
   across different Apple accounts and needs no umbel account
   ([kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48)).
5. **Your data stays yours.** Encrypted on the device; backups, export and deletion, all
   through kafkade-core. Never sold or shared with anyone.
6. **A history for every plant.** A care log, a photo timeline and growth over time.
7. **Built for each Apple device.** A Watch that logs care with a tap, and iPad and Mac
   layouts of their own, not a stretched phone screen.
8. **Later: bring your own AI key.** Optional and off by default. Nothing is sent unless
   the person asks, and they choose the provider.

## v1: daily care

The alpha's scope, umbel as the maintainer's daily care app for house plants on iPhone.
Specs cite these IDs. Spec 001 ([#1](https://github.com/kafkade/umbel/issues/1)) turns
them into user stories and acceptance scenarios.

| ID | Requirement | Issue |
| --- | --- | --- |
| V1-1 | Plants with a name, photo, place (room) and an optional species; add, edit, archive | [#9](https://github.com/kafkade/umbel/issues/9) |
| V1-2 | One Today list of due and overdue care; done, snooze or skip in one gesture, with an optional reason and undo | [#10](https://github.com/kafkade/umbel/issues/10) |
| V1-3 | Check-ins (soil dry, still damp, droopy) that move the next date, explained and reversible | [#11](https://github.com/kafkade/umbel/issues/11) |
| V1-4 | Each plant's interval learned from its history, within the library's limits; a fixed schedule can be pinned | [#12](https://github.com/kafkade/umbel/issues/12) |
| V1-5 | Seasons: intervals follow daylight and dormancy, by a hemisphere the person chooses, never from location | [#13](https://github.com/kafkade/umbel/issues/13) |
| V1-6 | A care log and photo timeline per plant | [#14](https://github.com/kafkade/umbel/issues/14) |
| V1-7 | A small built-in care library, written by umbel and crediting its sources, plus per-plant overrides that are never lost | [#15](https://github.com/kafkade/umbel/issues/15) |
| V1-8 | Calm reminders: at most one local notification a day, only when something is due | [#16](https://github.com/kafkade/umbel/issues/16) |
| V1-9 | No account and no network; everything encrypted at rest through kafkade-core | [#17](https://github.com/kafkade/umbel/issues/17) |

Not in the alpha: the garden, own-device sync and care for two, the Watch, iPad and Mac
layouts, library updates, AI.

## Roadmap

Each stage is a GitHub milestone with a tracking issue that cuts a release. Details and
order: [roadmap.md](roadmap.md) and the roadmap issue
[#55](https://github.com/kafkade/umbel/issues/55).

| Stage | Release (type) | What ships |
| --- | --- | --- |
| Alpha — v1: daily care | 0.1.0 (minor, before 1.0) | V1-1 to V1-9 on the maintainer's iPhone |
| 1.0 — public release | 1.0.0 (major) | The App Store; backups, export and deletion; first run; the website |
| 1.1 — care for two | 1.1.0 (minor) | Own-device sync; one library shared by two people on different Apple accounts |
| 1.2 — on every device | 1.2.0 (minor) | Apple Watch, widgets and Shortcuts, iPad and Mac |
| 1.3 — the care library grows | 1.3.0 (minor) | Requests for care information, a reviewed enrichment pipeline, library updates |
| 1.4 — the garden | 1.4.0 (minor) | Outdoor plants and beds, weather-aware care, sowing and harvest |
| Later — beyond | minor each | Bring-your-own-key AI; Bluetooth soil sensors |

## The care library

Decided 2026-12-29: **both** a built-in library and the person's own edits, plus:

- In-depth research into sources of care data
  ([#7](https://github.com/kafkade/umbel/issues/7),
  [docs/research](research/care-data-sources.md)). Sources must be free to read, use and
  reference with proper attribution; they don't need an open licence. umbel writes the
  values in its own words and credits each source.
- People can request up-to-date care information for any plant from inside the app
  ([#43](https://github.com/kafkade/umbel/issues/43)).
- The maintainer runs a pipeline of agent sessions that research those requests and
  propose changes to the library, which the maintainer reviews and merges
  ([#44](https://github.com/kafkade/umbel/issues/44)). Agents never commit.

Open: the request channel. A prefilled GitHub issue is open and easy to review but needs
a GitHub account; a prefilled email works for anyone but shares an email address with
the maintainer. Library updates would be umbel's first network use: opt-in, from GitHub
releases, with nothing identifying sent
([#45](https://github.com/kafkade/umbel/issues/45)).

## Care for two

The maintainer's case: umbel on their iPhone with their settings, plants and history;
their husband's iPhone enrolled so he can continue the care, with both phones always in
sync, without either creating an account on a server and without sharing an iCloud
account.

kafkade-core's sync is designed for one person's devices, on one key and one iCloud
account. Sharing between two Apple accounts needs a CloudKit share carrying only
ciphertext, with the library key handed over in person by QR code. That is a kafkade-core
design change, raised as
[kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48); umbel doesn't build
its own sync. umbel's side is milestone 1.1.

## Decisions log

| Date | Decision |
| --- | --- |
| 2026-12-28 | Name: **umbel**, lowercase everywhere, "by kafkade". Cleared and kept on 2026-12-29 ([#6](https://github.com/kafkade/umbel/issues/6)) |
| 2026-12-28 | Mark: three uneven stalks, the newest bud an ember dot, on a Leaf `#8FB573` tile; redrawn as cut paper on 2026-12-30, with the middle stalk reaching the dot ([#67](https://github.com/kafkade/umbel/issues/67), [brand guidelines](../brand/brand-guidelines.md)) |
| 2026-12-28 | Free and open source: AGPL-3.0-only with the kafkade names policy |
| 2026-12-29 | Privacy first: no account, no umbel server, the person's data never sold or shared; encrypted at rest through kafkade-core |
| 2026-12-29 | Platforms: iPhone first, then iPad and Mac, plus a companion Apple Watch app |
| 2026-12-29 | v1 is house plants only; the garden comes later (1.4) |
| 2026-12-29 | Care adapts through check-ins, a learned rhythm and seasons; local weather for outdoor plants; Bluetooth soil sensors later |
| 2026-12-29 | Care data: a built-in library and your own edits, in-app requests, and a reviewed agent pipeline |
| 2026-12-29 | Care data sources don't need an open licence, but must be free to read, use and reference with proper attribution; umbel writes its own values and credits them ([#7](https://github.com/kafkade/umbel/issues/7)) |
| 2026-12-29 | umbel's own care library is CC0, bundled in the app and works offline |
| 2026-12-29 | Architecture ([ADR 0001](adr/0001-app-architecture.md), [#2](https://github.com/kafkade/umbel/issues/2)): SwiftUI over a small pure Rust core (care schedule, library lookups) and a Rust store on kafkade-core, bound with UniFFI; one multiplatform target, floor iOS and macOS 26 |
| 2026-12-29 | Data model ([ADR 0002](adr/0002-data-model.md), [#3](https://github.com/kafkade/umbel/issues/3)): an encrypted library of state plus an append-only event log, observations separate from actions, the schedule computed not stored, photos inside with metadata stripped, and a read-only CC0 care library in the bundle |
| 2026-12-29 | Spec 001 "v1: daily care" accepted ([spec](../specs/001-v1-daily-care/spec.md)): starting values from the research, a rhythm that moves partway towards each observation, modest seasons by hemisphere, snooze to tomorrow, 2 days or a chosen day. To revisit later: opt-in location and a weather service, and snooze to a date and time |
| 2026-12-29 | Spec 001 amended after analysis: reminders carry a count, never plant names, one on each day something is due even if the app stays closed; moving a plant asks whether its light changed; a plant added by name alone goes to a new room "Home"; the remaining screens are mocked up as one batch and chosen together before they are built |
| 2026-12-29 | Name clearance ([#6](https://github.com/kafkade/umbel/issues/6), [findings](research/name-clearance.md)): no live US trademark for UMBEL; Umbel Digital Greenhouse (umbel.app) is a garden app with the same name. The maintainer reopened naming, then kept **umbel** the same day: the umbel.app site looks like a placeholder claiming the name rather than a working product, and umbel grows on umbel.kafkade.com first. trowel is the reserve name |
| 2026-12-29 | Care for two without accounts or a shared iCloud account, through kafkade-core ([kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48)) |
| 2026-12-29 | Optional AI only with the person's own key, off by default, later |
| 2026-12-29 | Release plan: alpha 0.1.0, then 1.0, care for two, every device, the library, the garden; each issue labelled `spec` when it needs a Spec Kit feature and `semver:*` for its bump |
| 2026-12-29 | The remaining screens of the alpha chosen as one batch ([docs/design](design/README.md#the-remaining-screens-second-batch)): the Plants tab as a catalogue of photos, Add plant as a library search first, everything else as shown. Suggesting a kind from a photo is a later idea (1.3) |
| 2026-12-31 | Care library format ([ADR 0003](adr/0003-care-library.md), [#42](https://github.com/kafkade/umbel/issues/42)): the YAML files in this repository are the library, entries keep their WFO id with aliases when botanists rename them, its own versions, only reviewed entries published, as Ed25519-signed `library-vN` releases; after an update, care details show the library version and Today shows one note, never a notification |
