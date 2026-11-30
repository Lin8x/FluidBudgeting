#!/usr/bin/env bash
# Remove build output. --all also removes installed dependencies.
source "$(dirname "$0")/lib.sh"
rm -rf dist web/dist web/src/wasm/pkg apps/ios/build apps/ios/Frameworks apps/ios/FluidBudgeting.xcodeproj
find apps/ios/FluidBudgeting/Generated -type f ! -name .gitkeep -delete 2>/dev/null || true
cargo clean
[ "${1:-}" = --all ] && rm -rf web/node_modules apps/desktop/src-tauri/gen
say "Clean"
