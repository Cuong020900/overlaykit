# Coordinates

The origin is the top-left corner of the display. `get_displays` returns every display.

| `coordinate_space` | Meaning |
|---|---|
| `logical` (default) | Display-relative units after OS scaling |
| `physical` | Display-relative pixels |
| `normalized` | 0 to 1 across the display. A radius uses the shorter side |
| `global` | Virtual desktop. Physical pixels on Windows, points on macOS, see `global_unit` |

A global shape is placed on the display that contains its first point and clipped there.

## From a screenshot

Screenshots are often resized, so do not assume their size matches the display. For a screenshot of one whole display:

    x = pixel_x / screenshot_width
    y = pixel_y / screenshot_height
    coordinate_space = "normalized"

This is correct at every resolution and scale. For a cropped screenshot, add the crop offset first. For one image of several displays, find the display first and use sizes relative to it.

## Display changes

`topology_revision` increases when displays change. Annotations on a removed display are deleted. When size or scale changes, normalized annotations are placed again and others with coordinates are deleted, because their position is stale. Send `topology_revision` with a REST or IPC write to get `stale_topology` instead of drawing in the wrong place.
