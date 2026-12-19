cask "tunekey" do
  version "0.1.2"
  sha256 "fa8234a53c96030649b35171967db99d7b07b5af57ffa4c3172f394d37705089"

  url "https://github.com/no-vici/tunekey/releases/download/v#{version}/tunekey-#{version}-macos-universal.dmg"
  name "tunekey"
  desc "Hybrid mocp + cmus terminal music player with background daemon and Vim navigation"
  homepage "https://github.com/no-vici/tunekey"

  binary "tunekey"
end
