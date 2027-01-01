# Quickstart: proving the first run works

How to check spec 002 end to end once it's built. Commands are the repository's own
(AGENTS.md "Validate"); run UI tests only through `scripts/test-ui.sh`.

## 1. Core and store (any host)

```sh
bash scripts/check-rust.sh
```

Expect the region table's tests (every listed code, the nine across the equator, world
regions and unknown codes give nothing) and the finished rule's tests (every row of
[data-model.md](data-model.md#when-the-first-run-is-finished)) to pass, and the store's
`first_run` tests: `started` is written with the hemisphere, `done` is never undone,
and a library without the key but with a hemisphere reads as finished.

## 2. UmbelKit and the app's unit tests

```sh
bash scripts/build-umbelkit.sh --debug
bash scripts/test-umbelkit.sh
bash scripts/test-app.sh
```

## 3. The first run on the simulator

```sh
bash scripts/test-ui.sh -only-testing:umbelUITests/FirstRunUITests -resultBundlePath /tmp/first-run.xcresult
```

Expect, each from a new library (`-umbel-fresh`):

1. **Library kind**: welcome, hemisphere, search "devil's ivy", add; Today shows the
   plant. No notification prompt.
2. **Name only**: the same, "Add without a kind"; the plant is in "Home".
3. **Not now**: Today's "No plants yet"; after relaunch, still Today.
4. **Closing partway**: quit on the add-plant step, relaunch: the welcome, with the
   saved hemisphere preselected.
5. **Region**: `-AppleLocale en_AU` preselects Southern; `en_US` Northern; `es_EC` and
   `en_001` nothing, and Continue waits for a choice (SC-007).
6. **Existing library**: `-umbel-fixture today-mixed` opens on Today with no first run.

## 4. Accessibility and screens

```sh
bash scripts/test-ui.sh -only-testing:umbelUITests/ScreensUITests -resultBundlePath /tmp/screens.xcresult
bash scripts/screens.sh /tmp/screens.xcresult
```

Expect the first-run screens in light, dark and AX5 in `docs/design/screens/`, each
passing `app.audit()`.

## 5. No network, nothing identifying

```sh
bash scripts/check-no-network.sh
bash scripts/privacy-scan.sh
```

Expect both to pass; the region code appears in no log and no file in the container.

## 6. People (device runs, SC-001 to SC-003)

On an iPhone with a signed build (after the Developer Program enrollment): three people
new to umbel, then one who uses VoiceOver daily, each from a new install to their plant
in Today, timed; then ask each what umbel does and what it promises about their data.
Record the device, iOS version, times and answers in the plan's Verification table.
