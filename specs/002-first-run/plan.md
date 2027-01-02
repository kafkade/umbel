# Implementation Plan: first run

**Branch**: `002-first-run` | **Date**: 2027-01-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/002-first-run/spec.md`

## Summary

Give a new person a short first run before Today: a welcome that says what umbel is and
its privacy promise in one sentence, the hemisphere question preselected from the
device's region setting (spec D1), then spec 001's add flow with "Not now", landing on
Today. One new setting, `first_run`, in the encrypted library records it's finished;
`umbel-core` decides when it is and which hemisphere a region suggests, from a table
measured once from public-domain geography (research R1–R3). SwiftUI adds one
`FirstRunView` in place of today's first-launch screen (R4), built only after its
mockups are chosen (R5). No network, no account, no new permission.

## Technical Context

**Language/Version**: Swift 6 (language mode 6), Rust 1.100.1

**Primary Dependencies**: as spec 001: SwiftUI; kafkade-core `v0.2.2`; UniFFI 0.33;
rusqlite with SQLCipher. Nothing new. Foundation's `Locale.current.region` for the
region setting.

**Storage**: `library.db`, one new setting key (`first_run`); no schema change or
migration ([data-model.md](data-model.md))

**Testing**: `cargo test` (core and store, Linux and macOS); Swift Testing (UmbelKit,
app unit tests); XCTest UI tests on the "umbel UI" simulator, with `-AppleLocale` for
regions; people timed on a device for SC-001 to SC-003

**Target Platform**: iOS 26 first; the same target builds for macOS 26 and iPadOS 26,
which run the same flow without their own layouts (1.2)

**Project Type**: mobile app with a Rust core (XcodeGen project, Cargo workspace)

**Performance Goals**: from opening a new install to the first plant in Today in under a
minute for a person (SC-001); each step appears with no visible wait (no call into Rust
per frame; the region lookup is one call)

**Constraints**: offline; encrypted at rest; no location, no permission before a feature
needs it; Dynamic Type to AX5; Reduce Motion; light and dark

**Scale/Scope**: 3 user stories, 17 functional requirements, 7 success criteria; 3 new
steps (welcome, hemisphere with suggestion, add-plant step), about 250 country and
territory codes in the region table

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
| --- | --- | --- |
| I. AGENTS.md governs | Follows the product constraints (no account, no network, calm, mockups first, no copied data), the architecture boundaries (pure lookups in `umbel-core`, settings in `umbel-store`, UI in Swift) and the Git policy | Pass |
| II. Product truth and scope | Traces to #22 and 1.0; keeps V1-1, V1-2, V1-5, V1-8 and V1-9 from spec 001; the spec's out-of-scope list stands (no tours, restore, import, sharing) | Pass |
| III. Maintainer approval gates | Spec accepted and plan approved 2027-01-01; implementation not authorized | Pass |
| IV. Evidence over claims | Every FR and SC has a named check below; results start Pending; the people-timed criteria are marked for the device runs | Pass |
| V. Git and tracker boundaries | Agents stage and propose commits; this plan changes no issue | Pass |
| VI. Specs are not releases | Implementation adds Unreleased entries; it ships in 1.0.0 (#30) | Pass |

Re-checked after Phase 1 design: still Pass. The region table is public geography
measured from Natural Earth (public domain) and written by umbel, credited, with no
data copied (product constraint 6); the region code is never stored or sent
(constraint 3).

## Project Structure

### Documentation (this feature)

```text
specs/002-first-run/
├── plan.md              # This file
├── research.md          # R1–R6
├── data-model.md        # the first_run setting, the region table
├── quickstart.md        # how to prove it works
├── contracts/
│   ├── core-api.md      # UmbelKit additions
│   └── first-run-ui.md  # the steps, identifiers and accessibility
└── tasks.md             # /speckit-tasks (not created by this command)
```

### Source Code (repository root)

```text
crates/
├── umbel-core/src/
│   ├── model.rs           # SettingKey::FirstRun and its values
│   ├── first_run.rs       # new: first_run_finished (the rule in data-model.md)
│   └── regions.rs         # new: the region table and suggested_hemisphere
├── umbel-core/tests/first_run.rs   # new
├── umbel-store/src/settings.rs     # choose_first_run_hemisphere, finish_first_run
├── umbel-store/src/fixtures.rs     # fixtures set hemisphere north, first_run done
├── umbel-store/tests/settings.rs   # the first_run cases
└── umbel-ffi/src/library.rs        # Settings.first_run_finished; the new calls

apple/
├── UmbelKit/Sources/UmbelKit/UmbelKit.swift   # chooseFirstRunHemisphere, finishFirstRun, suggestedHemisphere
├── umbel/App/AppModel.swift        # state: .firstRun when not finished
├── umbel/App/RootView.swift        # FirstRunView, or HemisphereStep alone
├── umbel/App/FirstRunView.swift    # new: welcome, hemisphere, add-plant step
├── umbel/App/HemisphereStep.swift # renamed from FirstLaunchView.swift: the hemisphere step (and the hemisphere-only case)
├── umbel/Plants/AddPlantFlow.swift # lets the first run use LibrarySearch and PlantForm with "Not now"
├── umbelUITests/FirstRunUITests.swift  # new
├── umbelUITests/Support.swift      # XCUIApplication.umbel walks the first run
├── umbelUITests/FlowUITests.swift  # SC-001's stand-in through the welcome
└── umbelUITests/ScreensUITests.swift   # the first-run screens

