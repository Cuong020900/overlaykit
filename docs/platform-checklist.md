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

Needs a person or other hardware, Windows:

- [ ] Press the three global shortcuts on the keyboard
- [ ] Click every tray menu item
- [ ] Type, drag and scroll through a visible annotation
- [ ] Several displays, mixed DPI, rotation, negative positions
- [ ] Plugging and unplugging a display, resolution change, sleep and resume
- [ ] Borderless fullscreen apps and virtual desktops
- [ ] Installer, start at login, uninstall

macOS: nothing has been run. The code passes a type-check for Apple Silicon only.

- [ ] CI builds for arm64 and x64
- [ ] Everything above
- [ ] Spaces and native fullscreen apps
