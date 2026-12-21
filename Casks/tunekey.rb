cask "tunekey" do
  version "0.1.3"
  sha256 "3c1337403c18f08325ce637b967ac008f2c947e6bc53be78657d2f9fce9f48b0"

  url "https://github.com/no-vici/tunekey/releases/download/v#{version}/tunekey-#{version}-macos-universal.dmg"
  name "tunekey"
  desc "Hybrid mocp + cmus terminal music player with background daemon and Vim navigation"
  homepage "https://github.com/no-vici/tunekey"

  binary "tunekey"
end
