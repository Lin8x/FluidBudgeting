#!/usr/bin/env bash
# Build release artifacts into dist/ with their final (stable) names.
#   scripts/build.sh [web|desktop|android|ios|server|docker|all]
source "$(dirname "$0")/lib.sh"
need cargo
mkdir -p dist
os="$(uname -s)"; arch="$(uname -m)"; [ "$arch" = arm64 ] && arch=aarch64

web() {
  say "Web app (PWA)"
  need_web
  pnpm --dir web run build
  (cd web/dist && rm -f "$ROOT/dist/FluidBudgeting-web.zip" && zip -qr "$ROOT/dist/FluidBudgeting-web.zip" .)
}

server() {
  say "Server"
  cargo build --release -p fluidbudgeting-server
  cp target/release/fluidbudgeting-server "dist/fluidbudgeting-server-$(uname -s | tr A-Z a-z)-$arch"
}

desktop() {
  say "Desktop ($os $arch)"
  # TAURI_TARGET (e.g. universal-apple-darwin) and TAURI_ARGS come from CI.
  # shellcheck disable=SC2086
  tauri build ${TAURI_TARGET:+--target $TAURI_TARGET} ${TAURI_ARGS:-}
  rel=target/${TAURI_TARGET:+$TAURI_TARGET/}release
  b=$rel/bundle
  case "$os" in
    Linux)
      deb_arch=$([ "$arch" = x86_64 ] && echo amd64 || echo arm64)
      cp "$b"/deb/*.deb "dist/FluidBudgeting-linux-$deb_arch.deb"
      cp "$b"/rpm/*.rpm "dist/FluidBudgeting-linux-$arch.rpm"
      cp "$b"/appimage/*.AppImage "dist/FluidBudgeting-linux-$arch.AppImage"
      for s in "$b"/appimage/*.AppImage.sig; do [ -f "$s" ] && cp "$s" "dist/FluidBudgeting-linux-$arch.AppImage.sig"; done
      # Plain tarball for install.sh, COPR/OBS and anyone who wants no package manager.
      t="$(mktemp -d)/FluidBudgeting"; mkdir -p "$t"
      cp "$rel/fluidbudgeting" "$t/"
      cp packaging/linux/io.github.lin8x.fluidbudgeting.desktop packaging/linux/io.github.lin8x.fluidbudgeting.metainfo.xml install.sh LICENSE "$t/"
      sed -i "s/@VERSION@/$VERSION/; s/@DATE@/$(date +%F)/" "$t/io.github.lin8x.fluidbudgeting.metainfo.xml"
      cp apps/desktop/src-tauri/icons/128x128@2x.png "$t/icon.png"
      cp -R packaging/linux/icons "$t/"
      tar -C "$(dirname "$t")" -czf "dist/FluidBudgeting-linux-$arch.tar.gz" FluidBudgeting
      ;;
    Darwin)
      cp "$b"/dmg/*.dmg dist/FluidBudgeting-macos-universal.dmg
      for s in "$b"/macos/*.app.tar.gz; do [ -f "$s" ] && cp "$s" dist/FluidBudgeting-macos-universal.app.tar.gz; done  # updater bundle (release builds only)
      for s in "$b"/macos/*.app.tar.gz.sig; do [ -f "$s" ] && cp "$s" dist/FluidBudgeting-macos-universal.app.tar.gz.sig; done
      true  # the optional copies above must not fail the build
      ;;
    MINGW*|MSYS*|CYGWIN*)
      cp "$b"/nsis/*-setup.exe dist/FluidBudgeting-windows-x64-setup.exe
      for s in "$b"/nsis/*-setup.exe.sig; do [ -f "$s" ] && cp "$s" dist/FluidBudgeting-windows-x64-setup.exe.sig; done
      cp "$b"/msi/*.msi dist/FluidBudgeting-windows-x64.msi
      t="$(mktemp -d)"; cp "$rel/fluidbudgeting.exe" "$t/FluidBudgeting.exe"; cp LICENSE "$t/"
      echo "This file makes FluidBudgeting portable: it updates itself in place." > "$t/portable.txt"
      (cd "$t" && 7z a -tzip "$ROOT/dist/FluidBudgeting-windows-x64-portable.zip" . >/dev/null)
      ;;
  esac
}

android() {
  say "Android"
  [ -d apps/desktop/src-tauri/gen/android ] || tauri android init --ci
  scripts/android-icons.sh
  scripts/android-signing.sh
  tauri android build --apk
  apk="$(ls apps/desktop/src-tauri/gen/android/app/build/outputs/apk/universal/release/*.apk | head -1)"
  cp "$apk" dist/FluidBudgeting.apk
}

ios() { say "iOS"; apps/ios/scripts/package.sh; }

docker_img() {
  say "Docker image"
  docker build -t ghcr.io/lin8x/fluidbudgeting:dev .
}

case "${1:-all}" in
  web) web ;; server) server ;; desktop) desktop ;; android) android ;; ios) ios ;; docker) docker_img ;;
  all) web; server; desktop ;;
  *) die "unknown platform $1" ;;
esac
ls -la dist