docs/design/
├── README.md                       # the chosen first-run mockups
└── mockups/                        # generator additions and images
```

**Structure Decision**: the existing workspace and app target; no new crate, package or
target. Pure rules and data go in `umbel-core`, the setting in `umbel-store`, the
screens in the app.

## Complexity Tracking

No constitution violations.

## Architecture decisions

- None. The first run fits ADR 0001 (pure core, store, Swift UI) and ADR 0002 (settings
  as state in the encrypted library); research R1–R4 record the smaller choices.

## Data, security, and recovery design *(mandatory)*

- **Migrations and compatibility**: no schema or format change; one new setting key.
  Libraries made before this feature have a hemisphere and no `first_run`, so they count
  as finished and never see the first run. Older builds ignore the key. The data schema
  version doesn't change.
- **Failure and interruption handling**: the hemisphere and `first_run = started` are
  one transaction; a failed write leaves neither and keeps the person on the step. A
  failed first plant leaves `first_run` unfinished and the person on the add-plant step
  with their input (spec 001's storage-full handling). If the app stops after the plant
  is saved but before `done`, the plant itself makes the first run finished. Closing at
  any step restarts from the welcome with saved choices kept.
- **Security boundaries**: unchanged. The first run opens the library only through
  `kit.open()`; spec 001's error screens show before it when the library can't be
  opened, and it never creates a library over one that exists. The region code crosses
  into Rust once, for a pure lookup; it's never stored, logged or sent. No network, no
  location, no new permission; `check-no-network.sh` and `privacy-scan.sh` cover it.
- **Unchanged guarantees**: spec 001's add flow, Today, schedules, reminders (off, and
  permission only when turned on in Settings), encryption and error screens.

## Verification *(mandatory)*

| Criterion | Command or procedure | Result | Evidence |
| --- | --- | --- | --- |
| FR-001 | `FirstRunUITests` (new library shows it; fixture library doesn't); core `first_run_finished` tests | Pending | |
| FR-002 | Review of the chosen welcome against the mockups; `FirstRunUITests` checks the welcome's elements | Pending | |
| FR-003 | Review of the privacy sentence against PRODUCT.md and 1.0's scope now; against the privacy notice (#27) when it exists (Blocked until then) | Pending | |
| FR-004 | Review: no account or personal fields; `scripts/check-no-network.sh`; `FirstRunUITests` paths | Pending | |
| FR-005 | `FirstRunUITests`: the add-plant step after the welcome and the hemisphere | Pending | |
| FR-006 | Core `regions` tests; store `choose_first_run_hemisphere` test; `FirstRunUITests` with `-AppleLocale`; store test: only known setting keys, no region stored (T005) | Pending | |
| FR-007 | `FirstRunUITests` library-kind and name-only paths use spec 001's search and form | Pending | |
| FR-008 | `FirstRunUITests`: after Add, Today shows the plant and the first run is finished | Pending | |
| FR-009 | `FirstRunUITests` "Not now": Today's empty state; not shown after relaunch | Pending | |
| FR-010 | `FirstRunUITests`: no sample offered; a new library has no plants until one is added | Pending | |
| FR-011 | Core `first_run_finished` tests; `FirstRunUITests` relaunch after deleting the only plant | Pending | |
| FR-012 | `FirstRunUITests`: no notification prompt on any path (permission starts unasked) | Pending | |
| FR-013 | Review: no reminder step; `ReminderUITests.testNoPromptUntilOn` still passes | Pending | |
| FR-014 | `FirstRunUITests`: no camera or photo prompt unless a photo is chosen | Pending | |
| FR-015 | `ScreensUITests` first-run screens in light, dark and AX5 with `app.audit()`; Reduce Motion review | Pending | |
| FR-016 | Review against the mockups: no timers, streaks, badges or urging copy | Pending | |
| FR-017 | Mockups in `docs/design/` and the maintainer's recorded choice before the screens are built | Pending | |
| SC-001 | Three people new to umbel, timed on a device (quickstart 6); simulator stand-in `FlowUITests.testFirstPlantFromTheLibrary` | Pending | |
| SC-002 | A tester who uses VoiceOver daily, timed on a device (quickstart 6) | Pending | |
| SC-003 | Each tester describes umbel after the welcome (quickstart 6) | Pending | |
| SC-004 | `FirstRunUITests` every path; `scripts/check-no-network.sh` | Pending | |
| SC-005 | `ScreensUITests` and `app.audit()` at AX5, light and dark | Pending | |
| SC-006 | Core `first_run_finished` tests; `FirstRunUITests` relaunches; fixture libraries open on Today | Pending | |
| SC-007 | `FirstRunUITests` with `-AppleLocale en_US`, `en_AU`, `es_EC`, `en_001`; core `regions` tests | Pending | |

## Revisions

### 2027-01-01: after `/speckit-analyze` (approved by the maintainer)

- Tasks: "Not now" is wired in US1 (T018, T019), so the test helper works before US3;
  `CoverageUITests` is updated (T015); T008 cites data-model.md "Region hemispheres";
  the region is checked by a store test instead of a scan (T005, T027);
  `FirstLaunchView.swift` becomes `HemisphereStep.swift` (T017); T014 checks there's no
  reminder step; T029 builds for macOS; T007 and T010 are no longer marked parallel.
- Verification: FR-003 is reviewed against PRODUCT.md until the privacy notice (#27)
  exists; FR-006 uses the store test.
- The hemisphere-only state stays, as a defensive case (research R4).
- Spec amended: FR-001's wording, and the 90% rule in Assumptions.

## Approval

| Date | Gate | Decision |
| --- | --- | --- |
| 2027-01-01 | Plan | Approved by the maintainer as written (research R1–R6, the data model and both contracts). Tasks may be generated; implementation isn't authorized yet. |
