---

description: "Task list for spec 002, first run"
---

# Tasks: first run

**Input**: Design documents from `/specs/002-first-run/`

**Prerequisites**: [plan.md](plan.md) (approved 2027-01-01), [spec.md](spec.md) (accepted
2027-01-01), [research.md](research.md), [data-model.md](data-model.md),
[contracts/core-api.md](contracts/core-api.md),
[contracts/first-run-ui.md](contracts/first-run-ui.md), [quickstart.md](quickstart.md)

**Tests**: Requested: the plan's Verification table names a test for every FR and SC.
Write each group's tests first and see them fail.

**Organization**: by user story, so each can be built and shown on its own.

**Gate**: generating these tasks doesn't authorize implementation. Start T001 only when
the maintainer accepts this list and says to implement (constitution III). No screen
task (T016 onwards) starts before T002 records the chosen mockups (FR-017).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: the user story (US1 to US3)
- Paths are from the repository root
- Every task that builds a screen includes that screen's accessibility check:
  VoiceOver labels, traits and focus, Dynamic Type to AX5, Reduce Motion, light and
  dark (FR-015)

## Phase 1: Setup (mockups first)

**Purpose**: the chosen design for every first-run screen, before any is built (FR-017,
research R5).

- [x] T001 Mock up the welcome, the hemisphere question (suggested Northern, suggested Southern, nothing suggested), the add-plant step with "Not now", and Today after the first plant, each in light, dark and the largest text size, by extending the generator in `docs/design/mockups/batch.py` (reusing `build.py`) into `docs/design/mockups/img/`; draft the welcome's two sentences and the one-sentence privacy promise on them (spec Assumptions; FR-002, FR-003, FR-016), test data only; mark the recommended option on each sheet and show them to the maintainer (done: `docs/design/mockups/first_run.py`, 21 screens and two sheets, `img/first-run-sheet.webp` and `img/first-run-sheet-ax5.webp`; shown to the maintainer 2027-01-01)
- [x] T002 Record the maintainer's choice, the final welcome wording and privacy sentence in a "First run" section of `docs/design/README.md` (maintainer decision; no screen task starts before this); check the privacy sentence against PRODUCT.md and 1.0's scope now, and against the privacy notice when #27 exists (FR-003) (done: chosen by the maintainer 2027-01-01, welcome A and the privacy sentence that stays true with backups and sync; recorded in docs/design/README.md "First run"; mockups regenerated with it)

---

## Phase 2: Foundational (blocking prerequisites)

**Purpose**: the setting, the rules and the region table in Rust, through UmbelKit.

**⚠️ CRITICAL**: no user story work starts until this phase is done.

### Tests for the foundation

