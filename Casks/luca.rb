cask "luca" do
  version "0.8.0"
  sha256 "28c1f832c689e3bc409d233a89446575cba31311ad6f91baac02c800c89db354"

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
