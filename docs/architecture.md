# Architecture

```text
AI agent ─ MCP stdio ─┐
Script ─── CLI ───────┤ overlaykit
                      │ named pipe / unix socket, NDJSON
                      ▼
             overlaykit-desktop
  REST ─────► Controller ─► Scene ─► snapshot per display ─► Canvas window per display
  Tray, keys ─►   ▲                                               │
                  └───────────────── render acknowledgement ──────┘
```

| Path | Role |
|---|---|
| `crates/overlay-core` | Model, validation, coordinates, scene, sessions, errors |
| `crates/overlay-ipc` | Framing, client, listener, access control |
| `crates/overlay-cli` | `overlaykit`: CLI and MCP server |
| `apps/desktop/src-tauri` | `overlaykit-desktop`: controller, windows, REST, tray, settings |
| `apps/desktop/src` | Canvas renderer and settings page |

One task owns the scene and reads one bounded queue, so commands from all clients run in a single order. IPC, REST, tray and shortcuts all go through it.

Each change increases `revision` and sends the affected displays a full snapshot. The renderer reports the revision after drawing it. A reply contains `committed: true` once the scene changed. `rendered: true` appears only when `wait_render` was set and the renderer confirmed within 500 ms.

The controller sleeps until the next expiry. The renderer requests animation frames only while something moves, and repaints only the changed area.

To add an annotation type: add the enum variant in `model.rs`, its required fields in `validate.rs`, and one function in `draw.ts`.