- [x] T003 [P] Write `crates/umbel-core/tests/first_run.rs`: `first_run_finished` for every row of the rule in [data-model.md "When the first run is finished"](data-model.md#when-the-first-run-is-finished), and `SettingKey::FirstRun` accepting only the values of data-model.md `setting.first_run` (verified: `cargo test -p umbel-core --test first_run` passed)
- [x] T004 [P] Write `crates/umbel-core/tests/regions.rs`: `suggested_hemisphere` gives `south` for each southern code and `RE`, `YT`, `BV`; `north` for `US`, `GB`, `JP`, `SO`, `GF`, `GP`, `MQ`; nothing for the nine codes across the equator, `001`, `150`, `419`, `ZZ`, other unknown codes and `""`; and that lowercase input is upper-cased (research R3, data-model.md "Region hemispheres") (verified: `cargo test -p umbel-core --test regions` passed; `CC`, `CX`, `TK` added to the hand-placed southern codes, plan Revisions)
- [x] T005 [P] Add the `first_run` cases to `crates/umbel-store/tests/settings.rs`: `choose_first_run_hemisphere` writes the hemisphere and `started` in one transaction (a failed write leaves neither); `finish_first_run` writes `done` and is idempotent; `started` is refused once `done` (data-model.md `setting.first_run` transitions); a library with a hemisphere and no `first_run` reads as finished; after `choose_first_run_hemisphere` the `setting` table holds only keys in `SettingKey::ALL` and no value holds a region code (FR-006); and in `crates/umbel-store/tests/fixtures.rs`, every fixture has hemisphere `north` and `first_run` `done` (verified: `cargo test -p umbel-store --test settings --test fixtures` passed)

### Implementation for the foundation

- [x] T006 Add `SettingKey::FirstRun` (`first_run`; values per data-model.md `setting.first_run`; no default) to `SettingKey`, `ALL`, `as_str` and `check` in `crates/umbel-core/src/model.rs` (verified: `bash scripts/check-rust.sh` passed; migration step 1's key check gains `first_run`, fingerprint updated, plan Revisions)
- [x] T007 Write `crates/umbel-core/src/first_run.rs` with `first_run_finished(first_run, hemisphere_chosen, has_plants)` implementing data-model.md's rule, exported from `crates/umbel-core/src/lib.rs` (depends on T006) (verified: core `first_run` tests passed)
- [x] T008 [P] Write `crates/umbel-core/src/regions.rs`: the table of every assigned ISO 3166-1 alpha-2 code as north or south per research R3 (the southern list, the nine left out, the hand-placed `RE`, `YT`, `BV`, `GF`, `GP`, `MQ`), with a comment crediting Natural Earth 1:50m admin-0 (public domain) and the 90% land rule, and `suggested_hemisphere(region: &str) -> Option<Hemisphere>` per data-model.md "Region hemispheres" (lookup): upper-case the input; codes across the equator, world regions (`001`, `150`, `419`), unknown codes and `""` give `None`; exported from `crates/umbel-core/src/lib.rs` (verified: core `regions` tests passed; all 249 codes placed once)
- [x] T009 Add `choose_first_run_hemisphere` and `finish_first_run` to `crates/umbel-store/src/settings.rs` (one transaction each, through `set_settings`; refuse `started` after `done`), and a `first_run_finished()` that reads `first_run`, the hemisphere and whether any plant exists (active or archived) and calls `umbel_core::first_run_finished` (depends on T006, T007) (verified: store `settings` tests passed)
- [x] T010 Make every fixture in `crates/umbel-store/src/fixtures.rs` set hemisphere `north` and `first_run` `done` (data-model.md "Fixtures"), and drop the first-launch tap for fixture launches from `XCUIApplication.umbel(fixture:…)` in `apple/umbelUITests/Support.swift` (depends on T009) (verified: store `fixtures` tests passed; `Support.swift` and `CoverageUITests` adapted, compiled with `xcodebuild build-for-testing`; UI run pending, another project's UI tests were running)
- [x] T011 Add `first_run_finished` to the `Settings` record, the methods `choose_first_run_hemisphere(hemisphere, now)` and `finish_first_run(now)`, and the free function `suggested_hemisphere(region) -> Option<Hemisphere>` in `crates/umbel-ffi/src/library.rs`, per [contracts/core-api.md](contracts/core-api.md) (depends on T008, T009) (verified: `cargo test -p umbel-ffi` passed, `the_first_run_starts_and_finishes`)
- [x] T012 [P] Write `apple/UmbelKit/Tests/UmbelKitTests/FirstRunTests.swift`: a new library isn't finished; `chooseFirstRunHemisphere` then `addPlant` makes it finished even without `finishFirstRun`; `finishFirstRun` alone makes it finished; `suggestedHemisphere("AU")` is `.south`, `("EC")` is `nil` (verified: `bash scripts/test-umbelkit.sh`: FirstRunTests passed, 19 tests)
- [x] T013 Add `chooseFirstRunHemisphere(_:)`, `finishFirstRun()` and `static suggestedHemisphere(region:)` to `apple/UmbelKit/Sources/UmbelKit/UmbelKit.swift` per contracts/core-api.md; run `bash scripts/build-umbelkit.sh --debug`, `bash scripts/check-rust.sh` and `bash scripts/test-umbelkit.sh` (depends on T011, T012) (verified: `build-umbelkit.sh --debug`, `check-rust.sh` and `test-umbelkit.sh` passed; app and test targets build)

**Checkpoint**: the rules and the setting work and are tested on Linux and macOS; the app
is unchanged.

---

## Phase 3: User Story 1 - From a new install to my first plant in Today (Priority: P1) 🎯 MVP

**Goal**: welcome, hemisphere (suggested from the region), add a plant, land on Today.

**Independent Test**: on a new install, reach Today with a plant in under a minute,
once with a kind from the library and once with a name only, with no account, sign-up
or permission prompt (spec US1).

### Tests for User Story 1

- [x] T014 [P] [US1] Write `apple/umbelUITests/FirstRunUITests.swift` per [contracts/first-run-ui.md](contracts/first-run-ui.md) and quickstart 3: the library-kind path (search "devil's ivy", add, Today shows it), the name-only path (the plant in "Home"), no notification, camera, photo or location prompt on either path (FR-012, FR-014, SC-004), the region cases with `-AppleLocale en_US`, `en_AU`, `es_EC` and `en_001` (SC-007; Continue waits when nothing is preselected; a changed preselection is what's saved), no step, switch or prompt about reminders on any path (FR-013), closing on the add-plant step and relaunching (the welcome, with the saved hemisphere selected), and a fixture library opening on Today with no first run (verified: `FirstRunUITests` 7 passed)
- [x] T015 [P] [US1] Update `FlowUITests.testFirstPlantFromTheLibrary` in `apple/umbelUITests/FlowUITests.swift` to start at the welcome (SC-001's simulator stand-in), `apple/umbelUITests/LaunchUITests.swift` to the new first screen, and `apple/umbelUITests/CoverageUITests.swift`: after Repair, expect the first run's welcome and walk it (the simulated library is new), and take its first-launch test through the welcome (verified: `FlowUITests`, `LaunchUITests`, `CoverageUITests` passed; full UI run 50 passed)

### Implementation for User Story 1

- [x] T016 [US1] Replace `AppState.firstLaunch` with `.firstRun` (not finished) and `.hemisphereOnly` (finished without a hemisphere) in `apple/umbel/App/AppModel.swift`, from `Settings.firstRunFinished` and `hemisphere`; add `chooseFirstRunHemisphere`, `finishFirstRun` and `suggestedHemisphere` (reading `Locale.current.region?.identifier`, never logged) (depends on T013) (verified: `FirstRunUITests` and the full UI run)
- [x] T017 [US1] Rename `apple/umbel/App/FirstLaunchView.swift` to `apple/umbel/App/HemisphereStep.swift` (struct `HemisphereStep`) and turn it into the hemisphere step per the chosen mockup: preselect the suggestion (or the saved hemisphere), the note "Suggested from your region setting" when suggested, nothing selected and Continue disabled when there's no suggestion, the existing location note; it saves through `chooseFirstRunHemisphere` in the first run and `setHemisphere` for `.hemisphereOnly` (FR-006) (verified: `FirstRunUITests.testTheRegionSuggestsAHemisphere`; the suggestion note is read after the choices, contracts/first-run-ui.md revised)
- [x] T018 [US1] Write `apple/umbel/App/FirstRunView.swift`: the welcome (per T002's wording), then the hemisphere step, then the add-plant step, in one `NavigationStack` with the identifiers of contracts/first-run-ui.md; after the plant is added or "Not now" is chosen, call `finishFirstRun` and show Today (FR-001, FR-002, FR-005, FR-008, FR-009, FR-010); a failed write keeps the person on the step and says so (data-model.md `setting.first_run`) (verified: `FirstRunUITests`)
- [x] T019 [US1] Let `apple/umbel/Plants/AddPlantFlow.swift` be embedded as the add-plant step: `LibrarySearch` and `PlantForm` unchanged, a "Not now" action in place of Cancel, a callback when the plant is saved and one for "Not now"; a failed save keeps the person on the step with their input (FR-007, spec edge case "saving the first plant fails") (verified: `FirstRunUITests` library-kind, name-only and Not now paths)
- [x] T020 [US1] Show `FirstRunView` for `.firstRun` and `HemisphereStep` alone for `.hemisphereOnly` (research R4) in `apple/umbel/App/RootView.swift` (verified: full UI run; `.hemisphereOnly` only by review)
- [x] T021 [US1] Make `XCUIApplication.umbel()` in `apple/umbelUITests/Support.swift` walk a new library's first run (welcome, hemisphere Continue, "Not now") so every existing UI test starts where it does today; run `bash scripts/test-app.sh` and `bash scripts/test-ui.sh -only-testing:umbelUITests/FirstRunUITests -only-testing:umbelUITests/FlowUITests -only-testing:umbelUITests/LaunchUITests` (verified: full UI run through `scripts/test-ui.sh`: 50 passed, 2 skipped by design)

**Checkpoint**: US1 works end to end on the simulator and every existing UI test passes.

---

## Phase 4: User Story 2 - The first run with VoiceOver, large text and Reduce Motion (Priority: P1)

**Goal**: the same first run, as quick, for everyone (FR-015).

**Independent Test**: the first run with VoiceOver, at AX5 and with Reduce Motion, in
light and dark (spec US2).

### Tests for User Story 2

- [x] T022 [P] [US2] Add the welcome, the hemisphere step (suggested and not) and the add-plant step to `apple/umbelUITests/ScreensUITests.swift` in light, dark and AX5, each with `app.audit()` (SC-005); in `FirstRunUITests`, check each step title has the header trait and the preselected choice the selected trait (verified: `ScreensUITests` passed in light, dark and AX5 with `app.audit()`; header traits by review, XCUITest can't read them)

### Implementation for User Story 2

- [x] T023 [US2] In `apple/umbel/App/FirstRunView.swift` and `apple/umbel/App/HemisphereStep.swift`: move VoiceOver focus to each step's title when it appears (`AccessibilityFocusState`), read the suggestion note with the question, stack the choices and scroll at accessibility sizes, and cross-fade between steps under Reduce Motion with nothing timed (FR-015, FR-016; research R4) (verified: audits at AX5 pass; the lockup shrinks at accessibility sizes; focus and Reduce Motion by review)
- [x] T024 [US2] Run `bash scripts/test-ui.sh -only-testing:umbelUITests/ScreensUITests -resultBundlePath /tmp/screens.xcresult` and `bash scripts/screens.sh /tmp/screens.xcresult` to refresh `docs/design/screens/`; compare with the chosen mockups (verified: `scripts/screens.sh`; `docs/design/screens/*-first-run-*.webp` match the chosen mockups)

**Checkpoint**: every first-run screen passes the audit at AX5 in light and dark.

---

## Phase 5: User Story 3 - Not now: add a plant later (Priority: P2)

**Goal**: leaving without a plant lands on Today's empty state, for good (FR-009,
FR-011).

**Independent Test**: leave the add-plant step; Today's empty state shows, and the first
run doesn't come back after relaunch or after deleting every plant (spec US3).

### Tests for User Story 3

- [x] T025 [P] [US3] Add to `apple/umbelUITests/FirstRunUITests.swift`: "Not now" shows Today's "No plants yet" with no urging message; relaunch still shows Today; add then delete the only plant, relaunch: Today's empty state, no first run (SC-006) (verified: `testNotNowLandsOnTodayForGood`, `testDeletingEveryPlantDoesNotBringItBack` passed)

### Implementation for User Story 3

- [x] T026 [US3] Check Today's empty state after "Not now" in `apple/umbel/Today/TodayView.swift` (`NoPlantsYet`): one way to add a plant and no urging copy (FR-009, FR-016); change it only if T025 shows a gap ("Not now" itself is wired in T018) (verified: T025 passed; Today's empty state unchanged)

**Checkpoint**: all three stories work on their own.

---

## Phase 6: Polish & cross-cutting concerns

- [x] T027 [P] Add a first-run path to `apple/umbelUITests/PrivacyUITests.swift` so the scan covers a library made by the first run, then run `bash scripts/privacy-scan.sh` and `bash scripts/check-no-network.sh` (FR-004, SC-004); the region itself is covered by T005, since a two-letter code can't be scanned for (verified: `PrivacyUITests` now starts through the first run via `XCUIApplication.umbel()`; `scripts/privacy-scan.sh` and `scripts/check-no-network.sh` passed)
- [x] T028 [P] Document `-AppleLocale` for the region tests and the fixtures' finished first run in the "UI tests" part of `AGENTS.md` (done: AGENTS.md "UI tests"; `npm run lint:markdown` passed)
- [x] T029 Run sections 1 to 5 of `specs/002-first-run/quickstart.md` end to end and fix what fails, and build the app for macOS unsigned (`xcodebuild build -project apple/umbel.xcodeproj -scheme umbel -destination 'generic/platform=macOS' CODE_SIGNING_ALLOWED=NO`) to show the first run compiles there; Mac layouts are 1.2 (verified: check-rust, test-umbelkit, test-app, the full UI run, screens, privacy scan and no-network check passed; macOS build with `-destination 'platform=macOS,arch=arm64'` passed; the generic macOS destination also builds x86_64, which the arm64-only Rust library can't link, as before this spec)

---

## Phase 7: Verification and documentation

- [x] TV01 Fill the plan's Verification table with each command, result and evidence; mark SC-001 to SC-003 Blocked until the device runs with people (quickstart 6) (done: every row filled; SC-001 to SC-003 Blocked for people on a device; FR-003 and FR-015 Partial)
- [x] TV02 Add the first run to `## [Unreleased]` in `CHANGELOG.md` (a new person sees a short welcome and adds their first plant in under a minute; the hemisphere is suggested from the region setting) (done: CHANGELOG.md Unreleased, replacing the first-launch entry)
- [ ] TV03 Update #22's checklist only as far as the evidence supports, when the maintainer asks

---

## Dependencies & Execution Order

### Phase dependencies

- **Setup (Phase 1)**: T001 can start at once; T002 needs the maintainer.
- **Foundational (Phase 2)**: independent of Phase 1 (no screens); blocks every story.
- **US1 (Phase 3)**: needs Phase 2 and T002.
- **US2 (Phase 4)** and **US3 (Phase 5)**: need US1's screens (T016–T020); US3 needs T018 and T019, which wire "Not now".
- **Polish and Verification**: after the stories.

### Within each group

- Tests first, and see them fail.
- Core (T006–T008) before the store (T009), the store before the FFI (T011), the FFI
  before UmbelKit (T013), UmbelKit before the app (T016).
- Rebuild the bindings (`build-umbelkit.sh --debug`) after any Rust change, before app
  or UI tests.

### Parallel opportunities

- T001 with all of Phase 2.
- T003, T004 and T005 together; T008 beside T006 and T007; T010 and T011 side by side once T009 is done.
- T014 and T015 together; T022 and T025 together once US1's screens exist; T027 and T028.

## Parallel Example: the foundation

```text
Task: "Write crates/umbel-core/tests/first_run.rs (T003)"
Task: "Write crates/umbel-core/tests/regions.rs (T004)"
Task: "Add the first_run cases to crates/umbel-store/tests/settings.rs (T005)"
```

## Implementation Strategy

### MVP first (User Story 1)

1. T001–T002: mockups chosen.
2. Phase 2: the setting, the rules and the region table, tested.
3. Phase 3: the first run end to end; stop and show it.

### Incremental delivery

1. US1: a new person reaches Today with a plant.
2. US2: the same with VoiceOver, AX5 and Reduce Motion.
3. US3: "Not now" and never again.
4. Polish and verification; the people-timed runs wait for the device.

## Notes

- [P] tasks touch different files and don't depend on unfinished tasks.
- Test data only; no real plants or photos in tests, fixtures or mockups.
- Run UI tests only through `scripts/test-ui.sh`, on the "umbel UI" simulator.

## Completion rules

- Tick a task only after its check passes, and note the evidence on the task
  line, for example `- [x] T012 … (verified: cargo test -p core passed)`.
- If the implementation contradicts the plan, stop and propose a revision for
  the plan's "Revisions" section instead of changing the design silently.
- Follow the repository's Git policy. Never commit: when a phase of tasks is
  done, stage it and propose a commit as `/speckit-git-commit` describes.
