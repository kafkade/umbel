# Data model: first run

Spec 002 adds one setting to the person's encrypted library and one read-only table to
`umbel-core`. Everything else is [spec 001's data model](../001-v1-daily-care/data-model.md).

## setting `first_run` (new key)

The `setting` table is unchanged (`key` TEXT PK, `value` TEXT, `hlc`); this adds a key.

| Value | Written when | Meaning |
| --- | --- | --- |
| `started` | The person confirms the hemisphere in the first run; in the same transaction as `hemisphere` | The first run is under way |
| `done` | The person adds their first plant, or chooses "Not now" | The first run is finished |
| (absent) | A new library, or one made before this feature | See the rule below |

- **Validation**: only `started` or `done`; anything else is refused like any other
  setting value (`SettingKey::check`).
- **Transitions**: absent → `started` → `done`, or absent → `done` (a library whose
  hemisphere was already set). `done` is never written back to `started`; the store
  refuses `started` when the value is `done`.
- **Migration**: the `setting` table's key check (migration step 1) gains `first_run`.
  Step 1 is unreleased, so it's changed in place and its fingerprint updated; the schema
  version stays 1 (maintainer, 2027-01-01). Libraries made before this change keep the
  old check, but they have a hemisphere, so they count as finished and never write
  `first_run`.
- **Sync (1.1)**: like every setting, the row carries an `hlc`; a later `done` wins, and
  nothing writes `started` after `done`.

### When the first run is finished

Computed in `umbel-core` (`first_run_finished`), never stored as such:

| `first_run` | Hemisphere chosen | Any plant (active or archived) | Finished |
| --- | --- | --- | --- |
| `done` | any | any | yes |
| `started` | any | yes | yes (the `done` write was lost after the first plant) |
| `started` | any | no | no |
| absent | yes | any | yes (a library from before this feature) |
| absent | no | yes | yes (a fixture or damaged library; the hemisphere is asked alone) |
| absent | no | no | no (a new library) |

When the first run isn't finished, the app always starts it from the welcome; a
hemisphere already saved is preselected as the person's own choice (spec edge case "the
app is closed partway").

## Region hemispheres (new, in `umbel-core`)

A read-only table compiled into `umbel-core`: ISO 3166-1 alpha-2 code → `north` or
`south`, for every country and territory that is at least 90% on one side of the
equator ([research R3](research.md#r3-the-hemisphere-suggested-by-the-region-setting)).

- **Lookup**: `suggested_hemisphere(region)` takes the region code the device reports
  (upper-cased) and returns `north`, `south` or nothing. Codes across the equator, world
  regions (`001`, `150`, `419`), unknown codes and an empty code return nothing.
- **Nothing personal**: the table is public geography; the region code passed in is
  never stored.
- **Source**: measured from Natural Earth (public domain), credited in a comment beside
  the table and in research R3.

## Settings (FFI record, changed)

`Settings` gains `first_run_finished: bool`. Spec 001's fields (`hemisphere`,
`reminders_on`, `reminder_time`) are unchanged. See
[contracts/core-api.md](contracts/core-api.md).

## Fixtures (debug builds)

`today-mixed`, `care-due`, `twenty-plants` and `two-hundred-plants` set `hemisphere` to
`north` and `first_run` to `done`, so a fixture library opens on Today as it does now.
