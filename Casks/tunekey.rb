cask "tunekey" do
  version "0.1.2"
  sha256 "5d4c06d5dc8349c4266479ef26de71699e9b5f08ffb901a440f2adc5410d0689"

  url "https://github.com/no-vici/tunekey/releases/download/v#{version}/tunekey-#{version}-macos-universal.dmg"
  name "tunekey"
  desc "Hybrid mocp + cmus terminal music player with background daemon and Vim navigation"
  homepage "https://github.com/no-vici/tunekey"

  binary "tunekey"
end
