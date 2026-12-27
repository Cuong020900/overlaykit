# OverlayKit

Lets AI agents and scripts draw on top of your screen: circles, arrows, callouts, highlights, toasts and more. The overlay is transparent, clicks go through it, and it never takes focus. It works with any agent through MCP, a CLI or a local REST API.

OverlayKit only draws. It does not see the screen, click or type.

| Platform | State |
|---|---|
| Windows x64 | Works, see the [checklist](docs/platform-checklist.md) |
| macOS arm64, x64 | Code and CI exist, never run on a Mac |

## Quick start

Install `OverlayKit_0.1.0_x64-setup.exe`. It is unsigned, so Windows warns. Programs are placed in `%LOCALAPPDATA%\OverlayKit`.

```bash
overlaykit start
overlaykit circle --x 500 --y 300 --radius 50 --color red --animate pulse:1000:3
overlaykit callout --x 800 --y 450 --width 150 --height 40 --text "Click here"
overlaykit toast --text "Login test passed" --type success
overlaykit clear
```

Add `--json` for machine-readable output. `overlaykit --help` lists every command.

## MCP

    claude mcp add overlaykit -- "C:\Users\YOU\AppData\Local\OverlayKit\overlaykit.exe" mcp --autostart

Codex and other clients: [docs/mcp-integration.md](docs/mcp-integration.md).

## You stay in control

| Action | Shortcut |
|---|---|
| Hide or show | Ctrl/Cmd+Alt+Shift+H |
| Clear all | Ctrl/Cmd+Alt+Shift+C |
| Pause and clear | Ctrl/Cmd+Alt+Shift+P |

The tray menu has the same actions. Agents cannot undo a pause or show a hidden overlay. Start the app a second time to open Settings.

## Build

Needs Rust, Node and, on Windows, the MSVC build tools.

```bash
npm --prefix apps/desktop ci
scripts/package-windows.sh
scripts/package-macos.sh aarch64-apple-darwin
```

`package-windows.sh` cross-compiles from Linux or WSL with cargo-xwin, LLVM and NSIS. On Windows itself, follow the steps in `.github/workflows/release.yml`. Results are in `dist/`.

## Demo

Open `examples/demo-flow/index.html`, then:

```bash
overlaykit batch --file examples/demo-flow/gallery.json
python examples/demo-flow/demo_cli.py
python examples/demo-flow/demo_mcp.py
OVERLAYKIT_TOKEN=$(overlaykit token) python examples/demo-flow/demo_rest.py
```

## Documentation

[Architecture](docs/architecture.md) · [Coordinates](docs/coordinate-system.md) · [API](docs/api-reference.md) · [Security](docs/security.md) · [Troubleshooting and limits](docs/troubleshooting.md) · [Measurements](benchmarks/results.md)

MIT license.
