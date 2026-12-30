#!/usr/bin/env bash
# The app's unit tests (umbelTests) on umbel's own simulator. Never runs the UI tests:
# those go through test-ui.sh only.
set -euo pipefail
cd "$(dirname "$0")/.."

udid=$(bash scripts/sim.sh)
[[ -f apple/umbel/Resources/care-library.db ]] || bash scripts/build-library.sh
xcodegen --quiet --spec apple/project.yml
xcodebuild test -project apple/umbel.xcodeproj -scheme umbel \
  -destination "platform=iOS Simulator,id=$udid" \
  -skip-testing:umbelUITests -quiet
