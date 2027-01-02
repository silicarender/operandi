//! Selection sets on a Polygon Bevel's new geometry (EXS-30 to EXS-36).
//! Not Extrude's rule: a new side belongs with the polygon it came from,
//! and the raised border is in the sets of the border below it. What was
//! there before the bevel keeps its sets.
use crate::Mesh;
use crate::selection_sets::is_reserved_edge_key;
use crate::topology::edge_key;
use std::collections::{BTreeMap, BTreeSet};

/// `origins` names the source point of every point in `out`, `owners` the
/// source polygon of every polygon; the source's own come first. `uprights`
/// says which source polygons were bevelled when upright edges join sets
/// too (Group on).
pub(crate) fn join(
    source: &Mesh,
    origins: &[u32],
    owners: &[usize],
    uprights: Option<&[bool]>,
    out: &mut Mesh,
) {
    let from = &source.attributes;
    let new_points = || (source.vertices.len() as u32..).zip(&origins[source.vertices.len()..]);
    for (name, set) in &mut out.attributes.vertex_sets {
        let old = &from.vertex_sets[name];
        set.extend(new_points().filter(|(_, v)| old.contains(v)).map(|n| n.0));
    }
    let new_faces = || (source.faces.len() as u32..).zip(&owners[source.faces.len()..]);
    for (name, set) in &mut out.attributes.polygon_sets {
        let old = &from.polygon_sets[name];
        let came = new_faces().filter(|&(_, &f)| old.contains(&(f as u32)));
        set.extend(came.map(|n| n.0));
    }
    if from.edge_sets.keys().all(|name| is_reserved_edge_key(name)) {
        return;
    }
    let edges: BTreeSet<_> = out
        .edges()
        .into_iter()
        .map(|(a, b)| edge_key(a, b))
        .collect();
    // A copy counts only while the edge it stands on is still there: over
    // an edge that two polygons bevelled together share, nothing joins
    // (EXS-34). An upright edge has one source point, so it isn't a copy:
    // with Group off it joins nothing (EXS-33).
    let outside = uprights.map(|bevelled| outside_edges(source, bevelled));
    let outside = outside.unwrap_or_default();
    let upright = edges.iter().filter_map(|&(a, b)| {
        let from = origins[a as usize];
        let old = outside.get(&from)?;
        (from == origins[b as usize]).then_some(((a, b), *old))
    });
    let copies: Vec<_> = edges
        .iter()
        .map(|&(a, b)| ((a, b), edge_key(origins[a as usize], origins[b as usize])))
        .filter(|(new, old)| new != old && edges.contains(old))
        .chain(upright)
        .collect();
    for (name, set) in &mut out.attributes.edge_sets {
        if !is_reserved_edge_key(name) {
            let old = &from.edge_sets[name];
            set.extend(copies.iter().filter(|(_, e)| old.contains(e)).map(|c| c.0));
        }
    }
}

/// For each point of a bevelled polygon, the old edge whose sets its upright
/// edges join: of the edges there that no bevelled polygon uses, the first
/// one, going through the polygons by number and through each polygon from
/// its closing edge on (EXS-35, EXS-36). A point without one isn't listed.
fn outside_edges(source: &Mesh, bevelled: &[bool]) -> BTreeMap<u32, (u32, u32)> {
    let mut points: BTreeSet<u32> = BTreeSet::new();
    let mut inside = BTreeSet::new();
    let edges_of = |f: usize| {
        let vs = &source.faces[f].vertices;
        let before = vs.iter().cycle().skip(vs.len().max(1) - 1);
        before.zip(vs).map(|(&a, &b)| edge_key(a, b))
    };
    for f in (0..source.faces.len()).filter(|&f| bevelled[f]) {
        points.extend(&source.faces[f].vertices);
        inside.extend(edges_of(f));
    }
    let mut first = BTreeMap::new();
    for f in (0..source.faces.len()).filter(|&f| !bevelled[f]) {
        for edge in edges_of(f).filter(|e| !inside.contains(e)) {
            for v in [edge.0, edge.1] {
                if points.contains(&v) {
                    first.entry(v).or_insert(edge);
                }
            }
        }
    }
    first
}
