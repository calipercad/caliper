#!/usr/bin/env bash
# Build the Caliper WASM module and drop it next to the static page.
#
#   ./web/build.sh            # release build -> web/caliper.wasm
#
# Requires the wasm target once:  rustup target add wasm32-unknown-unknown
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"   # repo root
cd "$here"

echo "building cad-wasm (wasm32-unknown-unknown, release)…"
cargo build -p cad-wasm --target wasm32-unknown-unknown --release

src="target/wasm32-unknown-unknown/release/cad_wasm.wasm"
dst="web/caliper.wasm"
cp "$src" "$dst"
echo "copied $src -> $dst ($(du -h "$dst" | cut -f1))"

# Optional: shrink with wasm-opt if it's installed (not required).
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Oz "$dst" -o "$dst"
  echo "optimised with wasm-opt -> $(du -h "$dst" | cut -f1)"
fi

echo "done. serve locally with:  python3 -m http.server -d web 8000"
