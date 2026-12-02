#!/usr/bin/env bash
# One-time setup for development. Safe to run again.
#   scripts/setup.sh [--android] [--ios] [--no-hooks]
source "$(dirname "$0")/lib.sh"
android=0; ios=0; hooks=1
for a in "$@"; do case "$a" in --android) android=1 ;; --ios) ios=1 ;; --no-hooks) hooks=0 ;; *) die "unknown option $a" ;; esac; done

have rustup || die "Install Rust from https://rustup.rs (curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh), open a new terminal, then run this again."
have node || die "Install Node.js 20+ from https://nodejs.org or with nvm/fnm (Ubuntu's apt package is often too old), then run this again."
node_major="$(node -p 'process.versions.node.split(".")[0]')"
[ "$node_major" -ge 20 ] || die "Node.js $node_major is too old; install 20 or newer (https://nodejs.org), then run this again."

pnpm_version="$(sed -n 's/.*"packageManager": *"pnpm@\([^"]*\)".*/\1/p' web/package.json)"
if ! have pnpm; then
  say "pnpm $pnpm_version"
  # corepack links next to node; with a system Node (/usr/bin) that needs root, so skip it there.
  if have corepack && [ -w "$(dirname "$(command -v node)")" ] && corepack enable pnpm 2>/dev/null; then
    :
  else
    # No corepack (Node 25+) or no permission for a global install: use pnpm's per-user installer.
    have curl || die "curl is needed to install pnpm (sudo apt install curl)"
    curl -fsSL https://get.pnpm.io/install.sh | env PNPM_VERSION="$pnpm_version" SHELL="${SHELL:-/bin/bash}" sh -
    export PATH="$PNPM_HOME:$PATH"
    say "pnpm installed to $PNPM_HOME (the scripts find it there; new terminals have it on PATH)"
  fi
  have pnpm || die "pnpm install failed. Try: npm install -g pnpm@$pnpm_version"
fi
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
  [ -d apps/desktop/src-tauri/gen/android ] || tauri android init --ci
  scripts/android-icons.sh
fi
if [ $ios = 1 ] && [ "$(uname -s)" = Darwin ]; then
  have xcodegen || brew install xcodegen
fi

if [ $hooks = 1 ] && [ -d .git ]; then
  say "Git hooks (conventional commit messages)"
  git config core.hooksPath .githooks
fi
say "Done. Run scripts/doctor.sh to check everything, then scripts/dev.sh."
