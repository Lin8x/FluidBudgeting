#!/usr/bin/env bash
# Unit and integration tests. Pass --e2e to also run the browser test (needs Chrome).
source "$(dirname "$0")/lib.sh"
need_web
say "Rust tests"
cargo test -p fluidbudgeting-core -p fluidbudgeting-server -p fluidbudgeting-ffi
if pkg-config --exists webkit2gtk-4.1 2>/dev/null || [ "$(uname -s)" != Linux ]; then
  cargo test -p fluidbudgeting-app
fi
say "Web tests"
pnpm --dir web run wasm >/dev/null
pnpm --dir web test
if [ "${1:-}" = --e2e ]; then
  say "End-to-end"
  pnpm --dir web run build
  pnpm --dir web run e2e
  pnpm --dir web run layouts
fi
say "Tests passed"
