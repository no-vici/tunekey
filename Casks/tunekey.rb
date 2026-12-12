cask "tunekey" do
  version "0.1.0"
  sha256 "4f224f7e3667e2d68c419e8065eb4c7292a528d9e572237ab4bf9ddac8512267"

  url "https://github.com/no-vici/tunekey/releases/download/v#{version}/tunekey-#{version}-macos-universal.dmg"
  name "tunekey"
  desc "Hybrid mocp + cmus terminal music player with background daemon and Vim navigation"
  homepage "https://github.com/no-vici/tunekey"

  binary "tunekey"
end
