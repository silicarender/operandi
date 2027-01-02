## What's new

- A **Weight Map Falloff** shows its own **Strength** channel, which can be
  animated, and no longer lists the Linear falloff's channels, which did
  nothing.

## Build log

- #3362 (branch weight-map-falloff-channels): `anim/falloff_channels.rs`
  offered the layer channels to a falloff that reads no layer. Key light on
  the Strength row (UIC-112). Old keys on the dead channels are ignored.
  Tests: `tests/meshop_falloff_weight_map.rs`. Not hand-checked.
