# 10. Package and CI

## Windows, built here

- `tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis`, per-user install, WebView2 download bootstrapper.
- `overlaykit.exe` is bundled as a sidecar next to `overlaykit-desktop.exe`.
- Artifacts are copied to `dist/`. Unsigned, so SmartScreen will warn.

## macOS, built in CI

- `.app` and `.dmg` for arm64 and x64, `LSUIElement` set. Unsigned.

## GitHub Actions

- `ci.yml`: format, clippy, TypeScript check, Windows and macOS builds. No test job, per the project rules.
- `release.yml`: on a `v*` tag, builds all three targets and attaches them to a draft release.

CI only runs after the project is pushed to GitHub, which is not part of this plan.

## Docs

- Signing and notarization requirements for both systems.
- App Store: not a target, because Tauri's transparent webview uses private macOS APIs.

## Finish

1. Format, clippy and type checks for Windows and macOS targets, in parallel.
2. Release build and installer.
3. Run the packaged exe, not the dev build: gate from step 1, gallery, pause, hide, expiry, session cleanup.
4. Update the progress table and write the final report with measured numbers and unverified items.
