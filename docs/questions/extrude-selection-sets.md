# Extrude, Spike and Polygon Bevel: selection sets and vertex maps

The measured rules are EXS-01 to EXS-35, in the spec "Extrude, Spike and
Polygon Bevel: sets and maps" (2027-01-02).

**Limit:** they were measured on flat squares only. Shapes with bevels, and
subdivision surfaces, are being measured now; correct this file and the code
if that changes a rule.

- **EXS-Q1 (answered 2027-01-02, EXS-25).** Spike's tip gets no value in a
  morph map, not even when every corner has one.
- **EXS-Q2 (open).** Polygon Bevel with Group on: an upright edge can join a
  set (EXS-35). Which outer edge counts when several meet at its point? Until
  it's measured an upright edge never joins one (`bevel_sets.rs`).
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
  rules. Smart Inset and Scale Offset are built on Bevel but were not
  measured: what they add joins no set, as before (`sets_stay`).

Ours on purpose: after a Thick extrude the reference puts one extra old point
in a point set (EXS-10). We don't; old points keep the sets they had.
