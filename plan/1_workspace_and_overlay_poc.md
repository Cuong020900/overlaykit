# 1. Workspace and overlay PoC

## Build

- Root `Cargo.toml` workspace, shared dependency versions, release profile: `lto = "thin"`, `strip = true`.
- `.cargo/config.toml`: `+crt-static` for the Windows target.
- `.gitignore`, MIT `LICENSE`, generated icons (png, ico, icns).
- `apps/desktop`: Vite + TypeScript, two pages: `overlay.html`, `settings.html`.
- `windows.rs`: one overlay window per monitor, label `overlay-<n>`.
  - transparent, no decorations, no shadow, always on top, skip taskbar, not focused, not focusable, created hidden
  - `set_ignore_cursor_events(true)` before showing
  - position and size set in physical pixels from the monitor
- Windows adapter: `WS_EX_TOOLWINDOW` to stay out of Alt+Tab, `NonRudeHWND` property, show with `SW_SHOWNOACTIVATE`.
- macOS adapter: accessory activation policy, `tauri-nspanel` panel, non-activating style, level 1000, `hidesOnDeactivate = false`, collection behaviour from the overview.
- Hardcoded circle, arrow and text.

## Gate, on the Windows host

1. The exe starts from WSL.
2. A screenshot shows shapes over the desktop with everything else transparent.
3. `WindowFromPoint` at a drawn pixel returns the window below, not the overlay.
4. `GetForegroundWindow` is the same before and after start.
5. The window styles include TRANSPARENT, LAYERED, NOACTIVATE, TOPMOST and TOOLWINDOW.

The screenshot captures the user's desktop, so it is taken only at this gate and at step 9, and stays in the scratchpad.
