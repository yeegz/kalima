cask "kalima" do
  arch arm: "aarch64", intel: "x64"

  version "0.4.0"
  sha256 arm:   "14234841492e5e8089fb87c5283251577e3ec8060975c7fbef83e214277b8ff8",
         intel: "70f7ef42dddae2355ffac4995b7d818a6d07215fea049bc007c22b83fb29bb0a"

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
