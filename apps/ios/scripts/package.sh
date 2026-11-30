#!/usr/bin/env bash
# Release packaging for iOS (run on macOS; CI does this on every tag):
#   dist/FluidBudgeting.ipa             unsigned; AltStore/SideStore sign it on your device
#   dist/FluidBudgeting-iOS-Xcode.zip   ready-to-open Xcode project (prebuilt core inside)
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
dist="$root/dist"
mkdir -p "$dist"
cd "$here"

"$here/scripts/build-rust.sh"
command -v xcodegen >/dev/null || brew install xcodegen
xcodegen generate --quiet

# 1. Unsigned build. The official bundle id is set here, not in Signing.xcconfig.
xcodebuild -project FluidBudgeting.xcodeproj -scheme FluidBudgeting -configuration Release \
  -sdk iphoneos -destination 'generic/platform=iOS' -derivedDataPath build \
  FB_BUNDLE_ID=io.github.lin8x.fluidbudgeting FB_TEAM= \
  CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO CODE_SIGN_IDENTITY="" build
rm -rf build/Payload && mkdir -p build/Payload
cp -R build/Build/Products/Release-iphoneos/FluidBudgeting.app build/Payload/
(cd build && rm -f "$dist/FluidBudgeting.ipa" && zip -qry "$dist/FluidBudgeting.ipa" Payload)

# 2. The Xcode zip: project, sources, prebuilt core, Signing.xcconfig and BUILD-iOS.md.
stage="$(mktemp -d)/FluidBudgeting-iOS"
mkdir -p "$stage"
cp -R FluidBudgeting FluidBudgeting.xcodeproj Frameworks Signing.xcconfig BUILD-iOS.md project.yml "$stage/"
cp "$root/LICENSE" "$stage/" 2>/dev/null || true
(cd "$(dirname "$stage")" && rm -f "$dist/FluidBudgeting-iOS-Xcode.zip" && zip -qry "$dist/FluidBudgeting-iOS-Xcode.zip" FluidBudgeting-iOS)
echo "Wrote $dist/FluidBudgeting.ipa and $dist/FluidBudgeting-iOS-Xcode.zip"
