cask "kalima" do
  arch arm: "aarch64", intel: "x64"

  version "0.1.6"
  sha256 arm:   :no_check, # Replace with exact SHA-256 from v0.1.6 release assets before publishing tap
         intel: :no_check

  url "https://github.com/yeegz/kalima/releases/download/v#{version}/Kalima_#{version}_#{arch}.dmg",
      verified: "github.com/yeegz/kalima/"
  name "Kalima"
  desc "Local-first, privacy-first multilingual speech-to-text for macOS"
  homepage "https://github.com/yeegz/kalima"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on macos: ">= :catalina"

  app "Kalima.app"

  zap trash: [
    "~/Library/Application Support/com.yeegz.kalima",
    "~/Library/Caches/com.yeegz.kalima",
    "~/Library/Preferences/com.yeegz.kalima.plist",
    "~/Library/Saved Application State/com.yeegz.kalima.savedState",
  ]
end
