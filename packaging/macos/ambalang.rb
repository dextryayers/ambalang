# Formula Homebrew kanggo ambalang.
#
# Panggunaan (sawise rilis tag v0.1.26 kasedhiya):
#   brew install --build-from-source packaging/macos/ambalang.rb
#
# Utawa lebokake menyang tap dhewe:
#   brew tap dextryayers/ambalang https://github.com/dextryayers/ambalang
#   brew install ambalang
#
# Isi sha256 sawise rilis: `brew fetch --build-from-source ambalang`.

class Ambalang < Formula
  desc "Compiler basa Jawa kanthi backend C lan WGSL"
  homepage "https://github.com/dextryayers/ambalang"
  url "https://github.com/dextryayers/ambalang/archive/refs/tags/v0.1.26.tar.gz"
  sha256 "SKIP"
  license "MIT"
  head "https://github.com/dextryayers/ambalang.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
    man1.install "packaging/linux/ambalang.1"
  end

  test do
    assert_match "ambalang 0.1.26", shell_output("#{bin}/ambalang version")
  end
end
