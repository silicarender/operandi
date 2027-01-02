# Extrude, Spike and Polygon Bevel: selection sets and vertex maps

The measured rules are EXS-01 to EXS-36, in the spec "Extrude, Spike and
Polygon Bevel: sets and maps" (2027-01-02).

Measured on flat grids, bevelled corners and rims, many-sided polygons and a
dome, with both kinds of subdivision; every rule held on all of them.
Group off and more than one segment were measured on the flat grid only.

- **EXS-Q1 (answered 2027-01-02, EXS-25).** Spike's tip gets no value in a
  morph map, not even when every corner has one.
- **EXS-Q2 (answered 2027-01-02, EXS-35, EXS-36).** Polygon Bevel with Group
  on: an upright edge takes the sets of the first old edge at its point that
  no bevelled polygon uses (`outside_edges` in `bevel_sets.rs`).
- **EXS-Q3 (open).** What do Extrude, Spike and Polygon Bevel do with the other typed maps
  (UV, normal, vector, pose shape, tangents), and with values a map has on
  single polygon corners? Until it's measured they refuse such a mesh
  (`require_measured_typed_maps`, 2027-01-02).
- **EXS-Q4 (open).** Extrude with more than two segments: do all the
  in-between edges join the sets of the edge below? Measured with two; we do
  the same for more (`Extrusion::edge_sets`).
- **EXS-Q5 (open).** Does an edge set that Extrude empties (EXS-08) stay in
  the list? Ours stays, empty.
- **EXS-Q6 (open).** What color does Spike's tip get when only some corners
  have one? Until it's measured Spike refuses that polygon, as before.
- **EXS-Q7 (open).** Spike's tip in a weight map where no corner of that
  polygon has a value: we leave it without one.
- **EXS-Q8 (open).** Polygon Bevel was measured with one segment, Inner
  edges and every checkbox but Group off. With the other options (more
  segments, Outer, Square Corner, Thicken, Auto Weld) we follow the same
  rules, but with Square Corner no upright edge joins a set. Smart Inset and Scale Offset are built on Bevel but were not
  measured: what they add joins no set, as before (`sets_stay`).

Ours on purpose: when the original polygons stay behind as the bottom (Thick,
or Auto on a lone polygon or a whole open sheet), the reference puts points of
one copy in extra point sets (EXS-10). We don't; old points keep the sets
they had.
