---
name: overlaykit
description: Point at and explain things on the user's real screen with OverlayKit annotations (callouts, highlights, arrows, spotlight, toasts, step indicators). Use when the user asks to show, point out, highlight, circle or walk through something on their screen, or wants on-screen progress while you work. Not for drawing images, diagrams or editing files.
---

# OverlayKit

OverlayKit draws on top of the screen. It cannot see, click or type, so find positions with a screenshot first.

Use the `overlaykit` MCP tools when available. Otherwise use the CLI:

- macOS: `/Applications/OverlayKit.app/Contents/MacOS/overlaykit`
- Windows: `%LOCALAPPDATA%\OverlayKit\overlaykit.exe`

If the app is not running, run `overlaykit start`. If it is not installed, point the user to https://github.com/Cuong020900/overlaykit/releases and stop.

## Routine

1. **Displays.** Call `get_displays` once.
2. **Screenshot.** Only when the task needs a position on screen. A request to show or point at something on the screen is enough permission. Capture one whole display to a temporary file, then read the image.
   - macOS main display: `screencapture -x /tmp/overlaykit.png`. Second display: `screencapture -x -D 2 /tmp/overlaykit.png`.
   - Windows: use a screenshot tool if you have one, or PowerShell `CopyFromScreen` with the bounds of one screen.
3. **Convert.** Use `coordinate_space: "normalized"`: x and width divided by the image width, y and height divided by the image height, using the size of the image as you see it. Never pass screenshot pixels as logical coordinates.
4. **Draw.** Give the box of the element, not just its center. Pass `display_id` when it is not the primary display.
5. **Check.** When the target is small, take another screenshot and correct the position if it is off.
6. **Clean up.** Clear before each new step and at the end. Delete the screenshot file.

If the screenshot is black or shows only the wallpaper on macOS, ask the user to allow Screen Recording for their terminal in System Settings, Privacy & Security.

## When the user marked something

The user can draw by hand with Ctrl/Cmd+Alt+Shift+D. If they say "this", "here" or "what I circled", call `list_annotations` with `session_id: "user"` (CLI: `overlaykit --json list --session user`), take a screenshot, and look at the area they marked. Listed coordinates are logical: divide by the display's `logical_size` and multiply by the image size. You cannot change these drawings.

## Which tool

| Goal | Tool |
|---|---|
| Explain one element | `draw_callout` |
| Mark an area | `highlight` or `draw_rectangle` |
| Focus on one area only | `spotlight` |
| Mark a button | `draw_circle` with `pulse` |
| Several steps | `show_step` plus `draw_callout` |
| Long work | `show_progress`, then `update_annotation` with `percent` |
| Result | `show_toast` with `status` |
| Several at once | `draw_batch` |

Callout around a button seen at pixel box 1200,640,180,48 in a 1600x1000 image:

```json
{
  "target": { "x": 0.75, "y": 0.64, "width": 0.1125, "height": 0.048 },
  "coordinate_space": "normalized",
  "text": "Click here to sign in",
  "duration_ms": 15000
}
```

The same with the CLI:

```bash
overlaykit callout --space normalized --x 0.75 --y 0.64 --width 0.1125 --height 0.048 --text "Click here to sign in" --duration 15000
```

## Rules

- At most three annotations at a time. Keep text to one short sentence, in the user's language.
- The default lifetime is about 5 seconds. Use 10000 to 20000 ms for text to read. With `duration_ms: 0`, clear it yourself.
- In a walkthrough, show one step, then wait for the user before the next. Take a new screenshot each time, because the screen has changed.
- Do not put passwords, tokens or other private data from the screen into annotations or replies.
- Error `paused` means the user stopped drawing. Do not retry. Continue in text.
- `overlay_visible: false` means the user hid the overlay. Tell them, and do not keep drawing.
- Clear only your own annotations. The CLI shares one session named `cli`, so pass `--session NAME` when several agents run.
