cask "fluidbudgeting" do
  version "@VERSION@"
  sha256 "@SHA256:FluidBudgeting-macos-universal.dmg@"

  url "https://github.com/Lin8x/FluidBudgeting/releases/download/v#{version}/FluidBudgeting-macos-universal.dmg"
  name "FluidBudgeting"
  desc "Private, automatic budgeting"
  homepage "https://github.com/Lin8x/FluidBudgeting"

  livecheck do
    url :url
    strategy :github_latest
  end

  # Homebrew owns updates for this install; the app shows `brew upgrade` instead of self-updating.
  auto_updates false
  depends_on macos: ">= :big_sur"

  app "FluidBudgeting.app"

  # Not notarized (no paid Apple Developer account yet): clear the quarantine flag so
  # Gatekeeper doesn't block the first launch. See README > macOS.
  postflight do
    system_command "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "#{appdir}/FluidBudgeting.app"], sudo: false
  end

  zap trash: [
    "~/Library/Application Support/io.github.lin8x.fluidbudgeting",
    "~/Library/Caches/io.github.lin8x.fluidbudgeting",
    "~/Library/WebKit/io.github.lin8x.fluidbudgeting",
    "~/Library/Saved Application State/io.github.lin8x.fluidbudgeting.savedState",
  ]
end
