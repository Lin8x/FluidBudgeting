#!/usr/bin/env bash
# Builds the shared Rust core for iOS and generates its Swift bindings.
#   apps/ios/Frameworks/FluidBudgetingCore.xcframework  (device + simulator)
#   apps/ios/FluidBudgeting/Generated/*.swift / *.h / module.modulemap
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
cd "$root"

profile="${PROFILE:-release}"
flag=$([ "$profile" = release ] && echo --release || echo)
targets=(aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios)
rustup target add "${targets[@]}" >/dev/null

export IPHONEOS_DEPLOYMENT_TARGET=17.0
for t in "${targets[@]}"; do
  cargo build -p fluidbudgeting-ffi --lib $flag --target "$t"
done

# Bindings come from the compiled library's metadata (UniFFI library mode).
cargo run -q -p fluidbudgeting-ffi --features cli --bin uniffi-bindgen -- \
  generate --library "target/aarch64-apple-ios/$profile/libfluidbudgeting_ffi.a" \
  --language swift --out-dir "$here/FluidBudgeting/Generated"

gen="$here/FluidBudgeting/Generated"
hdr="$(mktemp -d)"
cp "$gen/fluidbudgeting_ffiFFI.h" "$hdr/"
# The C header and module map travel inside the xcframework (as module.modulemap);
# only the Swift file stays in Generated/.
cp "$gen/fluidbudgeting_ffiFFI.modulemap" "$hdr/module.modulemap"
rm -f "$gen/fluidbudgeting_ffiFFI.modulemap" "$gen/fluidbudgeting_ffiFFI.h"

sim="target/ios-sim-universal/$profile"
mkdir -p "$sim"
lipo -create "target/aarch64-apple-ios-sim/$profile/libfluidbudgeting_ffi.a" "target/x86_64-apple-ios/$profile/libfluidbudgeting_ffi.a" \
  -output "$sim/libfluidbudgeting_ffi.a"

out="$here/Frameworks/FluidBudgetingCore.xcframework"
rm -rf "$out"
mkdir -p "$here/Frameworks"
xcodebuild -create-xcframework \
  -library "target/aarch64-apple-ios/$profile/libfluidbudgeting_ffi.a" -headers "$hdr" \
  -library "$sim/libfluidbudgeting_ffi.a" -headers "$hdr" \
  -output "$out"
rm -rf "$hdr"
echo "Built $out"
