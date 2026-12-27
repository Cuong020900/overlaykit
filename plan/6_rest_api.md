# 6. REST API

`apps/desktop/src-tauri/src/rest.rs`, axum.

- Off by default. Binds only `127.0.0.1`, default port 37291. Toggling or changing the port in settings restarts only the listener.
- Endpoints from spec section 11, plus `GET /v1/openapi.json`.
- Bearer token: 32 random bytes, stored in the user config directory, constant-time comparison. `overlaykit token` prints it.
- Every endpoint except `/v1/health` needs the token.
- Requests with an `Origin` header are rejected, and `Host` must be `127.0.0.1` or `localhost` with the right port. No CORS headers.
- Body limit 1 MiB.
- Status mapping: invalid 400, missing token 401, forbidden 403, not found 404, stale topology 409, limits and rate 429, paused 423, timeout 504.
- `docs/openapi.json` is written by hand and embedded with `include_str!`.
