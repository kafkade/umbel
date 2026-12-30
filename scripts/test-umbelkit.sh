#!/usr/bin/env bash
# UmbelKit's tests (Swift Testing) on macOS, against the built UmbelFFI.xcframework.
set -euo pipefail
cd "$(dirname "$0")/.."

[[ -d apple/UmbelKit/UmbelFFI.xcframework ]] || bash scripts/build-umbelkit.sh --debug
cd apple/UmbelKit
swift test
