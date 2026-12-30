# Research: v1: daily care

Phase 0 of the [plan](plan.md). Each item: the decision, why, and what else was
considered. Facts about kafkade-core were read from its repository at `v0.2.2`.

## R1. Storage on kafkade-core

- **Decision**: `umbel-store` depends on `kafkade-store` and `kafkade-crypt` at tag
  `v0.2.2` (Git dependency, pinned by tag), with `rusqlite` 0.44 built as SQLCipher
  (the store's `sqlcipher` feature plus rusqlite's `bundled-sqlcipher-vendored-openssl`).
  The library is created with `kafkade_store::create(path, key, app, provider, set,
  step)` and opened with `open(path, key, app, provider, repair)`; migrations are a
  `MigrationSet` run by the store's own runner over `user_version`.
- **Rationale**: ADR 0001 D-03; kafkade-core's conventions (release tags, no branches)
  and its rule that every app uses the store's runner, not `refinery`.
- **Alternatives**: Swift-only storage (no encrypted path); SQLite without SQLCipher
  (forbidden by AGENTS.md constraint 3).

## R2. The database key

- **Decision**: the database key is random, made on first launch, kept in a
  non-synchronizable Keychain item through `KafkadeKeychain`, passed to Rust as bytes,
  and never logged. The key is saved before creating the library, so a library never
  exists without it (kafkade-core's "reusing a saved key" rule).
- **Rationale**: vault format "Local library"; ADR 0001 D-06.
- **Alternatives**: a passphrase (friction for a daily app; Protected policy is
  ldgr's); deriving from a sync key (no sync in the alpha).

## R3. Binding Rust to Swift

- **Decision**: UniFFI 0.33 (`umbel-ffi`), procedural macros, one xcframework for iOS
  device, iOS simulator and macOS; `UmbelKit` wraps the generated Swift behind one
  serial `actor`. Errors are typed enums; panics unwind into an error.
- **Rationale**: ADR 0001 D-04 and D-05; beret's working setup (`uniffi = "0.33.0"`,
  `panic = "unwind"`).
- **Alternatives**: cbindgen C interface (toku); more glue by hand.

## R4. The schedule engine (D1–D3 of the spec)

- **Decision**: a pure function in `umbel-core`:
  `schedule(plan, events, entry, today, hemisphere) -> Schedule`. Rules:
  - **Cycles**: a watering starts a cycle; within a cycle, the last "still damp" day and
    the first "dry enough" day bound when the soil became dry enough. A cycle with both
    gives an observation at their midpoint; a cycle with only "dry enough" gives an
    upper bound used only to shorten.
  - **Learning (D2 = A)**: `rhythm ← rhythm + α·(observed − rhythm)`, α = 0.5, then
    clamped to the entry's `min_days`–`max_days`. Snoozes, skips, late check-ins and
    "not sure" never contribute.
  - **Starting values (D1 = A)**: the entry's `first_check_min`–`first_check_max` band (1–3, 3–5,
    5–7) gives the first guess (its midpoint); recheck after the first "still damp" in a
    cycle is the entry's `recheck_min`, and after a second or later one `recheck_max`
    (from 1–2, 2–3, 3–7); no entry → the "most foliage" band.
  - **Anchors**: a plan's `started_on` (the local day it was created or turned on) is
    stored, so replay never depends on the clock. A new plant's water plan is due on
    that day, a first look (`newPlant`): the person doesn't know when it was last
    watered, and that first check-in starts its first cycle; this also shows a new plant
    in Today at once (SC-001). After a watering, the first guess applies. A pinned plan
    counts from the later of its last `done` and `started_on`, so turning feeding back
    on starts afresh; `started_on` is written in the same transaction as the activation.
  - **One-off dates** (a snooze, a symptom, "not sure", "still damp") belong to the
    current cycle: only the latest such event since the last watering counts, and the
    next check-in or watering ends it. Within one check-in, the first that applies wins:
    a symptom, then "not sure", then "still damp".
  - **Rounding**: the rhythm is a real number of days; the next check is the anchor plus
    the rhythm times the season factor, rounded half up, at least 1 day, in the person's
    local calendar.
  - **Seasons (D3 = A)**: a factor `1 + 0.25·w(date, hemisphere)`, where `w` is 1 at
    midwinter and 0 at midsummer, following the cosine of the day of the year; applied to
    the starting value and to new observations normalised back to a season-free rhythm,
    so a learned rhythm isn't counted twice. Off per plan.
  - **Confidence**: `first_guess` with no observation; `learning` after 1–2 observations
    since the start or the last change; `learned` after 3 or more; `pinned` for a pinned
    plan.
  - **Changes**: moved, repotted or new light return the plan to `learning` with its
    count reset; until the next watering, the next check is no later than the change's
    day plus the entry's `first_check_min` (one already sooner stays), and that cap ends
    with the watering; and until two new observations the
    rhythm used is the lower of the learned rhythm and the starting value.
  - **Symptoms**: bring the next check to the earlier of its current date and tomorrow
    (a check already due stays due); droopy with damp soil adds the
    drainage-and-roots advice; never a watering by themselves.
  - **Pinned**: the next check is the later of the last `done` and `started_on`, plus
    `pinned_days`; nothing learns.
    Check-ins, symptoms and snoozes on a pinned plan set a one-off date and never change
    the pin.
  - **Precedence**: the latest one-off date (above) if there is one, so a snooze the
    person chose always holds; otherwise the pin, or the learned rhythm with the season
    factor, capped by a recent change (above).
  - **Seasons off** for a plant: factor 1 and no feeding rest.
  - **Explanations** are structured data (a reason code plus numbers), so Swift words
    them and they can be translated.
