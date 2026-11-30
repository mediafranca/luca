cask "luca" do
  version "0.7.8"
  sha256 "c2170337845c86065ccfe4399aa7677aefdffe286270551826b4203a8246a27f"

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
