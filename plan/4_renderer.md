# 4. Renderer

`apps/desktop/src/overlay/`: `main.ts`, `draw.ts`, `animate.ts`, `layout.ts`, `types.ts`. No framework.

- Canvas backing size is CSS size times `devicePixelRatio`, so logical coordinates are CSS pixels.
- On start the page asks for its snapshot, then listens for `scene` events.
- A map from type to draw function. A new type is one enum variant and one function.
- `requestAnimationFrame` runs only while an animation or transition is active. A static scene draws once.
- Redraws clear and draw only the union of old and new bounds. Spotlight forces a full redraw.
- Snapshots carry `age_ms`, so animations resume correctly after a reload.
- `prefers-reduced-motion` or the setting turns animations into a static final state.

## Layout

- Text wraps at 360 px by default and respects newlines.
- Callout and tooltip `auto` tries bottom, top, right, left, takes the first that fits, then clamps to the display.
- Toasts stack top-right. Step and progress sit bottom-center unless positioned.
- Spotlight dims the display and cuts holes for all active spotlights.
- Text gets a dark outline or background so it is readable on any window.
