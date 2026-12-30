# Data model: v1: daily care

Implements [ADR 0002](../../docs/adr/0002-data-model.md) for the alpha. Types are
SQLite's; ids are UUIDv7 stored as 16-byte blobs; times are UTC milliseconds
(`INTEGER`) plus an IANA time zone (`TEXT`); `hlc` is a 64-bit hybrid logical clock.
`created_by` is the person's id. At the boundary (UniFFI, Swift) ids are lowercase,
hyphenated UUID strings.

## The person's library (`library.db`, encrypted)

kafkade-store's migration runner marks the file as umbel's in `application_id` (from the
migration set's name, `umbel-library`) and keeps the last step in `user_version`; migration
step 1 creates everything below. Foreign keys on.

### person

| Column | Type | Rules |
| --- | --- | --- |
| `id` | BLOB PK | |
| `display_name` | TEXT | 1–60 characters |
| `is_me` | INTEGER | exactly one row with 1 in the alpha |
| `hlc` | INTEGER | |

The person row ("Me", `is_me` 1) is created when the library is first opened, in its own
transaction right after migrating, and again by any open that finds none, so a library
interrupted between the two still gains exactly one.

### place

| Column | Type | Rules |
| --- | --- | --- |
| `id` | BLOB PK | |
| `name` | TEXT | 1–40 characters, unique among unarchived places |
| `kind` | TEXT | `room` in the alpha |
| `sort` | INTEGER | |
| `archived_at` | INTEGER NULL | |
| `created_by`, `hlc` | BLOB, INTEGER | |

A place can't be removed while any plant, archived or not, is in it (FR-003). The alpha
doesn't archive places; `archived_at` is kept for later and stays null. Adding a plant when no place exists creates the room "Home" in the same
transaction (spec US1.1).

### plant

| Column | Type | Rules |
| --- | --- | --- |
| `id` | BLOB PK | |
| `name` | TEXT | 1–60 characters, required (FR-001) |
| `place_id` | BLOB FK place | required |
| `species_id` | TEXT NULL | an accepted WFO id from the care library |
| `cover_photo_id` | BLOB NULL FK photo | |
| `light_group` | TEXT NULL | override: `low`, `medium`, `high` |
| `notes` | TEXT NULL | free text from the plant form; dated notes are `note` events |
| `archived_at` | INTEGER NULL | archived plants leave Today and lists (FR-002) |
| `created_by`, `hlc` | | |

### care_plan

| Column | Type | Rules |
| --- | --- | --- |
| `id` | BLOB PK | |
| `plant_id` | BLOB FK plant ON DELETE CASCADE | unique with `task` |
| `task` | TEXT | `water`, `fertilise`, `root_check`, `rotate`, `mist` |
| `mode` | TEXT | `learned` or `pinned` |
| `pinned_days` | INTEGER NULL | 1–365, required when `pinned` |
| `dryness_target` | TEXT NULL | override: `top`, `half`, `full` |
| `seasonal` | INTEGER | 1 by default; the same on every plan of a plant (FR-023) |
| `started_on` | TEXT | `YYYY-MM-DD`, local: the day the plan was created or last turned on; the schedule's anchor |
| `active` | INTEGER | 1 or 0; `fertilise` starts at 0 |
| `created_by`, `hlc` | | |

A new plant gets an active `water` plan (learned) and a `root_check` plan (pinned, 180
days); `fertilise` (pinned 21 days, paused in rest) is added inactive and starts when the
person turns it on. Seasons are switched per plant: every plan of the plant shares
`seasonal`, and a new plan copies the water plan's value. Off means no seasonal change
to intervals and no feeding rest. A plant's own values (`Plant.light_group`,
`CarePlan.dryness_target`, `CarePlan.pinned_days`) win over the library (FR-029).

### event

| Column | Type | Rules |
| --- | --- | --- |
| `id` | BLOB PK | UUIDv7; order of the log |
| `plant_id` | BLOB FK plant ON DELETE CASCADE | |
| `task` | TEXT NULL | null for `change` and `note` |
| `kind` | TEXT | `check`, `done`, `snooze`, `skip`, `change`, `note`, `withdraw` |
| `occurred_at`, `tz` | INTEGER, TEXT | |
| `person_id` | BLOB FK person | |
| `session_id` | BLOB NULL | links a check and the watering it led to (FR-011) |
| `supersedes_id` | BLOB NULL FK event | for `withdraw` and corrections (FR-025) |
| `payload` | TEXT | JSON, by kind (below) |

Never updated or deleted except with its plant. Payloads:

