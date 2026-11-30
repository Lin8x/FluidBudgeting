#!/usr/bin/env bash
# Format everything in place.
source "$(dirname "$0")/lib.sh"
need cargo
cargo fmt --all
have swift-format && swift-format format -i -r apps/ios/FluidBudgeting/Sources || true
say "Formatted"
