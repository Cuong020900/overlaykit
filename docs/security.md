# Security

- No telemetry and no network access. The only optional listener is the REST API on 127.0.0.1, off by default.
- Windows: the pipe grants access only to the current user and rejects remote clients. macOS: the socket is mode 0600 in a 0700 directory.
- REST needs a random 256-bit bearer token, checks the `Host` header, rejects every request with an `Origin` header, and sends no CORS headers.
- All input is validated. Unknown annotation fields, non-finite numbers and invalid colors are rejected. Limits are in the API reference.
- Text is drawn on a canvas and never interpreted as HTML.
- The overlay cannot read the screen and does not capture it.
- When the user pauses, drawing commands fail with `paused`. No command can resume, show the overlay or change settings.
- Draw mode, which takes the mouse and keyboard, starts only from the shortcut or tray. No command can start it.
- Hand drawings are in session `user`. Local clients can read them but not change them, unless clearing every session is allowed.
- Clearing every session from outside is off by default.

Any program running as the same user can use the pipe or read the token. OverlayKit does not protect against malware already running in the account.

Report problems privately to the maintainers of the repository you got this from.
