#!/usr/bin/env bash
# Builds umbel-ffi for iOS, the iOS simulator and macOS, generates the Swift bindings and
# assembles UmbelFFI.xcframework for the UmbelKit package.
#   bash scripts/build-umbelkit.sh            # release
#   bash scripts/build-umbelkit.sh --debug    # faster, for local work, with test fixtures
set -euo pipefail
cd "$(dirname "$0")/.."

profile=release
cargo_flag=(--release)
if [[ "${1:-}" == "--debug" ]]; then
  profile=debug
  # Debug builds can load test fixtures (tasks T026); release builds never contain them.
  cargo_flag=(--features fixtures)
fi

targets=(aarch64-apple-ios aarch64-apple-ios-sim aarch64-apple-darwin)
kit=apple/UmbelKit
generated="$kit/Sources/UmbelKit/Generated"
headers=target/umbel-ffi-headers
framework="$kit/UmbelFFI.xcframework"

for target in "${targets[@]}"; do
  cargo build -p umbel-ffi --lib ${cargo_flag[@]+"${cargo_flag[@]}"} --target "$target"
done

# Bindings come from the host build of the same code.
cargo build -p umbel-ffi --lib ${cargo_flag[@]+"${cargo_flag[@]}"}
host_lib="target/$profile/libumbel_ffi.dylib"

rm -rf "$generated" "$headers"
mkdir -p "$generated" "$headers"
cargo run --quiet -p umbel-ffi --features bindgen --bin uniffi-bindgen -- \
  generate --library "$host_lib" --language swift --out-dir "$headers"

mv "$headers"/*.swift "$generated/"
# The C header and module map go inside the framework as module UmbelFFIFFI.
mv "$headers"/umbel_ffiFFI.modulemap "$headers/module.modulemap"

rm -rf "$framework"
args=()
for target in "${targets[@]}"; do
  args+=(-library "target/$target/$profile/libumbel_ffi.a" -headers "$headers")
done
xcodebuild -create-xcframework "${args[@]}" -output "$framework" >/dev/null
echo "build-umbelkit: $framework and bindings in $generated"
