#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
toolchain="$HOME/.local/opt/overlaykit-toolchain/env.sh"
[ -f "$toolchain" ] && source "$toolchain"
export TAURI_LINUX_AYATANA_APPINDICATOR=true
target=x86_64-pc-windows-msvc
release="target/$target/release"
cargo xwin build --release --target "$target" -p overlay-cli
mkdir -p apps/desktop/src-tauri/binaries dist
cp "$release/overlaykit.exe" "apps/desktop/src-tauri/binaries/overlaykit-$target.exe"
(cd apps/desktop && npx tauri build --runner cargo-xwin --target "$target" --bundles nsis --config src-tauri/tauri.bundle.conf.json)
cp "$release/bundle/nsis/"*.exe "$release/overlaykit.exe" "$release/overlaykit-desktop.exe" dist/
ls -l dist
