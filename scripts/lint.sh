#!/usr/bin/env bash
# Everything CI checks before tests. Fails on the first problem.
source "$(dirname "$0")/lib.sh"
need_web
say "rustfmt"
cargo fmt --all --check
say "clippy"
cargo clippy -p fluidbudgeting-core -p fluidbudgeting-server -p fluidbudgeting-ffi --all-targets -- -D warnings
if pkg-config --exists webkit2gtk-4.1 2>/dev/null || [ "$(uname -s)" != Linux ]; then
  cargo clippy -p fluidbudgeting-app --all-targets -- -D warnings
fi
say "svelte-check"
pnpm --dir web run wasm >/dev/null
pnpm --dir web run check
if have shellcheck; then
  say "shellcheck"
  shellcheck -S warning install.sh scripts/*.sh apps/ios/scripts/*.sh
fi
say "icons"
scripts/icons.sh --check
say "secrets scan"
# Private keys must never be committed.
if git grep -nE -- '-----BEGIN (RSA |EC |OPENSSH |PGP )?PRIVATE KEY( BLOCK)?-----' -- ':!apps/desktop/src-tauri/tests/fixtures' >/dev/null; then
  die "a private key is committed"
fi
say "Lint passed"
