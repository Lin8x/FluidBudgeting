#!/usr/bin/env bash
# Put the FluidBudgeting launcher icons into the generated Android project.
# `tauri android init` fills it with Tauri's placeholder icons, and gen/ isn't committed,
# so this runs before every Android build.
source "$(dirname "$0")/lib.sh"
res=apps/desktop/src-tauri/gen/android/app/src/main/res
[ -d "$res" ] || die "Run 'pnpm exec tauri android init' first"
cp -R apps/desktop/src-tauri/icons/android/. "$res/"
say "Android launcher icons updated"
