# Contract: the core API (UmbelKit)

What Swift sees through `UmbelKit`: one `actor`, async methods, typed errors. Rust
types come through UniFFI; this is the contract the tests hold, not the generated code.
Ids are lowercase, hyphenated UUID strings at the boundary; dates are `YYYY-MM-DD` in the person's time zone.

## Library lifecycle

| Call | Result | Errors |
| --- | --- | --- |
| `open()` | opens or creates `library.db` with the Keychain key (kafkade-store `Repair::Refuse`: never repairs); creating, or any open that finds none, writes the person row | `wrongKeyOrDamaged`, `damaged`, `needsRepair`, `notEncrypted`, `busy`, `cantWrite`, `unsupportedVersion` (never creates over an existing library) |
| `repair()` | only after `needsRepair`, when the person chooses it: opens with `Repair::AllowIfKeyCheckMatches` | the same errors |
| `close()` | | |

## Plants and places (US1)

- `places() -> [Place]`, `addPlace(name)`, `renamePlace(id, name)`, `reorderPlaces([id])`,
  `removePlace(id)` (`placeNotEmpty` while any plant, archived or not, is in it)
- `plants(includeArchived) -> [PlantSummary]`, `plant(id) -> PlantDetail`
- `addPlant(name, placeId?, speciesId?, photo?, notes?) -> PlantId`: with no `placeId`,
  uses the first place by order, or creates the room "Home" in the same transaction when
  there are none
- `updatePlant(id, changes, lightChanged)`: when the place changes and `lightChanged`,
  also records a `moved` change
- `archivePlant(id)`, `restorePlant(id)`, `deletePlant(id)`
- `searchLibrary(text, limit) -> [LibraryMatch]` (accepted name, the matched name and
  its kind, common names)
- `libraryEntry(speciesId) -> LibraryEntry` (care values, toxicity per animal, sources)
- `careValues(plantId) -> [CareValue]`: the values in use, each marked `yours` or
  `library` with its sources; `setLightGroup(plantId, group?)`,
  `setDrynessTarget(planId, target?)` (nil returns to the library's value)

## Today (US2)

`today(date) -> Today` with sections `due`, `earlier`, `doneToday`, and `nextUp` (the next
date with anything due, for the all-done state); each row:
`plantId`, `planId`, `name`, `place`, `thumbnail`, `reason: Reason`, `mark: RhythmMark`.

`RhythmMark`: `daysSinceWatering`, `windowFrom`, `windowTo`, `firstGuess`, `symptom`:
what the ruler draws.

## Actions (US2, US3)

Each returns an `Outcome { eventIds, before: Schedule, after: Schedule, message: Reason }`
so Swift can show what moved and undo it.

- `checkIn(planId, soil, symptoms, waterNow)`; `waterNow` only with `dryEnough`
- `previewCheckIn(planId, soil, symptoms) -> Schedule`: what a check-in would give, recording
  nothing, so the sheet can name the day ("Still damp → Check again Thursday")
- `done(planId, details?)` for non-watering tasks
- `snooze(planId, until)`
- `skip(planId, reason?)`
- `recordChange(plantId, what, toPlaceId?)`
- `addNote(plantId, text, photo?)`
- `undo(outcome)`: withdraws the outcome's events; returns the restored schedule
- `correct(eventId, day?)`: withdraws and, with a day, records it again on that day with the
  same details, in one session (US6)

## Schedule and history (US4 to US6)

- `schedule(planId) -> Schedule { nextCheckOn, windowFrom, windowTo, rhythmDays, confidence, reason }`
- `rhythmChart(plantId, days) -> DryingChart` (waterings, checks, windows, today)
- `plans(plantId) -> [PlanInfo]` (task, pinned days, active, seasonal)
- `log(plantId, before?, limit) -> [LogEntry]` (newest first; each with its status: current,
  corrected to a day, or removed)
- `photos(plantId) -> [PhotoRef]`, `photo(id, size)`, `addPhoto(plantId, imageData, caption?)`,
  `captionPhoto(id, text)`, `deletePhoto(id)`
- `pinSchedule(planId, days?)` (nil unpins)
- `setSeasonal(plantId, on)`: every plan of the plant
- `setTaskActive(plantId, task, on)`: turns feeding (and later rotate, mist) on or off

## Settings (US5, US7)

- `settings() -> Settings`, `setHemisphere`, `setReminders(on, time)`
- `reminders(from, days) -> [Reminder]` (date, plants): each day with anything due,
  assuming no further actions; the app schedules one notification for each (research R7)
- `reminderRecord()`, `setReminderRecord(record)`: the requests last made (planned or
  scheduled) and `remindedOn`, the latest day one fired

## Reason

A code and its numbers, worded by Swift:

| Code | Example wording |
| --- | --- |
| `checkSoil(daysSinceWatering)` | Check soil: watered 6 days ago |
| `newPlant` | Check soil: a first look at a new plant |
| `firstGuess(daysSinceWatering)` | Check soil: first guess, watered 4 days ago |
| `checkSooner(symptom, soil)` | Check sooner: droopy yesterday, soil was damp |
| `dueSince(date)` | Check soil: due since Saturday |
| `stillDamp(nextOn)` | Still damp: next check Saturday |
| `watered(nextOn)` | Watered: next check about Monday |
| `learned(rhythmDays, checks)` | About every 6 days, learned from 4 checks |
| `seasonal` (modifier) | …later in winter |
| `pinned(days)` | Every 7 days, pinned |
| `checkRoots` | Damp and droopy: check drainage and the roots |
| `notSure` | Not sure: check again tomorrow |
| `snoozed(until)` | Snoozed until Thursday |
| `skipped(nextOn)` | Skipped: next check about Monday |
| `resting` | Feeding paused while it rests |
| `nextUp(date)` | All done. Next check Friday |

## Errors

`UmbelError`: `wrongKeyOrDamaged`, `damaged`, `needsRepair`, `busy`, `cantWrite`, `unsupportedVersion`, `notEncrypted`,
`notFound`, `invalid(field)`, `placeNotEmpty`, `storageFull`, `internal` (a caught panic).
No error carries plant names, notes or keys. Only `needsRepair` offers Repair (which
calls `repair()`); `damaged` and the others explain and keep the library, never
replacing it. `storageFull`: the action didn't happen, and the person is told.

UmbelKit adds its own cases around the Keychain, as `UmbelKitError`: `library(UmbelError)`,
`keyMissing` (the library exists but its key doesn't; nothing is created over it),
`deviceLocked` (not unlocked since starting), `keychain(status)`, `file(code)` and
`notOpen`. The key's Keychain item is named after a 16-byte library id kept, not secret,
in `library.id` beside the library.

## Threading

Every call runs off the main actor on the `UmbelKit` actor; no call is made per frame
or per scroll. Writes are transactions: all or nothing.
