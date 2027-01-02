## What's new

- Renderer kits can use **Antialiasing Filter** and **Filter Width** under
  **Sampling**. You can keep the same settings when switching renderers.

## Build log

- `uses = ["pixel_filter"]` enables both RS-S05 rows. Render and scene
  snapshots carry the filter and width. Changing either refreshes a live
  renderer's scene. Tests named `kit_pixel_filter` cover the settings,
  snapshots and live updates. No manual window check.
