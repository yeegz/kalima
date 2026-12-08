cask "kalima" do
  arch arm: "aarch64", intel: "x64"

  version "0.1.6"
  sha256 arm:   "1a6e1a6c1fe60c6ed8f7678ab8437b93dd6e8d0287a840f1afd03dc96f4c1c9c",
         intel: "6bebc3d5428bd83084eee9b8a16b8d778f190f2c5604b1a5e862b144e63b34de"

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
