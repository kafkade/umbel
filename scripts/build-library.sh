#!/usr/bin/env bash
# Builds the bundled care library from library/*.yaml into the app's resources.
set -euo pipefail
cd "$(dirname "$0")/.."

out="apple/umbel/Resources/care-library.db"
cargo run --quiet --release -p build-library -- --library library --out "$out"
