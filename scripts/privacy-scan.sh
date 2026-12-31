#!/usr/bin/env bash
# The plaintext scan (spec FR-034, FR-035, SC-008; tasks T083): PrivacyUITests names a room, a
# plant and its notes with random markers and turns reminders on, on umbel's own simulator;
# then kafkade-testkit's scanner looks for those markers in the app's container (library,
# caches, preferences), the app's logs (umbel's own code at every level; every framework at
# Default, Error and Fault) and the simulator's notification store. Fails if
# any marker is found in plaintext, or if the UI test didn't run. Hands off the keyboard and
# mouse while it runs, as for test-ui.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

# The scanner from the kafkade-core release umbel already builds on.
tag=$(sed -nE 's/^kafkade-store = .*tag = "([^"]+)".*/\1/p' Cargo.toml)
tools=target/tools
scan=$tools/bin/kafkade-scan
if [[ ! -x "$scan" || "$(cat "$tools/kafkade-scan.tag" 2>/dev/null)" != "$tag" ]]; then
  cargo install --quiet --locked --force --git https://github.com/kafkade/kafkade-core --tag "$tag" \
    kafkade-testkit --bin kafkade-scan --root "$tools"
  echo "$tag" > "$tools/kafkade-scan.tag"
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
markers=()
for _ in 1 2 3 4; do markers+=("UMB$(openssl rand -hex 8 | tr 'a-f' 'A-F')"); done
printf '%s\n' "${markers[@]}" > "$work/markers"

# The scanner finds the markers when they're there.
mkdir "$work/control"
printf 'plant %s\n' "${markers[1]}" > "$work/control/plain.txt"
if "$scan" --markers "$work/markers" "$work/control" >/dev/null 2>&1; then
  echo "privacy-scan.sh: the scanner missed a marker in its control file" >&2
  exit 1
fi

started=$(date '+%Y-%m-%d %H:%M:%S')
TEST_RUNNER_UMBEL_PRIVACY_MARKERS="${markers[*]}" bash scripts/test-ui.sh \
  -only-testing:umbelUITests/PrivacyUITests -resultBundlePath "$work/run.xcresult" "$@"
xcrun xcresulttool get test-results summary --path "$work/run.xcresult" |
  python3 -c "import json,sys; s=json.load(sys.stdin); sys.exit(0 if s.get('passedTests')==1 and not s.get('skippedTests') else 1)" ||
  { echo "privacy-scan.sh: PrivacyUITests didn't run and pass; nothing to scan" >&2; exit 1; }

udid=$(bash scripts/sim.sh)
container=$(xcrun simctl get_app_container "$udid" com.kafkade.umbel data)
mkdir "$work/logs"
# umbel's own code (the app's binaries, the Rust core linked in) at every level.
xcrun simctl spawn "$udid" log show --start "$started" --info --debug --style compact \
  --predicate 'process == "umbel" AND (senderImagePath CONTAINS "/umbel.app/" OR subsystem BEGINSWITH "com.kafkade")' \
  > "$work/logs/umbel-own.log"
# Every framework in the process at the levels the system keeps (Default, Error, Fault).
# Not Info or Debug from Apple's frameworks: those stay in memory, and the accessibility
# runtime logs screen titles and announcements there, plant names included (decided
# 2026-12-31). Not XCTest's automation either: it runs inside the app only during UI tests
# and logs the labels it queries.
xcrun simctl spawn "$udid" log show --start "$started" --style compact \
  --predicate 'process == "umbel" AND subsystem != "com.apple.dt.xctest"' > "$work/logs/umbel.log"
notifications="$HOME/Library/Developer/CoreSimulator/Devices/$udid/data/Library/UserNotifications"
roots=("$container" "$work/logs")
if [[ -d "$notifications" ]]; then roots+=(--allow-empty "$notifications" "$notifications"); fi

"$scan" --markers "$work/markers" "${roots[@]}"
echo "privacy-scan.sh: passed: no marker in plaintext in the container, the app's logs or the notification store"
