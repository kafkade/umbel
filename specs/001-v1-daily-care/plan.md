# Implementation Plan: v1: daily care

**Branch**: `001-v1-daily-care` | **Date**: 2026-12-29 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-v1-daily-care/spec.md`

## Summary

Build the alpha: a SwiftUI app for iPhone (one multiplatform target) over a pure Rust
core and a Rust store on kafkade-core, as [ADR 0001](../../docs/adr/0001-app-architecture.md)
and [ADR 0002](../../docs/adr/0002-data-model.md) decided. `umbel-core` computes every
schedule deterministically from history (research R4, the spec's D1–D3); `umbel-store`
keeps plants, plans, an append-only event log and photos in an encrypted library; a
read-only CC0 care library of 50 plants ships in the app; SwiftUI implements the
[chosen design](../../docs/design/README.md). No network, no account.

## Technical Context

**Language/Version**: Swift 6 (language mode 6), Rust 1.100.1

**Primary Dependencies**: SwiftUI, Image I/O, UserNotifications; kafkade-core `v0.2.2`
(`kafkade-store`, `kafkade-crypt`, `KafkadeKeychain`, `KafkadeProtection`,
`KafkadeTestSupport`, `kafkade-testkit`); UniFFI 0.33; rusqlite 0.44 with SQLCipher;
`uuid` (v7), `serde`/`serde_json`, `chrono` and `chrono-tz` (local days from UTC and the IANA zone, rules compiled in), `proptest` (dev)

**Storage**: `library.db` (SQLCipher 4 through `kafkade-store`, key in the Keychain);
`care-library.db` (plain SQLite, read-only, bundled, public data only)

**Testing**: `cargo test` with proptest (core and store, Linux and macOS); Swift Testing
(UmbelKit, app unit tests); XCTest UI tests on a dedicated simulator

**Target Platform**: iOS 26 (alpha on the maintainer's iPhone); the same target builds
for macOS 26 and iPadOS 26 without their own layouts

**Project Type**: mobile app with a Rust core (XcodeGen project, Cargo workspace)

**Performance Goals**: with fixture `two-hundred-plants` (200 plants, two years of
events, one plant with 50 photos) on the maintainer's iPhone: Today interactive within
400 ms of launch with a valid cache; the 50-photo plant's page within 500 ms of the tap;
no call into Rust per frame

**Constraints**: offline only; encrypted at rest; no location; at most one notification
a day; Dynamic Type to the largest sizes; light and dark

**Scale/Scope**: up to about 200 plants and two years of history; 7 user stories,
37 requirements; about 8 screens (Today, check-in, plant page, add/edit plant, places,
log, photo viewer, settings)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
| --- | --- | --- |
| I. AGENTS.md governs | Plan follows the product constraints, architecture boundaries, Git policy | Pass |
| II. Product truth and scope | Cites V1-1 to V1-9; stays in the alpha's scope; out-of-scope list kept from the spec | Pass |
| III. Maintainer approval gates | Spec accepted (and amended) and plan approved 2026-12-29; implementation not authorized | Pass |
| IV. Evidence over claims | Every FR and SC has a named check below; results start Pending | Pass |
| V. Git and tracker boundaries | Agents stage and propose commits; no issues changed by this plan | Pass |
| VI. Specs are not releases | Implementation adds Unreleased entries; the alpha release is #21's | Pass |
| Constraint 3: private, kafkade-core only | Storage and keys only through kafkade-core; no umbel crypto | Pass |
| Constraint 6: no copied code or data | Scripts and code written new; beret is a model, not a source | Pass |

Re-checked after Phase 1: still passes; no violations, so no complexity tracking.

## Project Structure

### Documentation (this feature)

```text
specs/001-v1-daily-care/
├── spec.md
├── plan.md              # this file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   └── core-api.md      # Phase 1: what Swift sees
├── checklists/
│   └── requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                      # workspace
rust-toolchain.toml
crates/
├── umbel-core/                 # pure: schedule, reasons, library lookups, reminders
│   ├── src/
│   └── tests/histories/        # recorded histories replayed by property tests
├── umbel-store/                # library.db on kafkade-store; care-library.db reader
├── umbel-ffi/                  # UniFFI exports
└── build-library/              # tool: library/*.yaml -> care-library.db
library/                        # one reviewed YAML file per plant (CC0, sourced)
apple/
├── project.yml                 # XcodeGen: target umbel (iOS 26, macOS 26), tests
├── Config/                     # xcconfigs; Local.xcconfig ignored
├── UmbelKit/                   # Swift package: bindings behind one actor
├── umbel/                      # the app: App, Today, CheckIn, Plants, Settings, Reminders, Design, Debug (debug builds only)
├── umbelTests/                 # Swift Testing
└── umbelUITests/               # XCTest UI tests
scripts/                        # check-rust, build-library, build-umbelkit, test-umbelkit, test-app, test-ui
```

**Structure Decision**: a Cargo workspace beside an XcodeGen app, as ADR 0001 laid out,
plus `crates/build-library` and `library/` for the care library (research R5).

## Architecture decisions

- [ADR 0001](../../docs/adr/0001-app-architecture.md) (accepted) and
  [ADR 0002](../../docs/adr/0002-data-model.md) (accepted) govern this plan.
- No new ADR proposed. The care library's long-term format and update path are #42's;
  the alpha's YAML-to-SQLite build (research R5) is an implementation choice that #42
  may replace.

## Data, security, and recovery design *(mandatory)*

- **Migrations and compatibility**: `library.db` starts at migration step 1
  ([data model](data-model.md)); later steps through `kafkade-store`'s runner over
  `user_version`. No existing data (test data only until kafkade-core's Phase 4). The
  `schedule` cache carries an `algorithm` number; a change recomputes it, never migrates
  it. `care-library.db` is replaced whole; overrides live in the person's library.
- **Failure and interruption handling**: every action is one transaction; a crash leaves
  it applied or not. `create` builds under a temporary name and only then appears;
  `open` never creates over an existing library, and its outcomes (wrong key or damage,
  needs repair, unsupported version) each have a screen that offers only what
  kafkade-core allows. Photo import finishes processing before the transaction starts.
- **Security boundaries**: the database key is random, in a non-synchronizable Keychain
  item via `KafkadeKeychain`, passed to Rust as bytes, wiped after use, never logged.
  Only ids, dates and codes cross into errors and logs. Photos lose all metadata before
  they reach Rust. The care library holds public data only; nothing personal is written
  to it.
- **Unchanged guarantees**: no network, no account, no analytics; nothing in the repo
  holds personal data or signing material. Notifications carry a count, never plant
  names (spec amendment).

## Verification *(mandatory)*

| Criterion | Command or procedure | Result | Evidence |
| --- | --- | --- | --- |
| FR-001 | UI test `PlantFormUITests.testAddWithNameOnly`; `cargo test -p umbel-store --test plants add_name_only_creates_home` | Pass | `PlantFormUITests.testAddWithNameOnly`; `cargo test -p umbel-store --test plants` |
| FR-002 | `cargo test -p umbel-store --test plants` (`archive_restore`, `delete_cascades`, `move_with_light_change_records_moved`); UI test confirm-to-delete | Pass | `cargo test -p umbel-store --test plants`; `PlantFormUITests.testArchiveAndDeleteAskFirst`, `testMovingAsksWhetherTheLightChanged`; `CoverageUITests.testArchivedPlantsCanBeShownAndRestored` |
| FR-003 | `cargo test -p umbel-store --test plants remove_place_not_empty` (archived plants included) | Pass | `cargo test -p umbel-store --test plants`; `CoverageUITests.testRoomsAddRenameAndRemove` |
| FR-004 | UmbelKit test `photoHasNoMetadata` (reads the stored blob, asserts no EXIF/GPS/TIFF/XMP) | Pass | UmbelKit `PhotoTests.storedPhotosHaveNoMetadataAndAreSmall` |
| FR-005 | UI test `TodayUITests.testSections` with fixture `today-mixed` | Pass | `TodayUITests.testSectionsAndOverdueStyling`; core `today` tests; store `a_new_plant_is_on_today_at_once` |
| FR-006 | `cargo test -p umbel-core --test today reasons_never_water_without_check` | Pass | `cargo test -p umbel-core --test today reasons_never_water_without_check` |
| FR-007 | UI test `TodayUITests.testOverdueStyling`; review: no red, no counts, no streaks | Pass | `TodayUITests.testSectionsAndOverdueStyling` (no "overdue", "late", "missed", "!"); Earlier uses the same ink as Due |
| FR-008 | UI tests for swipe and the non-swipe route; VoiceOver custom actions | Pass | `TodayUITests` swipe and row-menu tests; custom actions set on every row (XCTest can't invoke them; manual VoiceOver Blocked until the device runs) |
| FR-009 | `cargo test -p umbel-core undo_restores_exactly`; UI test toast + Undo | Pass | `cargo test -p umbel-core --test undo`; `TodayUITests.testSwipeToSnoozeThenUndo`; `CheckInUITests.testChoices` (undo of a check and its watering) |
| FR-010 | UI test `CheckInUITests.testChoices` | Pass | `CheckInUITests.testChoices` |
| FR-011 | `cargo test -p umbel-core dry_enough_records_check_and_watering` | Pass | `cargo test -p umbel-core --test checkin dry_enough_records_check_and_watering`; store `undo_check_and_watering_after_reopen` |
| FR-012 | `cargo test -p umbel-core still_damp_recheck`, `not_sure_tomorrow` | Pass | `cargo test -p umbel-core --test checkin` (`still_damp_recheck`, `second_still_damp_uses_recheck_max`, `not_sure_tomorrow`) |
| FR-013 | `cargo test -p umbel-core symptom_brings_forward_never_waters` | Pass | `cargo test -p umbel-core --test checkin` (`symptom_brings_forward_never_waters`, `a_symptom_with_a_watering_checks_tomorrow`); `CheckInUITests.testDroopyWithDampSoilShowsTheRootsAdvice` |
| FR-014 | `cargo test -p umbel-core every_change_has_reason`; undo as FR-009 | Pass | `cargo test -p umbel-core --test checkin every_change_has_reason`; undo as FR-009 |
| FR-015 | `cargo test -p umbel-core first_guess_from_entry` | Pass | `cargo test -p umbel-core --test rhythm first_guess_from_entry`; `tests/histories/` |
| FR-016 | Property test `snoozes_skips_late_never_lengthen` | Pass | `cargo test -p umbel-core --test rhythm snoozes_skips_late_never_lengthen`; history `snoozes-and-skips` |
| FR-017 | Property test `rhythm_within_limits_and_gradual` | Pass | `cargo test -p umbel-core --test rhythm rhythm_within_limits_and_gradual` |
| FR-018 | Property test `pinned_never_changes` | Pass | `cargo test -p umbel-core --test rhythm` (`pinned_never_changes`, `pinned_one_off_dates`); `PlantPageUITests.testPinAndUnpin` |
| FR-019 | `cargo test -p umbel-core change_resets_confidence` | Pass | `cargo test -p umbel-core --test rhythm` (`change_resets_confidence`, `change_caps_next_check`); histories `a-move`, `a-repot`; `PlantPageUITests.testRecordChanges` |
| FR-020 | Property test `deterministic_recompute` | Pass | `cargo test -p umbel-core --test rhythm deterministic_recompute`; `--test undo deterministic` |
| FR-021 | Review: no location permission in Info.plist; `cargo test -p umbel-core hemispheres_mirror` | Pass | No location keys or code (review, 2026-12-30); `cargo test -p umbel-core --test seasons hemispheres_mirror`; `LaunchUITests` |
| FR-022 | `cargo test -p umbel-core seasons_modest_no_double_count`, `fertilise_paused_in_rest` | Pass | `cargo test -p umbel-core --test seasons` (`seasons_modest_no_double_count`, `fertilise_paused_in_rest`); no library entry rests yet |
| FR-023 | `cargo test -p umbel-core seasonal_off` | Pass | `cargo test -p umbel-core --test seasons seasonal_off`; store `seasons_and_switches`; `SeasonsUITests.testSeasonsOff` |
| FR-024 | UmbelKit test `logNewestFirst` | Pass | UmbelKit `HistoryTests.logNewestFirst`; `cargo test -p umbel-core --test history` |
| FR-025 | `cargo test -p umbel-core correction_supersedes` | Pass | `cargo test -p umbel-core --test history correction_supersedes`; store `notes_and_corrections`; `PhotoTimelineUITests.testNoteAndCorrections` |
| FR-026 | UI test `PhotoTimelineUITests` | Pass | `PhotoTimelineUITests` (`testTimelineAndCaption`, `testAddAPhoto`) |
| FR-027 | `bash scripts/build-library.sh` validates 50 benchmark plants and name lookups | Pass | All 50 benchmark plants have entries, every value sourced and reviewed; the build validates all 51 with the general entry, and a library test finds each of the 50 by the name it is sold under (2026-12-31) |
| FR-028 | Library validation: every value has a source; toxicity per animal; UI shows vet link | Pass | `bash scripts/build-library.sh` (every value sourced, toxicity per animal); `PlantFormUITests.testAddFromTheLibraryShowsItsCare` (vet links) |
| FR-029 | UmbelKit test `overridesSurviveLibraryUpdate` (swap the library file) | Pass | UmbelKit `OverrideTests.overridesSurviveLibraryUpdate`; `CoverageUITests.testYourValuesAreMarkedAndCanBeReset` |
| FR-030 | Covered by V1-9 offline run | Partial | No networking code (review, 2026-12-30); the offline run is Blocked until the device runs |
| FR-031 | UI test `ReminderUITests.testNoPromptUntilOn` | Pass | `ReminderUITests.testNoPromptUntilOn`, `testTheChosenTimeIsKept` |
| FR-032 | `cargo test -p umbel-core reminders_fortnight`, `reminders_without_launch`; on-device check (Blocked until run) | Partial | `cargo test -p umbel-core --test reminders`; `ReminderSchedulerTests` (6); `ReminderDeliveryUITests` on the simulator: one reminder with the app closed, a count and no name, none after a time change (iPhone 17 Pro simulator, iOS 26.5, Debug build, 2026-12-31); on-device delivery Blocked until run |
| FR-033 | Offline run (network link conditioner 100% loss); review: no networking code or SDKs | Partial | Review: no networking code, SDKs or ATS keys in Swift, Rust or the project (2026-12-30); `scripts/check-no-network.sh` in CI: the Release build links no networking framework and imports no networking API (2026-12-31); 100%-loss run Blocked until the device runs |
| FR-034 | kafkade-testkit plaintext scanner over the container; open without key fails | Pass | Simulator scan with `today-mixed`: no plant or room name in plaintext in the container (2026-12-30); `scripts/privacy-scan.sh` repeats it with random markers in a room, a plant, its notes and a note, reminders on: none in the container or the notification store (2026-12-31); UmbelKit `LifecycleTests.aWrongKeyIsRefusedAndNothingChanges` |
| FR-035 | Plaintext scanner over logs and caches; review of log calls | Pass | App logs carry no plant or room names (only XCTest's automation logs them during UI tests); reminder bodies are counts (`ReminderSchedulerTests`). `scripts/privacy-scan.sh` (2026-12-31): umbel's own code logs nothing; no marker in any framework's Default, Error or Fault messages. iOS's accessibility runtime logs screen titles and VoiceOver announcements, plant names included, at Info, which stays in memory; out of the scan's scope by the maintainer's decision (2026-12-31) |
| FR-036 | Manual: VoiceOver, AX XXXL, Reduce Motion, light and dark on every screen | Partial | `ScreensUITests` (light, dark, AX5) and audits on every screen; Reduce Motion: toasts cross-fade; manual VoiceOver Blocked until the device runs |
| FR-037 | Review against DESIGN.md; UI test reads state labels | Pass | Review against DESIGN.md; state marks have shapes (`StateMark`); `docs/design/screens/` |
| SC-001 | Timed run by the maintainer on device (quickstart SC-001) | Blocked | `FlowUITests.testFirstPlantFromTheLibrary`: 6 steps, 11.8 s automated (iPhone 17 Pro simulator, iOS 26.5, Debug build, 2026-12-31); the timed run by a person waits for the device (T084) |
| SC-002 | Timed morning round with fixture `twenty-plants` (quickstart SC-002) | Blocked | `FlowUITests.testMorningRound`: 5 plants, 15 steps, 33.5 s automated (iPhone 17 Pro simulator, iOS 26.5, Debug build, 2026-12-31); the timed run by a person waits for the device (T084) |
| SC-003 | Property test `deterministic_recompute` and `undo_restores_exactly` | Pass | `--test rhythm deterministic_recompute`; `--test undo undo_restores_exactly` |
| SC-004 | Property tests FR-016, FR-017 | Pass | Property tests for FR-016 and FR-017 |
| SC-005 | `cargo test -p umbel-core reminders_fortnight`, `reminders_without_launch`; on-device check | Partial | `cargo test -p umbel-core --test reminders`; `ReminderSchedulerTests`; `ReminderDeliveryUITests` on the simulator (one day, with the app closed); on-device check Blocked |
| SC-006 | Manual accessibility pass, contrast checked with the token table | Partial | Token contrast in `DesignTests`; audits light, dark and AX5; manual pass Blocked until the device runs |
| SC-007 | Fixture `two-hundred-plants`: Instruments time to interactive on device | Blocked | Simulator baseline, `PerformanceUITests` (5 runs each, iPhone 17 Pro simulator, iOS 26.5, Debug build, 2026-12-31): launch to first responsive frame 1.03 s; launch to Today with its count 3.19 s and the tap to the 50-photo page 2.22 s, both including XCUITest's own waits. Not comparable with the 400 ms and 500 ms targets; device timing (T082) |
| SC-008 | Offline run and plaintext scanner | Partial | Plaintext scan passed, repeatable with `scripts/privacy-scan.sh`; `scripts/check-no-network.sh` passes in CI; offline run Blocked |
| SC-009 | Two weeks of daily use with test data (task T085); sign-off in #20 | Blocked | Two weeks of daily use (T085) |

## Revisions

### 2026-12-29: after `/speckit-analyze` (accepted by the maintainer)

An independent analysis (GPT-6.2 Sol, checked against the files) found 39 issues.
Accepted resolutions:

- **Design**: one batch of mockups for every screen not yet mocked (plant list, places,
  add and edit, care details and your values, care log, photo timeline, done sheet,
  settings, first launch, error screens), so they can be chosen together and stay
  cohesive. No such screen is built before the choice is recorded in `docs/design/`.
  Accessibility (VoiceOver, Dynamic Type, Reduce Motion, light and dark) is part of each
  screen's task; the final pass is a regression check.
- **Reminders** (research R7): one notification for each day with something due over
  the next 28 days, projected assuming no actions, rebuilt at launch, after every change
  and on a time-zone or reminder-time change. Counts only, no plant names (spec
  amendment).
- **Moving a plant**: changing its place asks whether its light changed (yes by
  default); if so it records `moved` (spec FR-002).
- **A name-only plant on an empty library** goes to a new room "Home" (spec US1.1).
- **Schedule rules** (research R4): anchors, rounding, confidence steps, `recheck_max`
  for a second "still damp", precedence, pinned plans, seasons off.
- **Data model**: person row created with the library; places can't be removed while
  any plant is in them and aren't archived in the alpha; seasons per plant; feeding
  starts inactive; undo withdraws every event of an action; settings values; ids at the
  boundary; names that differ from ADR 0002.
- **Contract**: optional place on `addPlant`; `lightChanged`; care values with
  overrides; `setSeasonal(plantId)`; `setTaskActive`; `reminders(from, days)`; new
  reason codes; lifecycle errors aligned; `nextUp` for all-done.
- **Boundaries**: library matching, ranking and the values in use are pure
  `umbel-core` logic over records the store fetches (AGENTS.md "Architecture
  boundaries").
- **Process**: stage and propose a commit after each task, then stop; issue checklists
  change only when the maintainer asks.

Second review round (same reviewer), resolved without new product decisions:

- A new plant's first check is the day it's added (a first look, `newPlant`), so it
  shows in Today at once (SC-001) and its first check-in anchors the cycle; plans store
  `started_on`; one-off dates end at the next check-in or watering; a change brings the
  next check to at most `first_check_min` days away (FR-019).
- Reminders: requests named by date; a rebuild never re-adds today once today's has
  fired; off removes all; closed-app coverage is 28 days from the last rebuild.
- The schedule is recomputed after every write that affects it (events, pins, your
  values, seasons, feeding, hemisphere, moves), and reminders are rebuilt after it.
- Repair follows kafkade-store: `open()` never repairs; `repair()` only after
  `needsRepair`, when the person chooses it.
- The `general` entry comes from `library/general.yaml`; the two-week trial (SC-009) is
  a task.
- ADR 0001's test-data line corrected to Phase 4.

During implementation:

- `umbel-core` uses `chrono` and `chrono-tz` to turn each record's UTC time and IANA zone
  into a local calendar day (spec edge case "Time zones"). The zone rules are compiled
  in, so the core still does no I/O and reads no clock.
- kafkade-store's migration runner owns `application_id` (it writes a mark from the
  migration set's name, `umbel-library`, and refuses steps that change it), so the data
  model's fixed `0x756D6265` was dropped. The person row is ensured on every open rather
  than inside `create`, whose transaction kafkade-store keeps to itself.
- The library opens with `Provider::OpenSsl`: umbel builds SQLCipher on vendored OpenSSL.
- `.cargo/config.toml` sets the iOS and macOS deployment targets to 26.0, so the C code
  (SQLCipher, OpenSSL) and Rust link for the same OS.
- KafkadeKeychain names a database key's item after a 16-byte library id; UmbelKit keeps
  it in `library.id` beside the library (not secret). KafkadeTestSupport v0.2.2 has no
  plaintext scanner (that is Rust's `kafkade-testkit`), so UmbelKit's tests search the
  library file for known values, and the Rust store tests do the same.
- The care library's YAML is read with `serde-saphyr` (`serde_yaml` is archived).
- Runs on the maintainer's iPhone are deferred (maintainer, 2026-12-29), and on 2026-12-31
  until there is a signed build to install (T082 to T085). Meanwhile UI tests
  cover every screen and feature, each with XCTest's accessibility audit, in light and dark
  and at a large accessibility text size. The audit skips only what the system draws or
  covers: its bar buttons, and text in the tab bar's fading scroll edge. Device-only checks
  stay Blocked until run.
- Display text in Bricolage is set at SemiBold (600) with the system's Dynamic Type scaling,
  the nearest SwiftUI weight to the design's 650.
- Plants can be listed with archived ones ("Show archived"), so an archived plant can be
  restored (FR-002). Debug builds can simulate each library error for UI tests.
- Schedules are cached and cleared in the same transaction as any write that changes them,
  then computed again when read (research R9's "recompute after every write"). The FFI
  names its task and section enums `CareTask` and `TodaySection`, so they don't shadow
  Swift's `Task` or SwiftUI's `Section`. Today's section headings are rows rather than
  sticky headers, as in the mockups.
- Check-ins replay every one-off date since the last watering in log order, so a symptom
  brings the date that was current before it to the earlier of that and tomorrow, and an
  overdue check with a symptom comes to the day it was looked at rather than staying
  overdue. "Dry enough" always waters in the same step (FR-011), so `waterNow` must match it.
  `previewCheckIn` lets the sheet name the day each answer gives. Care other than watering
  leads its row with the task ("Feed: …") and has no ruler. Medium-detent sheets are
  audited with every check but clipped text, which iOS 26's slightly scaled medium sheet
  trips; `ALGORITHM` is 2.
- Learning replays each watering plan's cycles: a cycle with a snooze, a skip or a "dry
  enough" after the date then due (rechecks included) can only shorten the rhythm. A
  learned plan's window is the next check ±1 day; a first guess shows the entry's band.
  After a change with no observations yet, the page says "relearning after a change".
  The chart's windows are the ones the schedule gave right after each watering, drawn as a
  dark-leaf bar under the strokes (dashed for a first guess), as on the ruler; leaf-tint
  bands were too faint to read. `ALGORITHM` is 3. The FFI chart is `DryingChart`, apart
  from Swift Charts' `Chart`. The plant page is `PlantPageView` (it was `PlantDetailView`);
  Edit moved into its "…" menu with Care details, Pin, Record a change, Archive and Delete.
- The simulator doesn't apply `XCUIDevice.appearance` to the app, so earlier "dark" audits
  had run in light. Debug builds take `-umbel-appearance dark`, and every dark test now
  renders dark (checked by screenshot).
- Seasons apply once a hemisphere is chosen and only to plans with seasons on
  (`schedule_in`; `schedule` is the season-free case). The factor lengthens a learned or
  first-guess rhythm from the day of the last watering, observations are divided by it,
  and a learned plan's reason is marked seasonal when the season adds a whole day.
  Pins don't change with the seasons. The feeding rest is the darker half of the year,
  equinox to equinox, for entries with `rest: winter`; none of the 11 reviewed entries
  rests (plant-care-science.md: "mark rest only for plants whose library entry has one"),
  so the rest shows in the app once such an entry is added. Turning on a kind of care
  that has no plan yet makes one pinned at its default days, copying the watering plan's
  seasons. The fixtures `today-mixed` and `care-due` turn their plants' seasons off so
  what's due holds in any month. Changing the hemisphere reloads every screen.
  `ALGORITHM` is 4. Audits also skip the navigation bar's scroll edge, as the tab bar's.
- Corrections: a correction's withdrawal and its replacement share a session id (an
  event other than a withdrawal can't carry `supersedes_id`), so the log can tell a
  correction ("Corrected: it was 23 December", or "Removed") from an undo, which leaves
  no trace. A withdrawal stands unless a standing withdrawal targets it, so undoing a
  correction brings the original back however close together the events were written.
  `correct(eventId, day?)` moves an entry to the day it really happened with the same
  details, or removes it; a wrong answer is removed and checked in again. Notes are
  events on the plant with an optional photo. The plant page shows the newest photos
  and the last three log entries, each with a way to all of them, and a Note button.
  Check in has its own row with Photo and Note under it (stacked at accessibility sizes):
  three across truncated as text grew.
- Ids made in the same millisecond came out in random order, so a check could sort after
  its own watering and read as a one-off ("not sure"). `new_id` is now monotonic per open
  library (RFC 9562), an unwatered "dry enough" never moves a date, and a symptom found
  with "dry enough" still brings the next check to tomorrow. `ALGORITHM` is 5. Screens
  now drop a load superseded by a newer one, so a slow, older load can't overwrite fresh
  results. Audits also skip element-detection findings with no element: iOS 26's glass
  bars show text scrolled under them, which the audit can't tie to anything.
- Reminders count plants, not plans: a plant with its watering and its feed both due is
  one. A planned request that iOS no longer has pending counts as fired whether or not it
  shows as delivered, so the scheduler reads only the pending list. Rebuilds run one
  after another (the scheduler is an actor, and actors are reentrant at each `await`), and
  so do reminder settings writes, so the last time a turning wheel passes is the one kept.
  `test-ui.sh` uninstalls the app first, so every run starts with notification permission
  not yet asked. Debug builds take `-umbel-skip-permission` for UI tests that aren't
  about the prompt. Text joined with `+` (deprecated in iOS 26) became interpolation.

## Approval

| Date | Gate | Decision |
| --- | --- | --- |
| 2026-12-29 | Plan | Approved by the maintainer. Tasks may be generated; implementation is not yet authorized. |
| 2026-12-29 | Plan revision | Revisions after `/speckit-analyze` accepted by the maintainer (one mockup batch; recommendations for reminders, names, moving and the default room). Tasks regenerated; implementation is not yet authorized. |
| 2026-12-29 | Implementation | Authorized by the maintainer (`/speckit-implement`); the task list is accepted. |
