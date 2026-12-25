# Homebrew formula for Caliper — installs the `cad` command.
#
# Lives in the tap repo calipercad/homebrew-caliper (as Formula/caliper.rb);
# a copy is kept here for reference and to bump on each release. Caliper builds
# from source with only a Rust toolchain (the kernel is dependency-free; the `ai`
# command shells out to `curl` at runtime, already present on macOS).
#
# Install:  brew tap calipercad/caliper && brew trust calipercad/caliper
#           brew install caliper
# Bump:     update `url` + `sha256` to the new tag's tarball each release.
class Caliper < Formula
  desc "Terminal-native, AI-assisted parametric CAD toolkit"
  homepage "https://github.com/calipercad/caliper"
  url "https://github.com/calipercad/caliper/archive/refs/tags/v1.16.0.tar.gz"
  sha256 "45c813d11dee4d7a9bfc8bbe7b600bd8a3756f788eb2b03efdbb0c38e4ab96bb"
  license "Apache-2.0"
  head "https://github.com/calipercad/caliper.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "crates/cad-cli")
  end

  test do
    assert_match "Caliper", shell_output("#{bin}/cad version")
  end
end