- **Rationale**: [plant-care-science.md](../../docs/research/plant-care-science.md);
  spec FR-015 to FR-023; deterministic and property-testable (FR-020, SC-003, SC-004).
- **Alternatives**: averages of the last N cycles (D2 option B, close); a statistical
  model (unexplainable, needs data the alpha won't have).

## R5. The care library file

- **Decision**: `care-library.db`, a plain SQLite file built from source files in
  `library/` (one reviewed YAML file per plant, with sources per field) by a small Rust
  tool in the workspace, bundled read-only in the app. Names from the pinned WFO Plant
  List (CC0) and Wikidata/GRIN common names; care values written by umbel; licence CC0.
  The alpha ships the 50 benchmark plants. Lookups go through `umbel-core`, which gets
  the entry from `umbel-store` reading the file.
- **Rationale**: [care-data-sources.md](../../docs/research/care-data-sources.md)
  decisions; ADR 0002 D-01, D-09. Text sources in the repository are reviewable in pull
  requests; the built file is generated, never edited.
- **Alternatives**: JSON in the bundle (slower name search; no indexes); the library
  inside the encrypted store (ADR 0002 rejected).

## R6. Photos

- **Decision**: on import, decode, downscale to at most 2,048 px on the long side,
  re-encode HEIC at quality 0.7, and drop every metadata block (EXIF, GPS, TIFF, IPTC,
  XMP, maker notes) with Image I/O; make a 256-px thumbnail. Stored as blobs in the
  encrypted library (ADR 0002 D-07).
- **Rationale**: FR-004; privacy.
- **Alternatives**: keep the original (large, keeps location).

## R7. Notifications

- **Decision**: `UNUserNotificationCenter` with one non-repeating request for each day
  with anything due over the next 28 days (well under iOS's 64 pending), at the chosen
  time, with that day's count. `umbel-core` projects the days assuming no further
  actions, so an overdue plant counts as due each day until it's looked after. The set is
  replaced at launch, after every change, and when the time zone or reminder time
  changes, so reminders keep arriving while the app stays closed. Body: "3 plants to
  check"; never plant names (spec amendment, FR-035). Requests are named by date.
  Every rebuild records its set in the setting `reminder_requests` (dates and times
  only) in two steps: first as planned, then, once iOS has accepted every request, as
  scheduled. Requests are only ever cancelled by a rebuild, so at the next rebuild a
  scheduled entry whose time has passed has fired: the latest such date goes into the
  setting `reminded_on`, and the new set never includes a date on or before it. Requests
  cancelled before their time count for nothing. A planned entry (a rebuild interrupted
  between the two steps) whose time has passed is checked against iOS's pending and
  delivered notifications. If it's still pending it hasn't fired. If iOS can't show it
  either way, it counts as fired: after a crash, the worst case is one missed reminder
  that day, never a second one (calm over nagging). A plant that becomes due before today's time still gets today's
  reminder, and changing the time, a reopen after a closed-app reminder, or turning
  reminders off and on never brings back one that already fired. Turning reminders off removes every pending request.
  With the app closed, coverage lasts 28 days from the last rebuild.
- **Rationale**: FR-031, FR-032, SC-005; no background network or work needed.
- **Alternatives**: one pending request refreshed at launch (misses due days when the
  app isn't opened; rejected after `/speckit-analyze`); background refresh each morning
  (unreliable, battery).

## R8. Project and toolchain

- **Decision**: XcodeGen spec `apple/project.yml`, one multiplatform target `umbel`
  (iOS 26, macOS 26), unit tests (Swift Testing) and UI tests (XCTest) targets;
  `rust-toolchain.toml` 1.100.1 with `aarch64-apple-ios`, `aarch64-apple-ios-sim`,
  `aarch64-apple-darwin`; scripts `scripts/check-rust.sh`, `scripts/build-umbelkit.sh`,
  `scripts/test-umbelkit.sh`, `scripts/test-ui.sh` as in beret; CI adds `Rust` (Linux)
  and `Apple` jobs to `CI Pass`.
- **Rationale**: ADR 0001 D-07, D-10, D-11; beret's working scripts as the model (no
  code copied: the scripts are written for umbel).

## R9. Performance

- **Decision**: Today reads the `schedule` cache, never recomputes on scroll;
  recomputation runs off the main actor after each event for that plant only, and in
  full on launch if the cache is stale or the algorithm version changed. Thumbnails are
  loaded lazily. Budget, on the maintainer's iPhone (model and iOS recorded), with the
  `two-hundred-plants` fixture (200 plants, two years of events, one plant with 50
  photos): Today interactive within 400 ms of launch with a valid cache; that plant's
  page within 500 ms of the tap.
- **Rationale**: SC-007; ADR 0001 D-05.
