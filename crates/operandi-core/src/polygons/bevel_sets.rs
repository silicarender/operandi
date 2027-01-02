//! Selection sets on a Polygon Bevel's new geometry (EXS-30 to EXS-34).
//! Not Extrude's rule: a new side belongs with the polygon it came from,
//! and the raised border is in the sets of the border below it. What was
//! there before the bevel keeps its sets.
use crate::Mesh;
use crate::selection_sets::is_reserved_edge_key;
use crate::topology::edge_key;
use std::collections::BTreeSet;

/// `origins` names the source point of every point in `out`, `owners` the
/// source polygon of every polygon; the source's own come first.
pub(crate) fn join(source: &Mesh, origins: &[u32], owners: &[usize], out: &mut Mesh) {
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
    // (EXS-34). An upright edge has one source point, so it isn't a copy
    // (EXS-33); the case where one does join is open (EXS-Q2).
    let copies: Vec<_> = edges
        .iter()
        .map(|&(a, b)| ((a, b), edge_key(origins[a as usize], origins[b as usize])))
        .filter(|(new, old)| new != old && edges.contains(old))
        .collect();
    for (name, set) in &mut out.attributes.edge_sets {
        if !is_reserved_edge_key(name) {
            let old = &from.edge_sets[name];
            set.extend(copies.iter().filter(|(_, e)| old.contains(e)).map(|c| c.0));
        }
    }
}
