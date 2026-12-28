# OverlayKit

Lets AI agents and scripts draw on top of your screen: circles, arrows, callouts, highlights, toasts and more. The overlay is transparent, clicks go through it, and it takes focus only while you draw by hand. It works with any agent through MCP, a CLI or a local REST API.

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

On macOS the program is `/Applications/OverlayKit.app/Contents/MacOS/overlaykit`. Codex and other clients: [docs/mcp-integration.md](docs/mcp-integration.md).

### Claude Code skill

The [skill](.claude/skills/overlaykit/SKILL.md) teaches Claude to find things in a screenshot, point at them and clean up. Install it for all projects:

```bash
mkdir -p ~/.claude/skills/overlaykit
curl -fsSL https://raw.githubusercontent.com/Cuong020900/overlaykit/main/.claude/skills/overlaykit/SKILL.md -o ~/.claude/skills/overlaykit/SKILL.md
```

Then ask, for example, "show me on my screen where to change the Wi-Fi network".

## Draw by hand

Press Ctrl/Cmd+Alt+Shift+D, or choose "Draw on screen" in the tray menu, then drag on the screen.

| Key | Action |
|---|---|
| A, R, O, F, T | Arrow, rectangle, oval, freehand, text |
| 1 to 5 | Color |
| Ctrl/Cmd+Z | Undo |
| Enter, Shift+Enter | Finish text, new line |
| Esc | Leave draw mode |

While draw mode is on, the overlay takes the mouse and keyboard. Drawings stay until you clear them. Agents can read them, so you can circle something and ask "what is this?", but they cannot change them. Only clearing every session, which is off by default in Settings, lets an agent remove them.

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
