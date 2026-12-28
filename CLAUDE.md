# OverlayKit

AI-controlled desktop annotation overlay. Rust + Tauri 2 + vanilla TypeScript + Canvas 2D. Targets: Windows x64, macOS arm64/x64.

Read `plan/overview.md` first, then the current step file. Update the progress table when a step is finished.

## Rules

- No overthinking. Pick the obvious option and move on.
- No overengineering. No abstraction without two real users of it today.
- No comments in code.
- No automated tests. Verify by building and running the real app.
- Do every step, then build. Go as fast as possible.
- No TODOs, stubs or fake success responses.
- Never claim something works unless it was run. macOS behaviour stays "unverified" until run on a Mac.
- Ask only when truly blocked.

## Speed

- `cargo xwin check` while writing, release build only at the end of a step.
- Run independent checks in parallel. Windows and macOS checks use separate target dirs.
- Keep `CARGO_BUILD_JOBS=10`. The machine has 7 GB RAM.

## Commands

    source ~/.local/opt/overlaykit-toolchain/env.sh
    cargo xwin check --workspace --target x86_64-pc-windows-msvc
    . ~/.local/opt/overlaykit-toolchain/mac-check.sh
    scripts/package-windows.sh

The host is WSL2, so built `.exe` files run directly on the Windows desktop.

## Invariants

- All transports call `Controller::execute(Command)`. No validation or scene logic in CLI, MCP or REST.
- The desktop process owns the scene. CLI and MCP are IPC clients.
- All coordinate conversion lives in `overlay-core/src/coords.rs`.
- MCP mode writes protocol messages only to stdout. Diagnostics go to stderr.
- Overlay windows never take focus and never receive the mouse, except in draw mode. Only the user can start draw mode.
- Session `user` holds hand drawings. External commands can read it, not change it.
- External commands cannot unpause or unhide the overlay.
- External text is drawn with `fillText`, never as HTML.
- Only stop processes this project started.
