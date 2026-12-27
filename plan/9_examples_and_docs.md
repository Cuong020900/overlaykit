# 9. Examples and docs

## Examples

- `examples/demo-flow/index.html`: standalone login page used as the target.
- `examples/demo-flow/demo.sh`, `demo.ps1` (CLI), `demo_rest.py`, `demo_mcp.py`: the ten steps from spec section 21. Python uses only the standard library.
- `examples/demo-flow/gallery.json`: every annotation type, run with `overlaykit batch --file`.
- `examples/playwright`, `examples/python`, `examples/typescript`: small clients.

## Docs

- `README.md`: install, quick start, MCP config for Claude Code, Codex and generic clients, limits.
- `docs/architecture.md, mcp-integration.md, coordinate-system.md, api-reference.md, security.md, troubleshooting.md, platform-checklist.md`
- `coordinate-system.md` explains mapping from a screenshot: `x / screenshot_width` gives a normalized coordinate that is correct at any scale.
- `troubleshooting.md` covers exclusive fullscreen, elevated apps, UAC and lock screens, Spaces and virtual desktops.
- `CHANGELOG.md`

## Verify

Run the gallery and all three demos on the Windows host, with one gallery screenshot checked for every type.
