#!/usr/bin/env bash
# Run the app with live reload.
#   scripts/dev.sh [web|desktop|server|android|ios]   (default: web)
source "$(dirname "$0")/lib.sh"
case "${1:-web}" in
  web) pnpm --dir web run dev ;;
  desktop) (cd web && pnpm exec tauri dev) ;;
  android) (cd web && pnpm exec tauri android dev) ;;
  server) FB_DATA_DIR="${FB_DATA_DIR:-$ROOT/target/dev-data}" FB_WEB_DIR="${FB_WEB_DIR:-$ROOT/web/dist}" cargo run -p fluidbudgeting-server ;;
  ios) apps/ios/scripts/build-rust.sh && (cd apps/ios && xcodegen generate && open FluidBudgeting.xcodeproj) ;;
  *) die "unknown target $1" ;;
esac
