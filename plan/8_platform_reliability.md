# 8. Platform reliability

## Display changes

- Windows: a hidden message window receives `WM_DISPLAYCHANGE` and `WM_DPICHANGED`. macOS: `NSApplicationDidChangeScreenParametersNotification`. No polling.
- After a 250 ms debounce the monitors are read again and `topology_revision` increases.
- Removed display: its window closes and its annotations are removed.
- Changed size, scale or rotation: the window is resized, normalized annotations are resolved again, others on that display are removed because their position is stale.
- Moved display: the window moves and its annotations stay.
- Sleep, resume and Explorer restart: topmost is applied again.

## Coordinates per platform

- Windows uses per-monitor DPI v2. Monitor rectangles are physical and may be negative.
- macOS monitor positions from tao are converted back to points before use.
- Display ids are stable for the same OS device name. `primary` is always an alias.

## Verify here

The host has one monitor, so hotplug, mixed DPI and rotation cannot be run. They go into the manual checklist as unverified. Resolution or scale changes on the user's screen are not made without asking.

## Performance

Measure and record in `benchmarks/results.md`: cold start, idle CPU over 20 s, memory of the desktop process plus WebView2 children, p95 render latency from `overlaykit bench`.
