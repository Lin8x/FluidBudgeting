#!/usr/bin/env bash
# Run the app with live reload.
#   scripts/dev.sh [web|desktop|server|android|ios]   (default: web)
source "$(dirname "$0")/lib.sh"
case "${1:-web}" in
  web) need_web; pnpm --dir web run dev ;;
  desktop) need_web; tauri dev ;;
  android) need_web; [ -d apps/desktop/src-tauri/gen/android ] && scripts/android-icons.sh; tauri android dev ;;
  server) need cargo; FB_DATA_DIR="${FB_DATA_DIR:-$ROOT/target/dev-data}" FB_WEB_DIR="${FB_WEB_DIR:-$ROOT/web/dist}" cargo run -p fluidbudgeting-server ;;
  ios) apps/ios/scripts/build-rust.sh && (cd apps/ios && xcodegen generate && open FluidBudgeting.xcodeproj) ;;
  *) die "unknown target $1" ;;
esac
