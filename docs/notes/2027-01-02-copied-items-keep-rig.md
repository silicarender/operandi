## What's new

- Copying items and pasting them, here or in another scene, keeps their
  animation and the links, constraints and modifiers between them.
  **Save Assembly Preset…** keeps them too.
- An animated item put somewhere new plays from there instead of jumping
  back to its old place.

## Build log

- #3347 (branch copied-items-keep-rig): the scene cut out for an item copy or
  an Assembly preset had no animation at all. `preset/cut_animation.rs` adds
  the keys, actors and whole rig pieces. A piece that reaches an item outside
  the copy stays behind (CLP-Q1468). Position keys move with a placed preset
  (`preset/placement.rs`), except those an actor plays. Schematic pages don't
  come along. Tests in `tests/clipboard.rs`. Not hand-checked.
