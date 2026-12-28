# Platform checklist

Checked by running the app on Windows 11, one display at 100 % scale:

- [x] Transparent overlay above other windows
- [x] Hit testing at an annotation returns the window below
- [x] Foreground window unchanged when the overlay starts and draws
- [x] No taskbar style, tool window style set
- [x] Every annotation type drawn
- [x] Expiry, sessions, atomic batch, update with transition
- [x] Pause, hide, show and clear through the shortcut handler
- [x] Settings saved, invalid settings rejected, REST toggled
- [x] Second launch opens settings, one process stays
- [x] Draw mode: every tool, undo, text, focus taken and returned, agents cannot change drawings

Needs a person or other hardware, Windows:

- [ ] Press the three global shortcuts on the keyboard
- [ ] Click every tray menu item
- [ ] Type, drag and scroll through a visible annotation
- [ ] Several displays, mixed DPI, rotation, negative positions
- [ ] Plugging and unplugging a display, resolution change, sleep and resume
- [ ] Borderless fullscreen apps and virtual desktops
- [ ] Installer, start at login, uninstall

macOS: the app has never been run. It only compiles.

- [x] CI builds for arm64 and x64
- [ ] Everything above
- [ ] Draw mode: mouse and keyboard captured, previous app usable after Esc
- [ ] Spaces and native fullscreen apps
