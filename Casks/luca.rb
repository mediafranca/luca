cask "luca" do
  version "0.9.2"
  sha256 "487b8ea2cd82a0b762efe3bd68614b5d9d9cab4bca7e2557a2d8ea7f6d239a8d"

  url "https://github.com/mediafranca/luca/releases/download/v#{version}/Luca_#{version}_universal.dmg"
  name "Luca"
  desc "Desktop Markdown and Wikitext editor"
  homepage "https://github.com/mediafranca/luca"

  auto_updates true

  app "Luca.app"
  binary "#{appdir}/Luca.app/Contents/MacOS/luca"

  caveats <<~EOS
    Luca carries an ad-hoc signature. Homebrew installation does not remove
    Gatekeeper quarantine. See the upstream README for opening instructions.
  EOS
end
