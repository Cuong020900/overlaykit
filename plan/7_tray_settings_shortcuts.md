# 7. Tray, settings, shortcuts

## Tray

Status line, connected clients, show, hide, clear all, pause, resume, settings, quit. Labels refresh on state changes only.

## Global shortcuts

| Action | Default |
|---|---|
| Hide or show | Ctrl/Cmd+Alt+Shift+H |
| Clear all | Ctrl/Cmd+Alt+Shift+C |
| Emergency pause, also clears | Ctrl/Cmd+Alt+Shift+P |

If a shortcut is taken by another app, the app still starts and the settings page shows the conflict.

## Settings window

A normal focusable window, created on demand and destroyed on close.

- Start at login, off by default, through `tauri-plugin-autostart`
- Default stroke color, stroke width, font size, duration
- REST on or off, port, copy token, regenerate token
- Allow external clear-all, off by default
- Animations on, reduced or off
- Maximum frame rate: 60 or 30
- Shortcuts

Stored as JSON in the app config directory, written through a temporary file and rename. A broken file is kept as `settings.bad.json` and defaults are used.

Overlay windows may only call snapshot and render-ack commands. Settings commands are limited to the settings window by Tauri capabilities.
