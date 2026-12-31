# Quickstart: validate v1: daily care

How to prove the alpha works, once it's built. Commands are planned here; the tasks
create the scripts.

## Prerequisites

- Apple silicon Mac with Xcode 27, XcodeGen, rustup (installs the toolchain pinned in
  `rust-toolchain.toml`), Node (pinned in `.node-version`).
- Your team id in the ignored `apple/Config/Local.xcconfig` for device builds.
- A simulator of your own for UI tests (`scripts/test-ui.sh` creates "umbel UI"), never
  the shared one other kafkade apps use; the script checks `ps` for another project's
  `xcodebuild` UI run first.
- Test data only (kafkade-core format version 0).

## Checks

```sh
npm ci --ignore-scripts --no-fund --no-audit && npm run lint:markdown
bash scripts/check-rust.sh          # fmt, clippy -D warnings, tests, property tests (any host)
bash scripts/build-library.sh       # builds care-library.db from library/*.yaml and validates it
bash scripts/build-umbelkit.sh      # UniFFI bindings and UmbelFFI.xcframework
bash scripts/test-umbelkit.sh       # UmbelKit tests against a real encrypted library
xcodegen --spec apple/project.yml
bash scripts/test-app.sh            # app unit tests only (skips umbelUITests)
bash scripts/test-ui.sh             # UI tests on the dedicated "umbel UI" simulator
bash scripts/check-no-network.sh    # the Release build links and imports no networking (FR-033)
bash scripts/privacy-scan.sh        # markers through the UI, then the plaintext scanner (FR-034, FR-035)
```

## Scenarios

| Story | Scenario | Expected |
| --- | --- | --- |
| US1 | Add "devil's ivy" from the library, a photo from the simulator's library, in "Kitchen" | *Epipremnum aureum* chosen; toxicity per animal shown; the saved photo has no EXIF or GPS (checked by the UmbelKit test reading the blob) |
| US2 | Load the fixture `today-mixed` (2 due, 1 earlier, 1 later), clear Today with gestures, undo one | Counts and sections right; the later plant never shows; undo restores the exact schedule |
| US3 | For the fixture plant, check in still damp, then dry enough and water, then droopy with damp soil | Next checks and messages match `core-api.md` reasons; no watering suggested on droopy + damp |
| US4 | `cargo test -p umbel-core --test rhythm` replays the histories in `crates/umbel-core/tests/histories/` | Same output on every run; snoozes and skips never lengthen; clamped to the entry's limits; pinned unchanged |
| US5 | The same history at 21 December and 21 June, north and south, and seasons off | Winter later by at most a quarter; hemispheres mirror; off means no change |
| US6 | Fixture with a year of history and 50 photos; correct one check | Log order right; rhythm follows the correction; plant page opens without a wait |
| US7 | `cargo test -p umbel-core --test reminders` over a simulated fortnight with no launch between due days; then on the device, reminders on with plants due on two days in a row, the app left closed; change the time after a reminder has fired | Exactly one reminder on each due day, none otherwise, even with the app closed; no second reminder after the time change; a count and no plant names |
| V1-9 | Run the app under the network link conditioner set to 100% loss, and inspect its container | Everything works; kafkade-testkit's plaintext scanner finds no plant data |
| SC-001 | On the device, from a fresh install: time adding a first plant from the library until it shows in Today | Under one minute |
| SC-002 | Load `twenty-plants` (5 due); time opening Today, checking in or snoozing each, and closing | Under 2 minutes; one gesture per action |
| SC-007 | Load `two-hundred-plants`; time launch to an interactive Today (valid cache), and the tap to the 50-photo plant's page | Within 400 ms and 500 ms on the maintainer's iPhone |
| Mockups | The batch for the remaining screens in `docs/design/` | The maintainer's choice is recorded before those screens are built |
| A11y | VoiceOver and Accessibility XXXL on Today, check-in and plant page; light and dark | Every row and action reachable and read; nothing cut off |

Record each result, with the device and OS build, in the plan's Verification table.
