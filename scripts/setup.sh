#!/usr/bin/env bash
# One-time setup for development. Safe to run again.
#   scripts/setup.sh [--android] [--ios] [--no-hooks]
source "$(dirname "$0")/lib.sh"
android=0; ios=0; hooks=1
for a in "$@"; do case "$a" in --android) android=1 ;; --ios) ios=1 ;; --no-hooks) hooks=0 ;; *) die "unknown option $a" ;; esac; done

have rustup || die "Install Rust from https://rustup.rs"
have node || die "Install Node.js 22+ from https://nodejs.org"
say "Rust toolchain and targets"
rustup component add rustfmt clippy >/dev/null
rustup target add wasm32-unknown-unknown >/dev/null
[ $android = 1 ] && rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android >/dev/null
[ $ios = 1 ] && rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios >/dev/null

if ! wasm-bindgen --version 2>/dev/null | grep -q "$WASM_BINDGEN_VERSION"; then
  say "wasm-bindgen-cli $WASM_BINDGEN_VERSION"
  cargo install --locked wasm-bindgen-cli --version "$WASM_BINDGEN_VERSION"
fi

say "Web dependencies"
pnpm --dir web install --frozen-lockfile

if [ "$(uname -s)" = Linux ] && ! pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
  warn "Desktop builds need WebKitGTK. Debian/Ubuntu: sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev patchelf libssl-dev"
fi
if [ $android = 1 ]; then
  [ -n "${ANDROID_HOME:-}" ] || warn "Set ANDROID_HOME and NDK_HOME (Android Studio > SDK Manager)"
  [ -d apps/desktop/src-tauri/gen/android ] || (cd web && pnpm exec tauri android init --ci)
fi
if [ $ios = 1 ] && [ "$(uname -s)" = Darwin ]; then
  have xcodegen || brew install xcodegen
fi

if [ $hooks = 1 ] && [ -d .git ]; then
  say "Git hooks (conventional commit messages)"
  git config core.hooksPath .githooks
fi
say "Done. Run scripts/doctor.sh to check everything, then scripts/dev.sh."
