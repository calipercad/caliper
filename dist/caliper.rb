# Homebrew formula for Caliper — installs the `cad` command.
#
# Lives in the tap repo calipercad/homebrew-caliper (as Formula/caliper.rb);
# a copy is kept here for reference and to bump on each release. Caliper builds
# from source with only a Rust toolchain (the kernel is dependency-free; the `ai`
# command shells out to `curl` + `jq` at runtime, both already present on macOS).
#
# Install:  brew tap calipercad/caliper && brew trust calipercad/caliper
#           brew install caliper
# Bump:     update `url` + `sha256` to the new tag's tarball each release.
class Caliper < Formula
  desc "Terminal-native, AI-assisted parametric CAD toolkit"
  homepage "https://github.com/calipercad/caliper"
  url "https://github.com/calipercad/caliper/archive/refs/tags/v1.15.0.tar.gz"
  sha256 "ca6b7938b00f92e19118c471c9835bc20deac731091cb491cf4d417ced88e34c"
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
