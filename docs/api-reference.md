# API reference

The REST API is described in [openapi.json](openapi.json), also served at `/v1/openapi.json`. Enable it in Settings, then get the token with `overlaykit token`.

```bash
curl -X POST http://127.0.0.1:37291/v1/annotations \
  -H "Authorization: Bearer $OVERLAYKIT_TOKEN" -H "Content-Type: application/json" \
  -d '{"type":"circle","position":{"x":500,"y":300},"radius":50}'
```

## Annotation types

| Type | Required fields |
|---|---|
| `circle` | `position`, `radius` |
| `ellipse` | `bounds`, or `position`, `radius_x`, `radius_y` |
| `rectangle`, `rounded_rectangle`, `highlight`, `spotlight`, `pulsing_border` | `bounds` |
| `line`, `arrow` | `from`, `to` |
| `polyline`, `path`, `polygon` | `points` |
| `text`, `badge` | `position`, `text` |
| `tooltip`, `callout` | `target`, `text` |
| `toast` | `text` |
| `step` | `step`, `total` |
| `progress` | `percent`, 0 to 100 |
| `ripple`, `pointer`, `marker` | `position` |

Animations: `fade_in`, `fade_out`, `pulse`, `bounce`, `scale_in`, `draw`, `ripple`, with `duration_ms` and `repeat`. `transition_ms` on an update animates position, size and opacity.

## Lifetime

`duration_ms` defaults to the user's setting. `0` keeps an annotation until its session ends. Sessions end explicitly, after 30 idle minutes, or, for MCP clients, on disconnect. Expiry uses a monotonic clock.

## Errors

| Code | REST status | CLI exit code |
|---|---|---|
| `invalid_input`, `ambiguous_coordinates`, `version_mismatch` | 400 | 1 |
| `forbidden` | 403 | 1 |
| `not_found`, `unknown_display` | 404 | 1 |
| `stale_topology` | 409 | 1 |
| `paused` | 423 | 1 |
| `limit_exceeded`, `rate_limited` | 429 | 1 |
| `unavailable` | 503 | 3 |
| `timeout` | 504 | 4 |

A missing token returns 401. A wrong command line returns exit code 2.

## Limits

500 annotations, 64 sessions, 100 items per batch, 2000 points, 2000 characters, 1 MiB per message, 32 connections, 100 commands per second per connection with bursts of 200. REST counts as one connection.
