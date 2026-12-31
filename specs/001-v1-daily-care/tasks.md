---

description: "Task list for spec 001, v1: daily care"
---

# Tasks: v1: daily care

**Input**: Design documents from `/specs/001-v1-daily-care/`

**Prerequisites**: [plan.md](plan.md) (with its 2026-12-29 Revisions), [spec.md](spec.md)
(as amended), [research.md](research.md), [data-model.md](data-model.md),
[contracts/core-api.md](contracts/core-api.md), [quickstart.md](quickstart.md)

**Tests**: Requested: the plan's Verification table names a test for every FR and SC.
Write each story's tests first and see them fail.

**Organization**: by user story, so each can be built and shown on its own.

**Gate**: generating these tasks doesn't authorize implementation. Start T001 only
when the maintainer accepts this list and says to implement (constitution III).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: the user story (US1 to US7)
- Paths are from the repository root
- Every task that builds a screen includes that screen's accessibility check:
  VoiceOver labels and actions, Dynamic Type to the largest accessibility size, Reduce
  Motion, light and dark, and no state shown by colour alone (FR-036, FR-037)

## Phase 1: Setup (shared infrastructure)

**Purpose**: the workspace, the project and the scripts (plan "Project Structure"; research R8).

- [X] T001 Create the Cargo workspace in `Cargo.toml` with members `crates/umbel-core`, `crates/umbel-store`, `crates/umbel-ffi`, `crates/build-library`, `panic = "unwind"` in every profile, and `rust-toolchain.toml` pinning 1.100.1 with targets `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `aarch64-apple-darwin` and components `rustfmt`, `clippy` (verified: `bash scripts/check-rust.sh` passed)
- [X] T002 [P] Create `crates/umbel-core/Cargo.toml` and `src/lib.rs` (no I/O dependencies; `uuid` v7, `serde`, `serde_json`; dev `proptest`) (verified: builds in `check-rust.sh`)
- [X] T003 [P] Create `crates/umbel-store/Cargo.toml` and an empty `src/lib.rs`, depending on kafkade-core `v0.2.2` (`kafkade-store` with feature `sqlcipher`, `kafkade-crypt`), `rusqlite` 0.44 with `bundled-sqlcipher-vendored-openssl`, and `umbel-core` (research R1) (verified: kafkade-store v0.2.2 compiles with SQLCipher)
- [X] T004 [P] Create `crates/umbel-ffi/Cargo.toml` with UniFFI 0.33 (`cdylib`, `staticlib`), `src/lib.rs` with `uniffi::setup_scaffolding!()`, and a `uniffi-bindgen` binary in `crates/umbel-ffi/src/bin/uniffi-bindgen.rs` (research R3) (verified: `build-umbelkit.sh` generated `umbel_ffi.swift`)
- [X] T005 [P] Create `crates/build-library/Cargo.toml` and a `src/main.rs` skeleton that reads `library/*.yaml` (none yet) and writes a valid `care-library.db`, and `scripts/build-library.sh`, which runs it into `apple/umbel/Resources/care-library.db` (verified: `build-library.sh` wrote an empty, valid library; 2 unit tests pass)
- [X] T006 [P] Write `scripts/check-rust.sh`: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (verified: passed)
- [X] T007 [P] Write `scripts/build-umbelkit.sh`: build the three Apple targets, generate Swift bindings into `apple/UmbelKit/Sources/UmbelKit/Generated/`, assemble `apple/UmbelKit/UmbelFFI.xcframework` (verified: xcframework for ios-arm64, ios-arm64-simulator, macos-arm64)
- [X] T008 Create the Swift package `apple/UmbelKit/Package.swift` (iOS 26, macOS 26, Swift 6 mode) with targets `UmbelKit` (binary target `UmbelFFI`) and `UmbelKitTests`, and dependencies on kafkade-core `v0.2.2` products `KafkadeKeychain`, `KafkadeProtection`, `KafkadeTestSupport` (verified: `test-umbelkit.sh` passed `bindingsReachRust`)
- [X] T009 Create `apple/project.yml` (XcodeGen): one multiplatform target `umbel` (iOS 26, macOS 26), bundle id `com.kafkade.umbel`, display name `umbel`, `UmbelKit` local package, targets `umbelTests` (Swift Testing) and `umbelUITests` (XCTest), `apple/umbel/Debug/` compiled in Debug only, `apple/umbel/Resources/care-library.db` bundled (built by `scripts/build-library.sh`); `apple/Config/umbel.xcconfig` and an ignored `apple/Config/Local.xcconfig` for the team id; no location usage keys; a minimal `apple/umbel/App/UmbelApp.swift` showing an empty window (verified: iOS simulator and macOS builds; `careLibraryIsBundled` passed)
- [X] T010 [P] Write `scripts/test-umbelkit.sh` (`swift test` in `apple/UmbelKit`), `scripts/test-app.sh` (`xcodebuild test -skip-testing:umbelUITests` on the "umbel UI" simulator) and `scripts/test-ui.sh` (refuses to start while another `xcodebuild` UI run is active; uses a simulator named "umbel UI", creating it if missing); UI tests run only through `test-ui.sh` (verified: `test-app.sh` 1/1 and `test-ui.sh` `testLaunches` passed on "umbel UI")
- [X] T011 [P] Add to `.gitignore`: `/target/`, `/apple/*.xcodeproj/`, `/apple/Config/Local.xcconfig`, `/apple/UmbelKit/Sources/UmbelKit/Generated/`, `/apple/UmbelKit/UmbelFFI.xcframework/`, `/apple/umbel/Resources/care-library.db` (verified: generated files untracked in `git status`)
- [X] T012 Add `Rust` (Linux, `bash scripts/check-rust.sh`) and `Apple` (macOS: `bash scripts/build-library.sh`, build UmbelKit, generate the project, build, unit tests with `-skip-testing:umbelUITests`) jobs to `.github/workflows/ci.yml`, both in `CI Pass`'s `needs` (issue #5); document them in `AGENTS.md` "CI and branch protection" and "Validate" (verified: workflow written, markdown lint passes; first run on the PR)

**Checkpoint**: `bash scripts/check-rust.sh` passes on the empty workspace; after `bash scripts/build-library.sh`, `xcodegen` generates the project and the empty app launches in the simulator.

---

## Phase 2: Foundational (blocking prerequisites)

**Purpose**: identity, time, the encrypted library, settings, the care library, the bridge, fixtures, and the design gate. No story works before this.

- [X] T013 [P] Ids, local dates and the hybrid logical clock in `crates/umbel-core/src/ids.rs` and `crates/umbel-core/src/time.rs`, per the `data-model.md` preamble for Person.id, Place.id, Plant.id, CarePlan.id, Event.id, Photo.id (UUIDv7, 16 bytes; lowercase hyphenated strings at the boundary) and Person.hlc, Place.hlc, Plant.hlc, CarePlan.hlc, Photo.hlc, Setting.hlc, with Place.created_by, Plant.created_by, CarePlan.created_by, Photo.created_by holding the person's id; tests for the string round trip, and for daylight saving and time-zone changes counting local calendar days (spec edge case "Time zones") (verified: `cargo test -p umbel-core` ids and time tests (round trip, sorting, HLC, clock change, travel) pass)
- [X] T014 [P] Domain types in `crates/umbel-core/src/model.rs`: `Person`, `Place`, `Plant`, `CarePlan`, `Event` and its payload kinds, `Photo` metadata, `Setting`, `Schedule`, `LibraryEntry`, with validation for `data-model.md` Person.display_name, Person.is_me, Place.name, Place.kind, Plant.name, Plant.light_group, CarePlan.task, CarePlan.mode, CarePlan.pinned_days, CarePlan.dryness_target, CarePlan.active, Event.kind, Event.task, Event.payload, Setting.key, Setting.value (verified: model tests (names, pinned days, payload JSON by kind, event rules, settings, library bands) pass)
- [X] T015 [P] `Reason` codes (including `notSure`, `snoozed`, `skipped`, `resting`, `nextUp`) and `RhythmMark` in `crates/umbel-core/src/reason.rs` (contracts/core-api.md "Reason") (verified: reason JSON round trip passes)
- [X] T016 Migration step 1 in `crates/umbel-store/src/migrations.rs`: every table of `data-model.md` "The person's library" with foreign keys, cascades and checks for `data-model.md` Person.display_name, Person.is_me, Place.name, Place.kind, Plant.name, Plant.place_id, Plant.cover_photo_id, Plant.light_group, Plant.notes, CarePlan.started_on, CarePlan.plant_id (unique with CarePlan.task), CarePlan.task, CarePlan.mode, CarePlan.pinned_days, CarePlan.dryness_target, CarePlan.seasonal, CarePlan.active, Event.plant_id, Event.task, Event.kind, Photo.plant_id, Schedule.plan_id, Schedule.confidence, Schedule.algorithm; `application_id` marked by kafkade-store's runner (set `umbel-library`) (verified: `cargo test -p umbel-store --test schema` (checks refuse bad values; cascades; place in use) and fingerprint pinned)
- [X] T017 Library lifecycle in `crates/umbel-store/src/library.rs`: `create` and `open` through `kafkade_store`, never creating over an existing library; the person row (`data-model.md` Person.is_me, Person.display_name "Me") is written on first open and by any open that finds none; `open` uses `Repair::Refuse` and `repair` uses `Repair::AllowIfKeyCheckMatches`; every outcome mapped to `UmbelError`, including `needsRepair`, `damaged` and `storageFull` (contracts/core-api.md "Library lifecycle", "Errors") (verified: `--test library` create, reopen, one person, encrypted file)
- [X] T018 [P] Store tests in `crates/umbel-store/tests/library.rs`: create then reopen; exactly one person with `is_me` after create and reopen; wrong key → `wrongKeyOrDamaged`; existing library never replaced; a library whose journal needs repair → `needsRepair` from `open`, changed only by `repair`; every write is one transaction (kill-and-reopen test); a write that runs out of space → `storageFull` with nothing written (verified: 8 tests pass: wrong key, unencrypted file kept, needs repair only by `repair`, child killed mid-write, storage full)
- [X] T019 Settings in `crates/umbel-store/src/settings.rs`: read and write `data-model.md` Setting.key and Setting.value with their defaults (reminders off, reminder time `09:00`, `reminder_requests` empty, `reminded_on` unset, hemisphere unset until first launch); tests in `crates/umbel-store/tests/settings.rs` (verified: `--test settings` 3 tests pass)
- [X] T020 Care library reader in `crates/umbel-store/src/care_library.rs`: opens `care-library.db` read-only; `candidates(text)` over the lower-cased index on `data-model.md` name.name, and `entry(species_id)` by `data-model.md` entry.species_id with toxicity and sources (verified: `--test care_library` 4 tests (case, literal wildcards, details, licence) pass)
- [X] T021 [P] Library matching in `crates/umbel-core/src/lookup.rs` with tests in `crates/umbel-core/tests/lookup.rs`: rank candidates by `data-model.md` name.kind (accepted, synonym, common, trade), show a synonym's accepted name, never pick silently between several matches; `care_values(entry, plant, plans)` returning each value marked `yours` or `library` with its sources, the person's `data-model.md` Plant.light_group, CarePlan.dryness_target and CarePlan.pinned_days winning (FR-029) (verified: `cargo test -p umbel-core --test lookup` 5 tests pass)
- [X] T022 `build-library` in `crates/build-library/src/main.rs`: validates each `library/*.yaml` against `data-model.md` entry.species_id (an accepted WFO id, except the `general` entry, which must be present), entry.first_check_min and entry.first_check_max, entry.recheck_min and entry.recheck_max, entry.min_days and entry.max_days (each pair ordered), entry.rest, name.kind, toxicity.animal (a row for each of cat, dog and human), toxicity.status, meta.licence (`CC0-1.0`), and a `source` row for every value; writes the tables. Write `library/general.yaml` (the general starting values, each sourced) in this task, so the build has its required input (verified: build-library tests (general builds, general required, broken entries refused) pass; `library/general.yaml` written, awaiting the maintainer's review (`reviewed_on: null`))
- [X] T023 UniFFI surface in `crates/umbel-ffi/src/lib.rs`: errors, ids, dates, the lifecycle and settings calls; panics caught into `UmbelError.internal` (verified: `cargo test -p umbel-ffi` 4 tests (open, settings, bad input, wrong key, panic → internal) pass)
- [X] T024 `UmbelKit` actor in `apple/UmbelKit/Sources/UmbelKit/UmbelKit.swift`: the only Swift that calls Rust, all calls off the main actor; database key created and kept with `KafkadeKeychain` (non-synchronizable), saved before creating, passed as bytes and wiped (research R2); the library folder protected with `KafkadeProtection`; settings calls (verified: `test-umbelkit.sh` passes; key saved before the library is created; never created over an existing library)
- [X] T025 [P] `UmbelKitTests` in `apple/UmbelKit/Tests/UmbelKitTests/LifecycleTests.swift`: create, reopen, wrong key, one person, id string round trip, no plaintext (kafkade-core's plaintext scanner from `KafkadeTestSupport`) (verified: 7 Swift tests pass (create and reopen, wrong key, missing key, locked device, settings, no plaintext, not open); the byte search stands in for the scanner (plan Revisions))
- [X] T026 Fixtures in `crates/umbel-store/src/fixtures.rs` (behind the `fixtures` feature) written through the store's schema: `today-mixed` (2 due, 1 earlier, 1 later), `twenty-plants` (5 due), `two-hundred-plants` (200 plants, two years of events, one plant with 50 synthetic photos); a debug-only loader behind the `fixtures` feature in `crates/umbel-ffi` and `apple/umbel/Debug/FixtureLoader.swift`, never in release builds (verified: `cargo test -p umbel-store --test fixtures` 4 tests pass; debug UmbelFFI exports `loadFixture`, release builds keep an inert stub)
- [X] T027 Design tokens and type in `apple/umbel/Design/`: colours, Bricolage Grotesque for display roles only (bundled with its OFL licence), the ruler component, row and section styles, from `DESIGN.md` and `.impeccable/design.json`; light and dark (verified: `test-app.sh` DesignTests pass: token contrast light and dark, Leaf never text, font bundled with OFL and registers; macOS build passes)
- [X] T028 Mockup batch in `docs/design/mockups/` for every screen not yet mocked, in the Garden Catalogue system, light and dark plus one at an accessibility text size: plant list, places, add and edit plant (library search, several matches, "Did its light change?"), care details with your values and toxicity, care log, photo timeline, done sheet (feed, root check, rotate), settings (hemisphere, reminders), first launch (hemisphere), library error screens (each lifecycle error), the storage-full message, and the plant page's seasons and feeding switches. Add them to `docs/design/README.md`, then **stop**: no task that builds one of these screens starts until the maintainer's choice is recorded there (plan Revisions) (verified: chosen 2026-12-29: Plants as a catalogue of photos, Add plant as a library search first, the rest as shown; recorded in `docs/design/README.md` and DESIGN.md)
- [X] T029 App shell in `apple/umbel/App/`: `TabView` (Today, Plants), opening the library at launch with the chosen error screens for each `UmbelError` lifecycle case (Repair offered only for `needsRepair`; never offering to create over an existing library), the first-launch hemisphere choice (`data-model.md` Setting.key `hemisphere`, FR-021), and `apple/umbel/Settings/SettingsView.swift` hosting `HemisphereSection` and `ReminderSettingsSection` placeholders; after T028's choice (verified: `test-ui.sh` `testFirstLaunchAsksForTheHemisphereOnce` passes with accessibility audits on first launch, Today and Settings; macOS build passes; the app reads its default Keychain access group, so unsigned and CI builds work)

**Checkpoint**: the app opens an encrypted library, survives relaunch, asks for the hemisphere once, and shows the empty tabs; the mockup batch is chosen.

---

## Phase 3: User Story 1 - Keep my plants in umbel (Priority: P1) 🎯 MVP

**Goal**: add, edit, move, archive and delete plants; create, rename, reorder and remove places; photos, the library and your own values.

**Independent Test**: spec US1: five plants, three from the library, in three rooms; edit, move, archive; relaunch.

### Tests for User Story 1

- [X] T030 [P] [US1] Store tests in `crates/umbel-store/tests/plants.rs`: `add_name_only_creates_home`, `archive_restore`, `delete_cascades` (plans, events, photos), `remove_place_not_empty` (archived plants included), `move_with_light_change_records_moved`, `move_without_light_change` (FR-001 to FR-003) (verified: `cargo test -p umbel-store --test plants` 7 tests pass)
- [X] T031 [P] [US1] Library tests in `crates/umbel-store/tests/care_library.rs`: "devil's ivy" finds *Epipremnum aureum*; a synonym finds its accepted name; toxicity "unknown" is never "non_toxic" (FR-027, FR-028) (verified: `cargo test -p build-library` real-library tests pass: devil's ivy, synonyms, unknown never non_toxic)
- [X] T032 [P] [US1] `UmbelKitTests/OverrideTests.swift`: `overridesSurviveLibraryUpdate`: set your light and dryness, swap in a test copy of `care-library.db` with different values, reopen, yours still win (FR-029) (verified: `test-umbelkit.sh` `overridesSurviveLibraryUpdate` and library search pass)
- [X] T033 [P] [US1] `UmbelKitTests/PhotoTests.swift`: the stored image and thumbnail contain no EXIF, GPS, TIFF, IPTC or XMP and are at most 2,048 and 256 px (FR-004) (verified: `PhotoTests` pass: no GPS, Exif, TIFF, IPTC or XMP beyond the encoder's structure; 2,048 and 256 px; capture time kept)
- [X] T034 [P] [US1] UI tests `apple/umbelUITests/PlantFormUITests.swift`: `testAddWithNameOnly` (lands in "Home"); add from the library fills in care; care details show each value's source and toxicity per animal with the vet link; archiving removes the plant from the list; delete asks to confirm; moving asks whether the light changed, with Yes selected (verified: `test-ui.sh` 4 PlantFormUITests pass with accessibility audits)

### Implementation for User Story 1

- [X] T035 [US1] Places and plants in `crates/umbel-store/src/plants.rs`: create, rename, reorder, remove places (`data-model.md` Place.name, Place.sort; Place.archived_at stays null) and create, update, move, archive, restore, delete plants (`data-model.md` Plant.name, Plant.place_id, Plant.species_id, Plant.cover_photo_id, Plant.notes, Plant.archived_at); without a place: the first place by order, else a new "Home"; a new plant gets its default plans per `data-model.md` CarePlan (water learned, root_check pinned 180, fertilise with CarePlan.active 0), each with `data-model.md` CarePlan.started_on; a move with a light change writes a `moved` event in the same transaction (verified: plants tests; "Home" rule, default plans with started_on, moved event)
- [X] T036 [US1] Your values in `crates/umbel-store/src/overrides.rs`: set and clear `data-model.md` Plant.light_group and CarePlan.dryness_target; `care_values` through `umbel-core`'s lookup (T021) (verified: OverrideTests)
- [X] T037 [US1] Photo pipeline in `apple/UmbelKit/Sources/UmbelKit/PhotoImport.swift`: decode, read the capture time for `data-model.md` Photo.taken_at and Photo.tz, then downscale, re-encode HEIC 0.7, strip every metadata block, thumbnail (research R6); store via `crates/umbel-store/src/photos.rs` (`data-model.md` Photo.image, Photo.thumb) (verified: PhotoTests; HEIC with a JPEG fallback where HEIC can't be written)
- [X] T038 [US1] Export plants, places, photos, library search and your values in `crates/umbel-ffi/src/plants.rs` and `UmbelKit` (contracts/core-api.md "Plants and places") (verified: UmbelKit tests over the generated bindings)
- [X] T039 [US1] The Plants catalogue (photos two to a row, one at accessibility sizes, room chips) and the rooms screen in `apple/umbel/Plants/PlantListView.swift` and `PlacesView.swift`, as chosen in T028, with their accessibility check (verified: UI tests and audits on the catalogue and rooms)
- [X] T040 [US1] Add and edit plant in `apple/umbel/Plants/PlantFormView.swift`, as chosen in T028: starting with a library search that offers every match with accepted and common names and "Add without a kind", then name, photo (camera or library), place (defaults to the first place, or "Home" when there are none), notes; "Did its light change?" when the place changes; archive, restore, delete with confirmation; the storage-full message; accessibility check (verified: UI tests: search first, name only, move asks about light, delete confirms)
- [X] T041 [US1] Care details in `apple/umbel/Plants/CareDetailsView.swift`, as chosen in T028: values with their sources marked yours or the library's, editing your light and dryness; toxicity per animal with a link to a vet or poison service and "not medical advice" (FR-028, FR-029); accessibility check (verified: UI test reads sources, toxicity and the vet links; audit passes)
- [X] T042 [P] [US1] Write the first `library/*.yaml` entries for the 10 most-kept benchmark plants, each value with its source (docs/research/plant-care-science.md, care-data-sources.md), reviewed by the maintainer (verified: 10 entries plus `general`, toxicity checked against ASPCA by scientific name; reviewed by the maintainer 2026-12-29, `reviewed_on` set)

**Checkpoint**: US1's independent test passes; this is the MVP.

---

## Phase 4: User Story 2 - See what needs a check today and look after it (Priority: P1)

**Goal**: the Today list with snooze, skip and undo in one gesture each (check-in comes with US3).

**Independent Test**: spec US2 with fixture `today-mixed`: sections, snooze, skip, undo.

### Tests for User Story 2

- [X] T043 [P] [US2] Core tests in `crates/umbel-core/tests/today.rs`: sections due, earlier, done today; later plants hidden; a new plant due on its first day; snooze until; skip sets the next check from the rhythm; `nextUp` when all done; `reasons_never_water_without_check` (FR-005, FR-006) (verified: `cargo test -p umbel-core --test today`, 8 passed)
- [X] T044 [P] [US2] Property test `undo_restores_exactly` in `crates/umbel-core/tests/undo.rs`, including an action with two events (FR-009, SC-003) (verified: `cargo test -p umbel-core --test undo`, `undo_restores_exactly` with a two-event action, and `deterministic`, passed)
- [X] T045 [P] [US2] Store tests in `crates/umbel-store/tests/events.rs`: `undo_check_and_watering_after_reopen` (both events withdrawn in one transaction; the schedule matches after reopening); `state_change_recomputes` (your values or a move updates the cached schedule, which matches after relaunch; T064 and T069 add their own cases) (verified: `cargo test -p umbel-store --test events`, 4 passed: snooze undone after reopening, undo all or nothing, `state_change_recomputes` for a kind, your values and the hemisphere, a new plant at once and an archived one off Today; the check-and-watering pair is added with check-in in T055)
- [X] T046 [P] [US2] UI tests `apple/umbelUITests/TodayUITests.swift` with `today-mixed`: sections, `testOverdueStyling` (no red, no counts), swipe to snooze and skip, the row menu for snooze and skip, toast with Undo, all done with the next check, a new plant shows at once with its first look, an archived plant leaves Today, VoiceOver custom actions (FR-007, FR-008) (verified: `scripts/test-ui.sh`, 7 Today tests and 13 others passed, with audits light, dark and at a large text size; VoiceOver custom actions are set on each row, and XCTest can't invoke them, so the row menu covers the same route)

### Implementation for User Story 2

- [X] T047 [US2] Events in `crates/umbel-store/src/events.rs`: append `data-model.md` Event.kind, Event.task, Event.payload, Event.session_id, Event.supersedes_id, Event.occurred_at, Event.tz, Event.person_id; an action's events in one transaction; `withdraw` of every event of an action (verified: store tests; `append` checks each event and writes an action's events in one transaction; `undo` withdraws all of them or none)
- [X] T048 [US2] Today and the schedule cache in `crates/umbel-core/src/today.rs` and `crates/umbel-store/src/schedule.rs`: read and write `data-model.md` Schedule.next_check_on, Schedule.window_from, Schedule.window_to, Schedule.rhythm_days, Schedule.confidence, Schedule.reason, Schedule.computed_at; recompute the affected plans after every write that changes a schedule (events, pins, your values, seasons, feeding, moves) and all of them on a hemisphere change or when `data-model.md` Schedule.algorithm changes, then signal that reminders need rebuilding (research R9); the engine starts here with the first look, starting values and pins in `crates/umbel-core/src/schedule.rs`, anchored on `data-model.md` CarePlan.started_on (learning comes in T063) (verified: store and core tests; cached rows are cleared in the same transaction as events, a kind, your values, a move and a hemisphere change, and recomputed on read or when `algorithm` differs; pins, seasons and feeding clear them when their writes arrive in T064 and T069; the app's `revision` bump after every change is the signal T078 listens to)
- [X] T049 [US2] Snooze, skip and undo in `crates/umbel-core/src/actions.rs` returning `Outcome { eventIds, before, after, message }` with `snoozed` and `skipped` reasons (contracts/core-api.md "Actions"); snooze choices tomorrow, in 2 days, a chosen day (spec D4) (verified: core and store tests; `Outcome { event_ids, before, after, message }`)
- [X] T050 [US2] Export Today in `crates/umbel-ffi/src/today.rs` and snooze, skip and undo in `crates/umbel-ffi/src/actions.rs`, and in `UmbelKit` (verified: `scripts/test-umbelkit.sh`, `TodayTests.snoozeSkipAndUndo` passed; the FFI enums are `CareTask` and `TodaySection`, so Swift's `Task` and SwiftUI's `Section` stay unshadowed)
- [X] T051 [US2] Today screen in `apple/umbel/Today/TodayView.swift`: large title, date and count, sections Due, Earlier (never red), Done today; rows with photo, name, place, reason, ruler; empty state, and all done with the next check (docs/design/README.md "Layout"); accessibility check (verified: UI tests and audits; section headings are rows, not sticky headers)
- [X] T052 [US2] Gestures, row menu and toast in `apple/umbel/Today/TodayRow.swift` and `ActionToast.swift`: trailing swipe snooze and skip; a row menu with Check in, Snooze, Skip (the non-swipe route; Check in enabled in T058); tap opens the plant; VoiceOver custom actions; Undo; the storage-full message; accessibility check (verified: UI tests for swipe, the row menu, choose a day, the toast and Undo; storage full shows "Couldn't save")
- [X] T053 [P] [US2] Reason wording in `apple/umbel/Today/ReasonText.swift` for every `Reason` code (contracts/core-api.md "Reason"), localizable strings (verified: every `Reason` case worded in `ReasonText`, used by the UI tests' expected text)

**Checkpoint**: US1 and US2 together show Today on starting values with snooze, skip and undo.

---

## Phase 5: User Story 3 - Check in, and let the plant set the date (Priority: P1)

**Goal**: soil check-ins with symptoms, explained and reversible; check in from Today in one gesture.

**Independent Test**: spec US3 on the fixture plant.

### Tests for User Story 3

- [X] T054 [P] [US3] Core tests in `crates/umbel-core/tests/checkin.rs`: `dry_enough_records_check_and_watering`, `still_damp_recheck` (by kind), `second_still_damp_uses_recheck_max`, `not_sure_tomorrow`, `symptom_brings_forward_never_waters`, `symptom_keeps_due_today`, `every_change_has_reason` (FR-010 to FR-014) (verified: `cargo test -p umbel-core --test checkin`, 9 passed, including an overdue check with a symptom coming to today and an arrived recheck reading as a check)
- [X] T055 [P] [US3] UI tests `apple/umbelUITests/CheckInUITests.swift`: `testChoices` (leading swipe and the row menu open the sheet; the question; three answers; optional symptoms); droopy with damp shows the roots advice; non-water care asks no soil question (verified: `scripts/test-ui.sh`, 3 check-in tests and 20 others passed; medium sheets audited with every check but clipped text, see plan Revisions)

### Implementation for User Story 3

- [X] T056 [US3] Check-in rules in `crates/umbel-core/src/checkin.rs`: two events sharing `data-model.md` Event.session_id for dry enough plus watering; recheck from `data-model.md` entry.recheck_min, then entry.recheck_max for a second "still damp" in a cycle; `notSure` tomorrow; symptoms bring the next check to the earlier of its date and tomorrow; droopy with still damp gives `checkRoots` (research R4) (verified: core tests; `ALGORITHM` 2; store tests `undo_check_and_watering_after_reopen` and `check_ins_fit_their_plan`)
- [X] T057 [US3] Export `checkIn` and `done` in `crates/umbel-ffi/src/actions.rs` and `UmbelKit` (verified: `TodayTests.checkInWatersOnlyWhenDry`; also `previewCheckIn` for the sheet's named days, added to contracts/core-api.md)
- [X] T058 [US3] Check-in sheet in `apple/umbel/CheckIn/CheckInSheet.swift`: "How does the soil feel, about 5 cm down?", three choices, symptom chips, close button, medium detent (DESIGN.md "Check-in choices"); wire the leading swipe and the row menu's Check in in `TodayRow.swift`; accessibility check (verified: UI tests for the leading swipe, the row menu, the named days, symptom chips and Undo of both events; audits pass)
- [X] T059 [US3] Done sheet for non-watering tasks (feed with `data-model.md` Event.payload product and strength, root check, rotate) in `apple/umbel/CheckIn/DoneSheet.swift`, as chosen in T028; accessibility check (verified: UI test feeds with slow-release at quarter strength and marks a root check done with no soil question; fixture `care-due`)

**Checkpoint**: the daily loop is complete with check-ins.

---

## Phase 6: User Story 4 - A rhythm that learns each plant (Priority: P2)

**Goal**: the learned rhythm, pinned schedules, change resets, and the plant page.

**Independent Test**: spec US4: replay recorded histories.

### Tests for User Story 4

- [X] T060 [P] [US4] Recorded histories in `crates/umbel-core/tests/histories/*.json` (fast drier, slow drier, mixed snoozes and skips, a move, a repot, pinned, a symptom on a pinned plan), with exact expected dates (verified: 7 histories in `tests/histories/`, exact dates worked by hand from research R4; `cargo test -p umbel-core --test histories` passed, with the chart's windows)
- [X] T061 [P] [US4] Property tests in `crates/umbel-core/tests/rhythm.rs`: `first_guess_from_entry`, `anchors_and_rounding`, `confidence_transitions`, `precedence` (a check-in with damp soil and a symptom; a snooze after a move holds), `one_off_dates_end_at_next_checkin`, `change_caps_next_check` (already due, already sooner; move → watering → recompute is no longer capped), `reactivated_pinned_starts_afresh`, `snoozes_skips_late_never_lengthen`, `rhythm_within_limits_and_gradual`, `pinned_never_changes`, `pinned_one_off_dates`, `change_resets_confidence`, `deterministic_recompute` (FR-015 to FR-020, SC-003, SC-004) (verified: `cargo test -p umbel-core --test rhythm`, 13 passed)
- [X] T062 [P] [US4] UI tests `apple/umbelUITests/PlantPageUITests.swift`: next check and why; the chart shows waterings, checks and the window, labelled as a sketch; pin and unpin; record moved, repotted, new light (verified: `scripts/test-ui.sh`, 5 plant page tests and 24 others passed, audits light and really dark via `-umbel-appearance dark`)

### Implementation for User Story 4

- [X] T063 [US4] Learning in the engine in `crates/umbel-core/src/schedule.rs` (research R4, spec D1 and D2): cycles and the bounded observation; rounding; one-off dates ending at the next check-in or watering; the change rule; α = 0.5 learning clamped to `data-model.md` entry.min_days and entry.max_days; first guess from `data-model.md` entry.first_check_min and entry.first_check_max; pinned via `data-model.md` CarePlan.pinned_days with one-off dates; the precedence order; `data-model.md` Schedule.confidence steps and Schedule.rhythm_days (verified: core histories and properties; `ALGORITHM` 3; see plan Revisions)
- [X] T064 [US4] Pin and unpin, record changes, and the rhythm chart data in `crates/umbel-core/src/chart.rs`, the store and FFI (contracts/core-api.md "Schedule and history"); add pin and unpin cases to `state_change_recomputes` (verified: store `state_change_recomputes` with pin, unpin and a recorded change undone; `TodayTests.pinChangeAndChart`)
- [X] T065 [US4] Plant page in `apple/umbel/Plants/PlantPageView.swift`: photo, name, place, species, toxicity pill; next check and why; Check in, Photo, Note; the drying-rhythm chart (Swift Charts) labelled as a sketch; pin schedule; record moved, repotted, new light (docs/design/README.md "Plant page"); accessibility check (verified: UI tests and audits light and dark; the page is `PlantPageView`, Edit is in its "…" menu; notes, the photo timeline and the log come with US6)

**Checkpoint**: rhythms learn from replayed histories; the plant page explains them.

---

## Phase 7: User Story 5 - Seasons (Priority: P2)

**Goal**: modest seasonal adjustment by hemisphere, feeding that rests, off per plant.

**Independent Test**: spec US5.

- [X] T066 [P] [US5] Tests in `crates/umbel-core/tests/seasons.rs`: `hemispheres_mirror`, `seasons_modest_no_double_count`, `seasonal_off` (no change and no feeding rest), `fertilise_paused_in_rest`, `new_plan_copies_seasonal` (FR-021 to FR-023) (verified: `cargo test -p umbel-core --test seasons`, 5 passed, the no-double-count case simulating someone who checks when asked; `new_plan_copies_seasonal` is in the store test `seasons_and_switches`)
- [X] T067 [P] [US5] UI tests `apple/umbelUITests/SeasonsUITests.swift`: first-launch hemisphere choice; turn feeding on; "Feeding paused while it rests" on a winter date (debug launch argument); seasons off (verified: `SeasonsUITests`, 2 passed; the hemisphere choice is in LaunchUITests and CoverageUITests; the resting line waits for a library entry with a rest, none of the 11 has one)
- [X] T068 [US5] Seasonal factor in `crates/umbel-core/src/seasons.rs`: `1 + 0.25·w(date, hemisphere)`, normalising observations; rest from `data-model.md` entry.rest with the `resting` reason; `data-model.md` CarePlan.seasonal off skips both (research R4, spec D3) (verified: core tests; `ALGORITHM` 4; see plan Revisions)
- [X] T069 [US5] Per-plant switches in `crates/umbel-store/src/plans.rs` and FFI: `setSeasonal(plantId, on)` on every plan (`data-model.md` CarePlan.seasonal; a new plan copies the water plan's value) and `setTaskActive(plantId, task, on)` (`data-model.md` CarePlan.active, CarePlan.task, writing CarePlan.started_on in the same transaction); add seasons, feeding and hemisphere cases to `state_change_recomputes` (verified: store `seasons_and_switches`: hemisphere, seasons off, feeding on and off, a new plan copying seasons; the switches live in `plans.rs`)
- [X] T070 [US5] Hemisphere in `apple/umbel/Settings/HemisphereSection.swift` (`data-model.md` Setting.key `hemisphere`); seasons and feeding switches on the plant page, as chosen in T028; accessibility check (verified: UI tests and audits; Seasons block in Care details as chosen; changing the hemisphere reloads every screen)

**Checkpoint**: winter and summer schedules differ modestly; feeding rests; no location is used.

---

## Phase 8: User Story 6 - A history and photos for every plant (Priority: P2)

**Goal**: the care log, corrections, notes and the photo timeline.

**Independent Test**: spec US6 with a year of history and 50 photos.

- [X] T071 [P] [US6] Tests: `correction_supersedes` in `crates/umbel-core/tests/history.rs`; `logNewestFirst` in `UmbelKitTests/HistoryTests.swift` (FR-024, FR-025) (verified: `cargo test -p umbel-core --test history`, 2 passed, including undoing a correction; `HistoryTests.logNewestFirst` passed)
- [X] T072 [P] [US6] UI tests `apple/umbelUITests/PhotoTimelineUITests.swift`: add a photo, caption it; correct a log entry (FR-025, FR-026) (verified: `PhotoTimelineUITests`, 3 passed: the timeline and a caption, adding a photo through the system picker, a note, correcting a day and removing an entry; audits pass)
- [X] T073 [US6] Log, notes and corrections in `crates/umbel-core/src/history.rs`, the store and FFI: withdraw plus replacement in one transaction via `data-model.md` Event.supersedes_id (verified: store `notes_and_corrections` and core tests; withdrawals resolve however close together they were written, and ids are ordered within a millisecond)
- [X] T074 [US6] Care log and photo timeline in `apple/umbel/Plants/CareLogView.swift` and `PhotoTimelineView.swift` (lazy thumbnails), as chosen in T028; captions via `data-model.md` Photo.caption; accessibility check (verified: UI tests and audits; the page shows the newest photos and the last three entries with links to all, and a Note button)

**Checkpoint**: history is complete and correctable.

---

## Phase 9: User Story 7 - A calm daily reminder (Priority: P3)

**Goal**: one notification on each day something is due, with a count only, even when the app stays closed.

**Independent Test**: spec US7 over a simulated fortnight with no launch between due days.

- [X] T075 [P] [US7] Tests in `crates/umbel-core/tests/reminders.rs`: `reminders_fortnight`, `reminders_without_launch` (consecutive due days, no events), `overdue_counts_each_day`, `beyond_seven_days`, `horizon_28_days` (FR-032, SC-005) (verified: `cargo test -p umbel-core --test reminders`, 5 passed; store `reminders_and_their_record`)
- [X] T076 [P] [US7] UI tests `apple/umbelUITests/ReminderUITests.swift`: `testNoPromptUntilOn`, 9:00 by default, the chosen time kept (FR-031); and `apple/umbelTests/ReminderSchedulerTests.swift` with a fake notification center: one request per due day for 28 days, counts and no names; a plant due today added before the time gets today's reminder; after a reminder fired (including one that fired while the app was closed), neither a time change, a reopen nor off-and-on adds another that day; a request cancelled before its time suppresses nothing; after an interrupted rebuild, a planned entry is reconciled with pending and delivered notifications, and an unknown one counts as fired (accepted → interrupted → fired → reopened gives no second reminder); all removed when turned off (verified: `ReminderUITests`, 2 passed: no prompt until on, 9:00 by default, the chosen time kept after a relaunch; `ReminderSchedulerTests`, 6 passed with a fake center, covering every R7 case listed)
- [X] T077 [US7] `reminders(from, days)` in `crates/umbel-core/src/reminders.rs` and FFI: each day with anything due, projected with no further actions, and its count (research R7) (verified: core and store tests; counts plants, not plans)
- [X] T078 [US7] Scheduling in `apple/umbel/Reminders/ReminderScheduler.swift` (research R7): requests named by date, one per due day over 28 days, a count and no plant names; rebuilt at launch, after T048's signal, and on a time-zone or reminder-time change; delivery tracked with `data-model.md` Setting.key `reminder_requests` and `reminded_on` as research R7 describes; turning off removes all pending; permission asked only when reminders are turned on (verified: `ReminderSchedulerTests`; rebuilt at launch, after every change, on a hemisphere or reminder change and a time-zone change; rebuilds run one after another; on-device delivery stays with T084)
- [X] T079 [US7] Reminder controls in `apple/umbel/Settings/ReminderSettingsSection.swift`: on or off and the time (`data-model.md` Setting.key `reminders` and `reminder_time`, with Setting.value defaults); accessibility check (verified: UI tests and audits; turning on asks permission, refused it stays off and says how to allow it)

**Checkpoint**: all seven stories work together.

---

## Phase 10: Polish & cross-cutting concerns

- [X] T080 [P] Complete `library/*.yaml` for all 50 benchmark plants, each value sourced and reviewed (FR-027); rebuild and validate with `bash scripts/build-library.sh` (verified 2026-12-31: all 50 benchmark plants have entries, 51 with the general entry, and the build validates them. Toxicity only where ASPCA or an NC State profile names the species, its genus, or the genus of its former WFO name; people unknown; `rest: winter` only where a source says the plant goes dormant. At the maintainer's request the 40 drafts, and the two reviewed entries whose toxicity changed, were reviewed by a second model (gpt-6.3-astra) against the cited sources over three rounds, its findings applied (prayer plant non-toxic, four watering and two light values, toxicity effects and citations), and marked reviewed 2026-12-31)
- [X] T081 Accessibility regression pass on every screen: VoiceOver, Dynamic Type to the largest accessibility size, Reduce Motion, light and dark, contrast against the token table, state never by colour alone (FR-036, FR-037, SC-006); capture simulator screenshots into `docs/design/screens/` (verified: `ScreensUITests` walks Today, the check-in sheet, Plants, the plant page, care details, the care log and Settings in light, dark and AX5, with audits passing; 21 screenshots in `docs/design/screens/` via `scripts/screens.sh`; states have shapes as well as colour; the toast cross-fades; VoiceOver labels and custom actions are on every row; manual VoiceOver on the iPhone stays with the device runs)
- [ ] T082 Performance on the maintainer's iPhone with `two-hundred-plants`: Today within 400 ms of launch with a valid cache, the 50-photo plant's page within 500 ms of the tap (SC-007); record the device, iOS and results in the plan (deferred 2026-12-31: needs a signed build on the iPhone; simulator baseline 2026-12-31 in the plan's SC-007 row, from `PerformanceUITests`)
- [ ] T083 Offline and privacy run: network link conditioner at 100% loss; plaintext scanner over the container, logs and caches; pending notifications hold no plant names; review that no networking code, analytics or location keys exist (FR-030, FR-033 to FR-035, SC-008) (partial, 2026-12-30: no networking, analytics or location code or keys in Swift, Rust or the project; on the simulator with `today-mixed`, no plant or room name in plaintext anywhere in the container, and none in the app's own logs (only XCTest's automation logs them during UI tests); reminder bodies are counts only (`ReminderSchedulerTests`). The 100%-loss run waits for the device runs; deferred 2026-12-31 until there is a signed build to install. 2026-12-31: `scripts/check-no-network.sh` (in CI) and `scripts/privacy-scan.sh` make the review and the scan repeatable)
- [ ] T084 Run `quickstart.md` end to end, including the timed SC-001 and SC-002 runs and the on-device reminder check (two due days with the app closed; a time change after one fired), and record each scenario (deferred 2026-12-31: needs a signed build on the iPhone; on the simulator 2026-12-31, `FlowUITests` runs the SC-001 and SC-002 paths and `ReminderDeliveryUITests` one day's delivery with the app closed; see the plan)
- [ ] T085 The maintainer uses umbel daily for two weeks with test data on the iPhone; record issues found, and the sign-off in #20 (SC-009); the alpha isn't released before it (deferred 2026-12-31: needs a signed build on the iPhone)

---

## Phase 11: Verification and documentation

- [X] TV01 Fill the plan's Verification table with each command, result, and evidence; mark checks that need the device or the maintainer as Blocked until run (verified: the Verification table filled 2026-12-30; device and maintainer checks marked Blocked)
- [X] TV02 Update directly related documentation and the changelog's Unreleased section (verified: plan Revisions, contracts/core-api.md, docs/design/README.md and the CHANGELOG Unreleased section updated with each story)
- [ ] TV03 Update the release contract or issue checklists only when the maintainer asks, and only as far as the evidence supports

---

## Dependencies & Execution Order

### Phase dependencies

- **Setup (1)** → **Foundational (2)** → user stories.
- **T028** (mockup batch) blocks T029 and every screen built from it: T039 to T041,
  T059, T070, T074, T079. Non-screen work goes on while the maintainer chooses.
- **US1 (3)** first: every other story needs plants.
- **US2 (4)** needs US1; **US3 (5)** needs US2's events and Today.
- **US4 (6)** needs US3's check-ins; **US5 (7)** needs US4's engine and plant page.
- **US6 (8)** needs US2's events; can run beside US4 and US5.
- **US7 (9)** needs US2's schedule; can run beside US4 to US6.
- **Polish (10)** and **Verification (11)** last; T080 can start any time after T022.

### Within each story

Tests first and failing; core, then store, then FFI and `UmbelKit`, then screens.

### Parallel opportunities

- Setup: T002 to T007, T010, T011 together after T001.
- Foundational: T013 to T015 together; T018, T021 and T025 once their code exists; T027 and T028 beside the Rust work.
- Each story's test tasks marked [P] together.
- After US3: US6 and US7 beside US4 and US5 (US5 and US7 use separate settings files).
- T042 and T080 (writing library entries) beside any code task.

## Parallel Example: User Story 1

```bash
Task: "Store tests in crates/umbel-store/tests/plants.rs"
Task: "Library tests in crates/umbel-store/tests/care_library.rs"
Task: "UmbelKitTests/OverrideTests.swift"
Task: "UmbelKitTests/PhotoTests.swift"
Task: "UI tests apple/umbelUITests/PlantFormUITests.swift"
```

---

## Implementation Strategy

### MVP first (User Story 1)

1. Phases 1 and 2, including the mockup choice (T028).
2. Phase 3 (US1).
3. **Stop and validate** US1 on the simulator and the maintainer's iPhone.

### Incremental delivery

1. US1 → US2 → US3: the daily loop on starting values (the first build worth installing).
2. US4 and US5: the learned rhythm and seasons.
3. US6 and US7: history and the reminder.
4. Polish and verification; the alpha release is #21's.

---

## Notes

- [P] tasks = different files, no dependencies.
- [Story] maps a task to its user story; issues #9 to #20 track the same work.
- Verify tests fail before implementing.
- Never commit: after each task, stage it, propose a commit (`/speckit-git-commit`), and
  stop for review (AGENTS.md "Git Policy").
- Use test data only until kafkade-core's format reaches version 1.
- Run UI tests only through `scripts/test-ui.sh`; don't touch the keyboard or mouse while they run.
- Runs on the maintainer's iPhone are deferred (maintainer, 2026-12-29): until then, every
  screen and feature is covered by UI tests with accessibility audits (light and dark, large
  text), and device-only checks (SC-001, SC-002, SC-007, the reminder delivery) stay Blocked.

## Completion rules

- Tick a task only after its check passes, and note the evidence on the task
  line, for example `- [x] T012 … (verified: cargo test -p umbel-core passed)`.
- If the implementation contradicts the plan, stop and propose a revision for
  the plan's "Revisions" section instead of changing the design silently.
- Follow the repository's Git policy. Never commit: after each task, stage it
  and propose a commit as `/speckit-git-commit` describes, then stop.
