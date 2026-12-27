# 3. IPC and controller

## `overlay-ipc`

- NDJSON through `tokio_util` `LinesCodec` with a 1 MiB cap.
- Request `{v:1, id, client, command}`, response `{v:1, id, ok|error}`. Another `v` returns `version_mismatch`.
- Windows: pipe `\\.\pipe\overlaykit-<user SID>`, SDDL granting only that SID, first-instance flag, remote clients rejected.
- macOS: `~/Library/Application Support/OverlayKit/overlaykit.sock`, directory 0700, socket 0600, stale socket removed after a failed connect.
- 32 connections, 5 s client timeout, malformed lines answered with an error.

## Controller, in the desktop app

- One tokio task owns the scene and reads a bounded `mpsc(256)`, so commands run in one deterministic order. A full queue returns `rate_limited`.
- `Controller::execute(command, origin)` is used by IPC, REST, tray and shortcuts.
- Token bucket per client: 100 per second, burst 200.
- One `sleep_until` for the next expiry. No timers when nothing expires.
- Each commit increments `revision` and sends each changed display its full snapshot. The scene is capped, so no diff protocol.

## Render acknowledgement

- The canvas reports `rendered(display, revision)` after the frame is drawn.
- Normal replies contain `committed: true` and `revision`.
- With `wait_render: true` the reply waits up to 500 ms and reports `rendered: true|false`.

## User control

- Paused: external create, update and batch return `paused`. Reads, remove, session clear and session end still work.
- Hidden: commands commit, replies contain `overlay_visible: false`.
- External clear-all is `forbidden` unless enabled in settings. The tray can always clear all.
- `tauri-plugin-single-instance` keeps one desktop process.
