# 5. CLI and MCP

Binary `overlaykit`, crate `overlay-cli`.

## CLI

- `status, displays, circle, rect, line, arrow, path, text, callout, highlight, spotlight, toast, step, progress, marker, draw, batch, update, remove, clear, list, session create|end, start, token, bench, mcp`
- `draw` and `batch` read JSON from `--file` or stdin.
- Shared flags: `--display --space --color --stroke-width --duration --animate --session --wait-render --json`.
- Exit codes: 0 ok, 1 command error, 2 usage, 3 desktop app not running, 4 timeout. With `--json`, errors are JSON too.
- `start` launches the desktop binary next to the CLI and waits for IPC. Without it, code 3 prints `run: overlaykit start`.
- `bench` measures command-to-render latency with `--wait-render` semantics, prints p50, p95, max, and finishes within a minute.

## MCP

- `rmcp` 3 with `#[tool_router]`, `Parameters<T>` and stdio transport.
- All 21 tools from spec section 9, using its flat argument names. Each builds a `Command` and sends it over IPC.
- Descriptions state units, origin, defaults and one example.
- Failures return a tool error with the structured code, so the model can correct itself.
- Server instructions explain the loop: `get_displays`, convert screenshot coordinates, draw, clear.
- `overlaykit mcp --autostart` launches the desktop app when needed.
- The IPC connection reconnects if the desktop app restarts.

## Verify

A raw JSON-RPC session through the Windows exe: initialize, list tools, draw, list, clear.
