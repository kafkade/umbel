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
| FR-001 | UI test `PlantFormUITests.testAddWithNameOnly`; `cargo test -p umbel-store --test plants add_name_only_creates_home` | Pending | |
| FR-002 | `cargo test -p umbel-store --test plants` (`archive_restore`, `delete_cascades`, `move_with_light_change_records_moved`); UI test confirm-to-delete | Pending | |
| FR-003 | `cargo test -p umbel-store --test plants remove_place_not_empty` (archived plants included) | Pending | |
| FR-004 | UmbelKit test `photoHasNoMetadata` (reads the stored blob, asserts no EXIF/GPS/TIFF/XMP) | Pending | |
| FR-005 | UI test `TodayUITests.testSections` with fixture `today-mixed` | Pending | |
| FR-006 | `cargo test -p umbel-core --test today reasons_never_water_without_check` | Pending | |
| FR-007 | UI test `TodayUITests.testOverdueStyling`; review: no red, no counts, no streaks | Pending | |
| FR-008 | UI tests for swipe and the non-swipe route; VoiceOver custom actions | Pending | |
| FR-009 | `cargo test -p umbel-core undo_restores_exactly`; UI test toast + Undo | Pending | |
| FR-010 | UI test `CheckInUITests.testChoices` | Pending | |
| FR-011 | `cargo test -p umbel-core dry_enough_records_check_and_watering` | Pending | |
| FR-012 | `cargo test -p umbel-core still_damp_recheck`, `not_sure_tomorrow` | Pending | |
| FR-013 | `cargo test -p umbel-core symptom_brings_forward_never_waters` | Pending | |
| FR-014 | `cargo test -p umbel-core every_change_has_reason`; undo as FR-009 | Pending | |
| FR-015 | `cargo test -p umbel-core first_guess_from_entry` | Pending | |
| FR-016 | Property test `snoozes_skips_late_never_lengthen` | Pending | |
| FR-017 | Property test `rhythm_within_limits_and_gradual` | Pending | |
| FR-018 | Property test `pinned_never_changes` | Pending | |
| FR-019 | `cargo test -p umbel-core change_resets_confidence` | Pending | |
| FR-020 | Property test `deterministic_recompute` | Pending | |
| FR-021 | Review: no location permission in Info.plist; `cargo test -p umbel-core hemispheres_mirror` | Pending | |
| FR-022 | `cargo test -p umbel-core seasons_modest_no_double_count`, `fertilise_paused_in_rest` | Pending | |
| FR-023 | `cargo test -p umbel-core seasonal_off` | Pending | |
| FR-024 | UmbelKit test `logNewestFirst` | Pending | |
| FR-025 | `cargo test -p umbel-core correction_supersedes` | Pending | |
| FR-026 | UI test `PhotoTimelineUITests` | Pending | |
| FR-027 | `bash scripts/build-library.sh` validates 50 benchmark plants and name lookups | Pending | |
| FR-028 | Library validation: every value has a source; toxicity per animal; UI shows vet link | Pending | |
| FR-029 | UmbelKit test `overridesSurviveLibraryUpdate` (swap the library file) | Pending | |
| FR-030 | Covered by V1-9 offline run | Pending | |
| FR-031 | UI test `ReminderUITests.testNoPromptUntilOn` | Pending | |
| FR-032 | `cargo test -p umbel-core reminders_fortnight`, `reminders_without_launch`; on-device check (Blocked until run) | Pending | |
| FR-033 | Offline run (network link conditioner 100% loss); review: no networking code or SDKs | Pending | |
| FR-034 | kafkade-testkit plaintext scanner over the container; open without key fails | Pending | |
| FR-035 | Plaintext scanner over logs and caches; review of log calls | Pending | |
| FR-036 | Manual: VoiceOver, AX XXXL, Reduce Motion, light and dark on every screen | Pending | |
| FR-037 | Review against DESIGN.md; UI test reads state labels | Pending | |
| SC-001 | Timed run by the maintainer on device (quickstart SC-001) | Pending | |
| SC-002 | Timed morning round with fixture `twenty-plants` (quickstart SC-002) | Pending | |
| SC-003 | Property test `deterministic_recompute` and `undo_restores_exactly` | Pending | |
| SC-004 | Property tests FR-016, FR-017 | Pending | |
| SC-005 | `cargo test -p umbel-core reminders_fortnight`, `reminders_without_launch`; on-device check | Pending | |
| SC-006 | Manual accessibility pass, contrast checked with the token table | Pending | |
| SC-007 | Fixture `two-hundred-plants`: Instruments time to interactive on device | Pending | |
| SC-008 | Offline run and plaintext scanner | Pending | |
| SC-009 | Two weeks of daily use with test data (task T085); sign-off in #20 | Pending | |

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

## Approval

| Date | Gate | Decision |
| --- | --- | --- |
| 2026-12-29 | Plan | Approved by the maintainer. Tasks may be generated; implementation is not yet authorized. |
| 2026-12-29 | Plan revision | Revisions after `/speckit-analyze` accepted by the maintainer (one mockup batch; recommendations for reminders, names, moving and the default room). Tasks regenerated; implementation is not yet authorized. |
| 2026-12-29 | Implementation | Authorized by the maintainer (`/speckit-implement`); the task list is accepted. |
