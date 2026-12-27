# OverlayKit plan

## Goal

A transparent, click-through, always-on-top overlay that any AI agent or script controls through MCP, CLI or REST.

## Status

Built. Windows runs and is packaged. macOS only type-checks and was never run. Open checks are in `docs/platform-checklist.md`.

## DAG

```mermaid
graph TD
  S1[1 Workspace + overlay PoC] --> S2[2 Core engine]
  S2 --> S3[3 IPC + controller]
  S2 --> S4[4 Renderer]
  S3 --> S5[5 CLI + MCP]
  S3 --> S6[6 REST API]
  S3 --> S7[7 Tray, settings, shortcuts]
  S1 --> S8[8 Platform reliability]
  S3 --> S8
  S4 --> S9[9 Examples + docs]
  S5 --> S9
  S6 --> S9
  S7 --> S10[10 Package + CI]
  S8 --> S10
  S9 --> S10
```

Step 1 is a gate: if the overlay fails on real Windows, the window layer is fixed before anything else is built.

## Progress

| Step | File | Depends on | Status |
|---|---|---|---|
| 0 | Toolchain | - | Done |
| 1 | [Workspace + overlay PoC](1_workspace_and_overlay_poc.md) | 0 | Done |
| 2 | [Core engine](2_core_engine.md) | 1 | Done |
| 3 | [IPC + controller](3_ipc_and_controller.md) | 2 | Done |
| 4 | [Renderer](4_renderer.md) | 2 | Done |
| 5 | [CLI + MCP](5_cli_and_mcp.md) | 3 | Done |
| 6 | [REST API](6_rest_api.md) | 3 | Done |
| 7 | [Tray, settings, shortcuts](7_tray_settings_shortcuts.md) | 3 | Done |
| 8 | [Platform reliability](8_platform_reliability.md) | 1, 3 | Done |
| 9 | [Examples + docs](9_examples_and_docs.md) | 4, 5, 6 | Done |
| 10 | [Package + CI](10_package_and_ci.md) | 7, 8, 9 | Done |

## Architecture

```text
AI agent ─ MCP stdio ─┐
Script ─── CLI ───────┤ overlaykit(.exe)
                      │ named pipe / unix socket
                      ▼
             overlaykit-desktop(.exe)
  REST ─────► Controller ─► Scene ─► per-display snapshot ─► Canvas window per monitor
  Tray/keys ─►    ▲                                              │
                  └──────────────── render ack ──────────────────┘
```

Two binaries, because a Windows GUI-subsystem exe has no usable console output and a console exe would flash a terminal.

| Path | Content |
|---|---|
| `crates/overlay-core` | model, commands, validation, coords, scene, sessions, limits, errors |
| `crates/overlay-ipc` | framing, client, server, pipe/socket access control |
| `crates/overlay-cli` | `overlaykit` binary: CLI and `mcp` |
| `apps/desktop/src-tauri` | `overlaykit-desktop`: controller, windows, REST, tray, settings |
| `apps/desktop/src` | overlay canvas renderer, settings page |

The seven suggested crates become three plus the app. Protocol types live in core, MCP in the CLI, REST and platform code in the app.

## Verified facts

| Fact | Evidence |
|---|---|
| Rust 1.101, tauri 2.13.1, rmcp 3.17, axum 0.8, tokio 1 compile together for Windows from this WSL | Spike built, 8.6 MB exe, 2m35s cold |
| tao sets `WS_EX_TRANSPARENT + WS_EX_LAYERED` for ignore-cursor, `WS_EX_NOACTIVATE` for non-focusable, `WS_EX_TOPMOST` for on-top | tao 0.38 `window_state.rs` |
| Windows host: build 26300, WebView2 159, one 1920x1200 monitor | PowerShell query |
| tokio has named pipes and unix sockets, so no IPC crate is needed | tokio `net` |
| macOS over fullscreen needs a non-activating NSPanel, level `.screenSaver`, accessory policy, `canJoinAllSpaces + canJoinAllApplications + fullScreenAuxiliary + stationary` | Apple DTS answer, thread 826308 |
| `tauri-nspanel` 2.1.1 exposes panel conversion, level, style mask and collection behaviour | crate source |
| `macOSPrivateApi` is a no-op since Tauri 2.12.1, the APIs are always on | Tauri config reference |
| MSI builds only on Windows, NSIS builds from Linux | Tauri installer docs |

Verified later: overlay behaviour on Windows, NSIS bundling from WSL, macOS type-check from Linux.

## Decisions

- Your rules beat the pasted spec where they conflict: no automated tests, no code comments. The spec's test sections (13, 20, 24) are replaced by running the real app and a manual checklist.
- macOS cannot be run or linked here. Its code is written and type-checked if possible, built in GitHub Actions, and documented as unverified until someone runs it on a Mac.
- Streamable HTTP for MCP is skipped. stdio plus REST cover the need.
- Section 18 features are skipped.
- The desktop bundle includes the CLI as a sidecar.

## Risks

| Risk | Handling |
|---|---|
| A Tauri report says ignore-cursor still blocked clicks on Windows (#11461, closed without a repro) | Step 1 gate with a real click into a window below. Fallback: apply extended styles to child HWNDs, then a native Win32 layered window |
| Shell treats a monitor-sized topmost window as fullscreen | Set the `NonRudeHWND` window property |
| WebView2 memory is higher than native drawing | Measure and report the real number |
| Relocated NSIS fails inside the Tauri bundler | Fall back to `sudo apt install nsis`, run by the user |

## Done when

Overlay is transparent and click-through on this Windows host, CLI, MCP and REST all draw through one controller, expiry, sessions, pause and hide work, the demo runs end to end, the Windows installer exists, macOS CI is configured, and the docs list what is unverified.
