# 2. Core engine

Crate `overlay-core`. No async, no Tauri.

## Model

- `AnnotationSpec`: `type`, `display_id` (default `primary`), `coordinate_space` (default `logical`), geometry, `text`, `style`, `animation`, `duration_ms`, `z_index`, `session_id`.
- `AnnotationType`: circle, ellipse, rectangle, rounded_rectangle, line, arrow, polyline, polygon, path, text, tooltip, callout, toast, badge, step, progress, highlight, spotlight, pulsing_border, ripple, pointer, marker.
- Animated stroke is the `draw` animation on any stroke. Success, warning, error, info and loading are the `status` field on marker, toast and badge.
- Geometry fields: `position`, `bounds`, `radius`, `radius_x`, `radius_y`, `points`, `from`, `to`, `target`, `placement`, `value`, `step`, `total`.
- `Style`: every option in spec section 7, all optional, merged over settings defaults.
- `Animation`: fade_in, fade_out, pulse, bounce, scale_in, draw, ripple with `duration_ms`, `repeat` (0 means until expiry).
- `transition_ms` on update for smooth position and opacity changes.

## Commands

`GetStatus, GetDisplays, Create, Batch, Update, Remove, Clear{session|display|all}, List, CreateSession, EndSession`

## Coordinates, `coords.rs`

| Space | Conversion to display-logical |
|---|---|
| `logical` | unchanged |
| `physical` | divide by `scale_factor` |
| `normalized` | multiply by logical size, input must be 0..1 |
| `global` | find the containing display, subtract its origin, then convert |

- Global units are physical pixels on Windows and points on macOS, matching each OS. `get_displays` returns `global_unit`.
- Lengths such as radius convert too. Normalized radius uses the smaller display side.
- A global shape must start inside one display, otherwise `ambiguous_coordinates`.
- Optional `topology_revision` in a request returns `stale_topology` when it no longer matches.

## Lifecycle

- Expiry uses `Instant`. Default duration 5 s from settings, `duration_ms: 0` is persistent.
- Persistent annotations end with their session. Idle sessions end after 30 minutes.
- MCP clients get their own session, ended on disconnect. CLI uses session `cli`, REST uses `rest`.
- Batch validates everything first, then commits once.

## Limits

500 annotations, 64 sessions, 100 per batch, 2000 points, 2000 characters, 1 MiB per message, coordinates within ±100000, stroke up to 200, font 6..200, duration up to 24 h.

## Errors

`{code, message, field?, index?}` with codes: `invalid_input, not_found, unknown_display, stale_topology, ambiguous_coordinates, limit_exceeded, rate_limited, paused, forbidden, timeout, unavailable, version_mismatch`.

NaN, infinity, unknown fields and bad colors are rejected. Colors go through `csscolorparser`.
