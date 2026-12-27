# Measurements

Windows 11 build 26300, one 1920x1200 display at 100 %, WebView2 159, release build, 2026-12-27. One run each.

| Measure | Result |
|---|---|
| Command to render acknowledgement, 200 samples over IPC | p50 5.4 ms, p95 16.8 ms, max 19.0 ms |
| CPU time while idle, all 7 processes, 20 s | 0 ms |
| Private memory, desktop process | 5.9 MB |
| Private memory, with WebView2 processes | 185 MB |
| Installer size | 3.8 MB |

"Render acknowledgement" means the canvas was drawn. It does not include the time until the monitor shows the frame.

Repeat the latency test with `overlaykit bench`. macOS has not been measured.
