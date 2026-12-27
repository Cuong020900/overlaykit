# Troubleshooting

**`unavailable`, exit code 3**: the desktop app is not running. Run `overlaykit start`.

**`paused`**: resume from the tray menu.

**Nothing visible, but the command succeeded**: check `overlay_visible` in `overlaykit status`, then the tray menu. Also check that the coordinates are inside the display.

**Position is off**: use `normalized` coordinates, see [coordinates](coordinate-system.md).

**A shortcut does nothing**: another app may own it. The settings window lists shortcuts that could not be registered.

**REST API does not answer**: enable it in Settings. If the port is in use, the settings window says so.

## Platform limits

- Windows: exclusive-fullscreen games, the UAC prompt, the lock screen and the sign-in screen are not covered. Borderless fullscreen apps normally are. The overlay never tries to get around protected surfaces.
- Windows: clicks reach elevated apps, but an elevated app may block other tools that automate it.
- Windows: if the desktop app runs elevated, normal programs may not reach its pipe. Run it normally.
- Windows virtual desktops: the overlay is a tool window. Behaviour across desktops is on the manual checklist.
- macOS: the overlay is a non-activating panel at screen-saver level that joins all Spaces. The lock screen and protected system dialogs stay above it. This is untested on real hardware.
- No accessibility or screen recording permission is needed.

## Signing and distribution

Builds are unsigned.

- Windows: sign the installer and both programs with an Authenticode certificate, otherwise SmartScreen warns.
- macOS: sign with a Developer ID certificate, enable the hardened runtime, notarize with `notarytool` and staple the result. Tauri reads `APPLE_CERTIFICATE`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` and `APPLE_TEAM_ID`.
- Mac App Store: not a target. Tauri's transparent webview uses private APIs.
