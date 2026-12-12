cask "tunekey" do
  version "0.1.0"
  sha256 :no_check

  url "https://github.com/no-vici/tunekey/releases/download/v#{version}/tunekey-#{version}-macos-universal.dmg"
  name "tunekey"
  desc "Hybrid mocp + cmus terminal music player with background daemon and Vim navigation"
  homepage "https://github.com/no-vici/tunekey"

  binary "tunekey"
end
