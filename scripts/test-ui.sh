#!/usr/bin/env bash
# UI tests on umbel's own simulator ("umbel UI"). Refuses to start while another project's
# xcodebuild UI run is active: runs share testmanagerd and interrupt each other.
# Don't use the keyboard or mouse while it runs.
set -euo pipefail
cd "$(dirname "$0")/.."

if pgrep -fl 'xcodebuild.*(test|UITests)' | grep -v -- "-project apple/umbel.xcodeproj" | grep -q .; then
  echo "test-ui.sh: another xcodebuild test run is active; try again when it finishes." >&2
  pgrep -fl 'xcodebuild.*(test|UITests)' >&2
  exit 1
fi

udid=$(bash scripts/sim.sh)
[[ -f apple/umbel/Resources/care-library.db ]] || bash scripts/build-library.sh
xcodegen --quiet --spec apple/project.yml
# Notification permission belongs to the install: start each run from "not asked".
xcrun simctl uninstall "$udid" com.kafkade.umbel 2>/dev/null || true
xcodebuild test -project apple/umbel.xcodeproj -scheme umbel \
  -destination "platform=iOS Simulator,id=$udid" \
  -only-testing:umbelUITests -quiet "$@"
