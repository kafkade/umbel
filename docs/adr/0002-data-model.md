# 0002: The data model

**Status**: Accepted (2026-12-29, by the maintainer, as proposed the same day). Issue
[#3](https://github.com/kafkade/umbel/issues/3).

## Context

[ADR 0001](0001-app-architecture.md) puts the records in **`umbel-store`**, on
kafkade-core's `kafkade-store`, and the care schedule in the pure **`umbel-core`**.
This ADR decides what is stored. It has to serve V1-1 to V1-9 now, and leave room for
care for two (1.1), the Watch (1.2), a growing library (1.3) and the garden (1.4)
without a redesign.

Facts it rests on:

- **The local library** is SQLCipher 4 with a raw key from kafkade-core; migrations run
  through `kafkade-store`'s own runner over SQLite's `user_version`; the store reports
  the database's `application_id` ([vault format](https://github.com/kafkade/kafkade-core/blob/main/docs/vault-format.md#local-library)).
- **Sync, later**, sends each device's changes as numbered *batches* in a *stream*; the
  content is the app's, with its own `data_version`, and **"each change inside needs its
  own identity, so that applying it twice does nothing."** Photos travel as encrypted
  files of up to 500 MB in 512,000-byte chunks
  ([sealed records](https://github.com/kafkade/kafkade-core/blob/main/docs/vault-format.md#sealed-record)).
- **Care for two** across two Apple accounts is still a kafkade-core design question
  ([kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48)).
- **The science** ([plant-care-science.md](../research/plant-care-science.md)): reminders
  schedule *checks*; the rhythm must learn from observations ("still damp", "dry
  enough") and waterings, never from lateness, snoozes or skips; moves, repots and new
  light reset confidence; seasons are a weak prior.
- **The library** is CC0, written by umbel, with a source for every value; the
  person's overrides must survive library updates ([care data sources](../research/care-data-sources.md#decisions)).
- **No real data exists** in any kafkade app, so the schema may change freely until
  kafkade-core's Phase 4 makes real data possible.

## Decision

### The shape

```mermaid
erDiagram
    PERSON ||--o{ EVENT : records
    PLACE ||--o{ PLANT : holds
    PLANT ||--o{ CARE_PLAN : "has one per task"
    PLANT ||--o{ EVENT : "has a history of"
    PLANT ||--o{ PHOTO : "has"
    PLANT }o--o| LIBRARY_ENTRY : "is a"
    EVENT }o--o| PHOTO : "may add"
    CARE_PLAN ||--o| SCHEDULE : "is computed into"
```

| ID | Decision | Status |
| --- | --- | --- |
| D-01 | **Two databases.** The person's **library** (`library.db`): every record they create, SQLCipher through `kafkade-store`, never opened without a key. The **care library** (`care-library.db`): the CC0 plant data, read-only, shipped in the app bundle and not encrypted, because it is public and holds nothing about the person. Which plants someone has lives only in the encrypted library. | Accepted |
| D-02 | **History is a log of events, and the rest is state.** Plants, places, care plans and settings are *state*: edited in place. What happened is an append-only list of *events*: never edited, only superseded or withdrawn by a later event. | Accepted |
| D-03 | **Every record has a UUIDv7 id** made on the device, never reused; it orders events by time and survives sync, export and restore. | Accepted |
| D-04 | **Observation and action are separate events.** A check is an event with the soil state; a watering is another. "Dry enough → water now" writes both, linked by a shared `session_id`. Snoozes and skips are events too, but `umbel-core` never learns an interval from them. | Accepted |
| D-05 | **The schedule is computed, never authoritative.** `umbel-core` computes next check, window, learned interval and confidence from the plan, the events, the library entry, the date and the hemisphere; `umbel-store` caches the result in a `schedule` table that can be dropped and rebuilt at any time, and that never syncs. | Accepted |
| D-06 | **Ready for care for two, without building it.** Every state row carries `created_by` and an `hlc` (hybrid logical clock) per row; every event carries `person_id`. The alpha has one person. Merging, later: events are a union (idempotent by id); state fields resolve by HLC, last writer wins; deletions are tombstones. The outbox for sync batches waits for 1.1. | Accepted |
| D-07 | **Photos live inside the encrypted library** as blobs, re-encoded on import to at most 2,048 px on the long side (HEIC, about 0.5 MB), with a 256-px thumbnail, and **with all metadata stripped** (location above all). They sync later as kafkade-core files. | Accepted |
| D-08 | **Time** is stored as UTC milliseconds plus the IANA time zone in effect when it happened; "days since" is counted in local calendar days by `umbel-core`, so travel and daylight saving don't skew the rhythm. | Accepted |
| D-09 | **Overrides never live in the care library.** A plant's own values (pinned interval, dryness target, light group, rest on or off) are columns on its care plan or plant, and they win over the library. A library update replaces `care-library.db` whole; nothing the person entered changes. | Accepted |
| D-10 | **Versions are independent.** The library's schema uses `kafkade-store`'s migrations over `user_version`, with `application_id` set to umbel's own constant; the care library has its own `library_version`; sync batches will carry their own `data_version`. None follows the app version. | Accepted |
| D-11 | **Deleting:** archiving a plant hides it and keeps its history; deleting it removes the plant, its plans, events and photos (a tombstone once sync exists). Delete everything is kafkade-core's (Phase 2). | Accepted |
| D-12 | **The widget and Watch snapshot** ([ADR 0001](0001-app-architecture.md) D-09) holds only what they show (today's checks: plant name, place, reason, thumbnail), written to the App Group with complete file protection through `KafkadeProtection`, and removed by delete everything. Designed in 1.2. | Accepted |

### The tables

The person's library (encrypted). Columns are the essentials; `umbel-store`'s
migrations and spec 001 fill in the rest.

| Table | Key columns |
| --- | --- |
| `person` | `id`, `display_name`, `is_me`, `hlc` |
| `place` | `id`, `name`, `kind` (`room`; later `bed`, `container`), `sort`, `archived_at`, `created_by`, `hlc` |
| `plant` | `id`, `name`, `place_id`, `species_id` (accepted WFO id, nullable), `cover_photo_id`, `acquired_on`, `archived_at`, `notes`, own overrides (`light_group`), `created_by`, `hlc` |
| `care_plan` | `id`, `plant_id`, `task` (`water`, `fertilise`, `root_check`, `rotate`, `mist` for air plants only, `custom`), `mode` (`learned`, `pinned`), `pinned_days`, overrides (`dryness_target`, `rest`), `seasonal` (on or off), `active`, `created_by`, `hlc` |
| `event` | `id`, `plant_id`, `task`, `kind`, `occurred_at`, `tz`, `person_id`, `session_id`, `supersedes_id`, payload (below) |
| `photo` | `id`, `plant_id`, `taken_at`, `tz`, `image` (blob), `thumb` (blob), `width`, `height`, `caption`, `created_by`, `hlc` |
| `setting` | `key`, `value`, `hlc`: hemisphere, reminder time, units |
| `schedule` | cache only: `plan_id`, `next_check_on`, `window_from`, `window_to`, `interval_days`, `confidence`, `explanation`, `computed_at` |

Event kinds and their payload:

| `kind` | Payload | Teaches the rhythm? |
| --- | --- | --- |
| `check` | `soil` (`dry_enough`, `still_damp`, `not_sure`), `symptoms` (`droopy`, `yellow_leaves`, `brown_tips`, `pests`) | Yes, within one drying cycle |
| `done` | the task's details (fertiliser `kind` and `strength` for feeding) | Yes, a watering starts a cycle |
| `snooze` | `until` | No |
| `skip` | `reason` (optional) | No |
| `change` | `what` (`moved`, `repotted`, `new_light`), `to_place_id` | Resets confidence |
| `note` | `text`, optional `photo_id` | No |
| `withdraw` | (the event it withdraws is `supersedes_id`) | Removes that event's effect |

A correction is a new event that supersedes the old one; the log is never rewritten, so
sync, undo and export stay simple.

The care library (bundled, read-only, CC0):

| Table | Key columns |
| --- | --- |
| `meta` | `library_version`, `built_on`, `licence` |
| `entry` | `species_id` (accepted WFO id), `accepted_name`, rank, values: `light_group`, `dryness_target`, `humidity_note`, `temperature_min_c`, `rest`, `first_check_days` (heuristic band) |
| `name` | `species_id`, `name`, `kind` (`synonym`, `common`, `trade`), `lang` |
| `toxicity` | `species_id`, `animal` (`cat`, `dog`, `human`), `status` (`toxic`, `non_toxic`, `unknown`), `part`, `effects`, `serious` |
| `source` | `species_id`, `field`, `citation`, `url`, `accessed_on`, `evidence`, `reviewed_by`, `reviewed_on` |

Its format and update path are [#42](https://github.com/kafkade/umbel/issues/42)'s; this
ADR only fixes that it is a separate, read-only database keyed by WFO id.

## Consequences

- The rhythm can be recomputed from history at any time, so a better algorithm in a later
  release improves every plant's schedule without a migration.
- Undo is cheap: withdraw the event, recompute.
- Export ([#24](https://github.com/kafkade/umbel/issues/24)) is a straight dump: state
  tables to JSON and CSV, events in order, photos as files.
- Sync and care for two need an outbox and the merge rules above, but no new identity
  scheme and no rewrite of history.
- Photos make the library grow: about 0.5 MB each. Two hundred photos is about 100 MB,
  well inside SQLite's limits, and backups (Phase 2) carry them.
- The care library ships unencrypted in the app bundle; that is safe only while it holds
  public data, so nothing personal may ever be written to it.

## Alternatives considered

- **Store the schedule** (next date on the plan, updated in place): simpler reads, but
  history and schedule drift apart, every algorithm change needs a migration, and two
  people's edits conflict. Rejected; the cache in D-05 gives the same speed.
- **Photos as separate files** with iOS file protection: smaller database, but they
  wouldn't be encrypted by umbel's key, against AGENTS.md constraint 3. Revisit if
  kafkade-core adds encrypted files on disk.
- **One database** with the care library inside the encrypted library: every library
  update would become a migration of the person's data, and overrides would mix with
  library values.
- **Full event sourcing** (state also as events): more uniform, but plain state rows are
  easier to read, migrate and export, and the history that matters is already a log.

## Follow-ups

- Spec 001 ([#1](https://github.com/kafkade/umbel/issues/1)) fills in the columns and the
  first migration.
- The care library's format and updates: [#42](https://github.com/kafkade/umbel/issues/42).
- The sync outbox and merge rules: milestone 1.1, with
  [kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48).
