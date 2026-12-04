# Fewer's Homebrew formula, for the tap hazemdawahi/homebrew-fewer (its Formula/fewer.rb):
#   brew install hazemdawahi/fewer/fewer
# It installs a release's ready-made programs, fewer and fewer-pack, and changes nothing in
# Claude Code: `fewer install` does that, after showing every change and asking first (the
# caveats say so). Claude Code is then given Homebrew's link, <prefix>/bin/fewer, which a brew
# upgrade keeps; `fewer update` runs brew update (not with HOMEBREW_NO_AUTO_UPDATE set), then brew
# upgrade fewer, and `fewer uninstall` leaves the programs to brew uninstall fewer.
#
# This file is the formula with each release's values left to fill: the version, the four
# tarballs' links and their checksums. formula.sh, beside it, fills them from the release's tag
# and SHA256SUMS (and leaves the version line out for the release's own links, which name the
# version: Homebrew reads it from them), so a release's tap update is one command:
#   sh packaging/homebrew/formula.sh -o ../homebrew-fewer/Formula/fewer.rb v1.2.15
class Fewer < Formula
  desc "Claude Code with fewer tokens and the same answers; the full text stays local"
  homepage "https://github.com/hazemdawahi/fewer"
  version "VERSION"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/hazemdawahi/fewer/releases/download/vVERSION/fewer-aarch64-apple-darwin.tar.gz"
      sha256 "SHA256"
    end
    on_intel do
      url "https://github.com/hazemdawahi/fewer/releases/download/vVERSION/fewer-x86_64-apple-darwin.tar.gz"
      sha256 "SHA256"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/hazemdawahi/fewer/releases/download/vVERSION/fewer-aarch64-unknown-linux-musl.tar.gz"
      sha256 "SHA256"
    end
    on_intel do
      url "https://github.com/hazemdawahi/fewer/releases/download/vVERSION/fewer-x86_64-unknown-linux-musl.tar.gz"
      sha256 "SHA256"
    end
  end

  # (each tarball holds the two programs at its top)
  def install
    bin.install "fewer", "fewer-pack"
  end

  # (no post_install: Claude Code's settings and switches are the person's, changed only by
  # their own fewer install)
  def caveats
    <<~EOS
      To put Fewer into Claude Code, run:
        fewer install
      It shows every change it will make in Claude Code and asks before it makes
      them; nothing changes there before your yes.
      Have Fewer from its one-line install too? Run ~/.local/bin/fewer uninstall
      first (it takes Fewer out of Claude Code; if ~/.local/bin/fewer is still
      there after it, remove it and ~/.local/bin/fewer-pack), then fewer install
      in a new terminal: one copy stays.
      Later: fewer update upgrades Fewer with Homebrew and brings Claude Code's side
      up to it. After a plain brew upgrade, run fewer install too: it brings Claude
      Code's side up to the new version. fewer uninstall takes Fewer out of Claude
      Code, and then brew uninstall fewer removes the programs.
    EOS
  end

  test do
    assert_match "fewer #{version}", shell_output("#{bin}/fewer --version")
  end
end
