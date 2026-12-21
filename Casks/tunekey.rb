cask "tunekey" do
  version "0.1.3"
  sha256 "135e1b7c29c10ad0b8cac9437a233d21ac2f1d250f3b8c7409b8fce54b0cfd07"

  url "https://github.com/no-vici/tunekey/releases/download/v#{version}/tunekey-#{version}-macos-universal.dmg"
  name "tunekey"
  desc "Hybrid mocp + cmus terminal music player with background daemon and Vim navigation"
  homepage "https://github.com/no-vici/tunekey"

  binary "tunekey"
end
