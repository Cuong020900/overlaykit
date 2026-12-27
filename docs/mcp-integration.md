# MCP

`overlaykit mcp` is a stdio MCP server. The client starts it as a subprocess. It needs the desktop app, and `--autostart` starts that when required.

Any client that can launch local stdio servers works. Clients that accept only remote servers cannot use it; they can use the CLI or REST API if they can run commands on this computer.

Claude Code:

    claude mcp add overlaykit -- "C:\Users\YOU\AppData\Local\OverlayKit\overlaykit.exe" mcp --autostart

Claude Code inside WSL can start the Windows program:

    claude mcp add overlaykit -- /mnt/c/Users/YOU/AppData/Local/OverlayKit/overlaykit.exe mcp --autostart

Codex, `~/.codex/config.toml`:

```toml
[mcp_servers.overlaykit]
command = "overlaykit"
args = ["mcp", "--autostart"]
```

Other clients:

```json
{ "mcpServers": { "overlaykit": { "command": "overlaykit", "args": ["mcp", "--autostart"] } } }
```

On macOS the program is `/Applications/OverlayKit.app/Contents/MacOS/overlaykit`.

## Tools

| Tool | Required arguments |
|---|---|
| `get_displays`, `get_status` | none |
| `draw_circle` | `x`, `y`, `radius` |
| `draw_rectangle`, `highlight`, `spotlight` | `x`, `y`, `width`, `height` |
| `draw_arrow`, `draw_line` | `from`, `to` |
| `draw_path` | `points` |
| `draw_text` | `x`, `y`, `text` |
| `draw_callout` | `target`, `text` |
| `show_toast` | `text` |
| `show_step` | `step`, `total` |
| `show_progress` | `percent` |
| `draw_batch` | `annotations` |
| `update_annotation` | `annotation_id`, `patch` |
| `remove_annotation` | `annotation_id` |
| `clear_annotations` | none, clears the client's own session |
| `list_annotations`, `create_session` | none |
| `end_session` | `session_id` |

Drawing tools also accept `display_id`, `coordinate_space`, `session_id`, `color`, `stroke_width`, `duration_ms`, `animation`, `style`, `z_index` and `wait_render`.

Each client gets its own session, which ends when it disconnects. Errors are tool errors with JSON such as `{"error":{"code":"paused","message":"..."}}`.