- `check`: `{"soil": "dry_enough"|"still_damp"|"not_sure", "symptoms": [...]}`
- `done`: `{}` or, for `fertilise`, `{"product": "liquid"|"slow_release", "strength": "half"|"quarter"|"label"}`
- `snooze`: `{"until": "YYYY-MM-DD"}`
- `skip`: `{"reason": "…"}` (optional)
- `change`: `{"what": "moved"|"repotted"|"new_light", "to_place_id": "…"}`; changing a
  plant's place records `moved` only when the person says its light changed (FR-002)
- `note`: `{"text": "…", "photo_id": "…"}`

A correction is a `withdraw` of the wrong event followed by the right one in the same
transaction.

### photo

| Column | Type | Rules |
| --- | --- | --- |
| `id` | BLOB PK | |
| `plant_id` | BLOB FK plant ON DELETE CASCADE | |
| `taken_at`, `tz` | | from the image's capture time, then discarded with its metadata |
| `image`, `thumb` | BLOB | HEIC, ≤ 2,048 px and 256 px, no metadata (FR-004) |
| `width`, `height` | INTEGER | |
| `caption` | TEXT NULL | |
| `created_by`, `hlc` | | |

### setting

`key` TEXT PK, `value` TEXT, `hlc`. Keys and their values: `hemisphere` (`north`,
`south`; chosen at first launch), `reminders` (`on`, `off`; `off` by default),
`reminder_time` (`HH:MM`, 24-hour; `09:00` by default), `reminder_requests` (JSON
list of `YYYY-MM-DD HH:MM` with `planned` or `scheduled`: the set last scheduled) and `reminded_on` (`YYYY-MM-DD`: the
latest day a reminder fired); research R7. Notifications never carry plant
names (spec amendment), so there's no setting for them.

### schedule (cache, rebuildable)

| Column | Type |
| --- | --- |
| `plan_id` | BLOB PK FK care_plan ON DELETE CASCADE |
| `next_check_on` | TEXT (`YYYY-MM-DD`, local) |
| `window_from`, `window_to` | TEXT |
| `rhythm_days` | REAL |
| `confidence` | TEXT (`first_guess`, `learning`, `learned`, `pinned`) |
| `reason` | TEXT (JSON: code and numbers) |
| `algorithm` | INTEGER (bumped when the engine changes; stale rows are recomputed) |
| `computed_at` | INTEGER |

## State and transitions

```mermaid
stateDiagram-v2
    [*] --> NotDue
    NotDue --> Due: next_check_on reached
    Due --> Earlier: day passes
    Due --> NotDue: check in / skip
    Earlier --> NotDue: check in / skip
    Due --> Snoozed: snooze
    Earlier --> Snoozed: snooze
    Snoozed --> Due: until reached
    NotDue --> Due: symptom recorded (check tomorrow)
```

Undo writes a `withdraw` for every event of the action (for example a check and the
watering it led to) in one transaction and recomputes; the plan returns to its previous
state exactly (FR-009, SC-003).

## The care library (`care-library.db`, bundled, read-only)

| Table | Columns |
| --- | --- |
| `meta` | `library_version`, `built_on`, `licence` (`CC0-1.0`), `wfo_release` |
| `entry` | `species_id` PK, `accepted_name`, `rank`, `light_group`, `dryness_target`, `first_check_min`, `first_check_max`, `recheck_min`, `recheck_max`, `min_days`, `max_days`, `rest` (`none`, `winter`), `humidity_note`, `temperature_min_c` |
| `name` | `species_id`, `name`, `kind` (`accepted`, `synonym`, `common`, `trade`), `lang`; index on lower-cased `name` |
| `toxicity` | `species_id`, `animal` (`cat`, `dog`, `human`), `status` (`toxic`, `non_toxic`, `unknown`), `part`, `effects`, `serious` |
| `source` | `species_id`, `field`, `citation`, `url`, `accessed_on`, `evidence`, `reviewed_on` |

Built by `crates/build-library` from `library/*.yaml`; the alpha covers the 50 benchmark
plants (FR-027). A plant without a `species_id` uses the general entry: `species_id` `general`, written
from `library/general.yaml`, the one entry exempt from the WFO id check.

## Names that differ from ADR 0002

| ADR 0002 | Here | Note |
| --- | --- | --- |
| `schedule.interval_days` | `Schedule.rhythm_days` | same meaning |
| `schedule.explanation` | `Schedule.reason` | a code and numbers, worded by Swift |
| fertiliser `kind` in a `done` payload | `product` | avoids clashing with `Event.kind` |
| `plant.acquired_on` | — | deferred; not in the alpha |
| rest on or off override | `CarePlan.seasonal` | seasons off also turns off the feeding rest |
| UUIDv7 id on every record | `setting` keyed by `key` | settings are one row per key |
| `created_by` on every state record | `person` has none | the person row is created with the library |
| ids and `hlc` on every record | `schedule` has neither | a derived cache, rebuilt from history |
| settings units | — | deferred; the alpha uses °C and cm |
