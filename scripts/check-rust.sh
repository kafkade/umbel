#!/usr/bin/env bash
# Formatting, lints and tests for the Rust workspace. Runs on Linux and macOS.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
