## What's new

- **File > Import…** brings the other scene's Schematic pages, with their
  notes, groups, wire elbows and nodegraph ports.

## Build log

- #3348 (branch import-brings-schematic-pages): the import carried the rig
  but not its layout. `rigging/page_carry.rs` gives each part a new id and
  renames what it points at; a taken name gets " (2)". Tests:
  `tests/schematic_page_import.rs`. Not hand-checked.
