## What's new

- Polygon Bevel puts its new points, sides and raised edges in the right
  selection sets, and works on a mesh with weight, color or morph maps from
  an imported file.

## Build log

- Raised points copy their base point's sets and map values, sides take the
  sets of the polygon they came from, raised edges those of the edge below
  (EXS-30 to EXS-34), upright edges those of the first old edge outside the
  bevel at their point (EXS-35, EXS-36). Before, new geometry joined no set, and a typed map
  made Bevel refuse.
- The rules are in `bevel_sets.rs`. Smart Inset and Scale Offset, built on
  Bevel, stay as they were (`sets_stay`).
- What is still open: [questions](../questions/extrude-selection-sets.md).
- Tests: `bevel_selection_sets.rs`.
