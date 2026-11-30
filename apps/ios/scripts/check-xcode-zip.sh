#!/usr/bin/env bash
# CI gate: the Xcode zip must build exactly as a user would get it, with signing off.
set -euo pipefail
zip="${1:?path to FluidBudgeting-iOS-Xcode.zip}"
tmp="$(mktemp -d)"
unzip -q "$zip" -d "$tmp"
cd "$tmp/FluidBudgeting-iOS"
test -f Signing.xcconfig && test -f BUILD-iOS.md
xcodebuild -project FluidBudgeting.xcodeproj -scheme FluidBudgeting -configuration Debug \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' -derivedDataPath "$tmp/dd" \
  CODE_SIGNING_ALLOWED=NO build
echo "Xcode zip builds cleanly"
