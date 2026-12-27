#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
target="${1:-aarch64-apple-darwin}"
cargo build --release --target "$target" -p overlay-cli
mkdir -p apps/desktop/src-tauri/binaries dist
cp "target/$target/release/overlaykit" "apps/desktop/src-tauri/binaries/overlaykit-$target"
(cd apps/desktop && npx tauri build --target "$target" --bundles app,dmg --config src-tauri/tauri.bundle.conf.json)
cp "target/$target/release/bundle/dmg/"*.dmg dist/
