//! Polygon Bevel on meshes with selection sets and vertex maps, with the
//! measured numbers (EXS-30 to EXS-36): a flat 3x3 grid, points 0 to 15 row
//! by row, squares 0 to 8, inset 0.1, shift 0.5.
use glam::DVec3;
use operandi_core::*;
use std::collections::BTreeSet;

fn grid() -> Mesh {
    let at = |i: u32| DVec3::new((i % 4) as f64, (i / 4) as f64, 0.);
    let square = |q: u32| {
        let v = q / 3 * 4 + q % 3;
        Face {
            vertices: vec![v, v + 1, v + 5, v + 4],
            uv: None,
            material: "Default".into(),
            smooth: false,
            part: None,
            material_label: None,
        }
    };
    let m = Mesh {
        vertices: (0..16).map(at).collect(),
        faces: (0..9).map(square).collect(),
        ..Default::default()
    };
    m.validate().unwrap();
    m
}

fn bevel(m: &Mesh, faces: &[u32], group: bool) -> Mesh {
    let options = BevelOptions::default();
    let out = bevel_geometry(m, faces, 0.5, 0.1, group, &options, None).unwrap();
    out.mesh.validate().unwrap();
    out.mesh
}

/// The raised copies of grid point `v`; one for each polygon bevelled on
/// its own.
fn raised(m: &Mesh, v: u32) -> Vec<u32> {
    let at = DVec3::new((v % 4) as f64, (v / 4) as f64, 0.5);
    let near = |&i: &u32| m.vertices[i as usize].distance(at) < 0.2;
    (16..m.vertices.len() as u32).filter(near).collect()
}

/// Whether polygon `f` of a bevelled square 4 is its cap or one of its sides.
fn from_square_4(m: &Mesh, f: u32) -> bool {
    f == 4 || f >= 9 && m.faces[f as usize].vertices.iter().any(|&v| v >= 16)
}

fn set<T: Ord + Copy>(members: &[T]) -> BTreeSet<T> {
    members.iter().copied().collect()
}

/// EXS-30.
#[test]
fn a_raised_point_copies_its_base_points_sets_and_values() {
    let mut m = grid();
    let a = &mut m.attributes;
    a.vertex_sets.insert("Set".into(), set(&[5, 7]));
    for (name, kind, value) in [
        ("Weight", "weight1", vec![0.3]),
        ("Morph", "relative_morph3", vec![0., 0., 1.]),
    ] {
        let map = TypedMap {
            kind: kind.into(),
            dimension: value.len() as u8,
            zero_default: false,
            points: [(5, value)].into(),
            corners: vec![],
        };
        a.typed_maps.insert(name.into(), map);
    }
    for group in [false, true] {
        let out = bevel(&m, &[4], group);
        let up = raised(&out, 5);
        assert_eq!(up.len(), 1);
        assert_eq!(out.attributes.vertex_sets["Set"], set(&[5, 7, up[0]]));
        for (name, map) in &out.attributes.typed_maps {
            let value = m.attributes.typed_maps[name].points[&5].clone();
            let want = [(5, value.clone()), (up[0], value)].into();
            assert_eq!(map.points, want, "{name}");
        }
    }
}

/// EXS-31.
#[test]
fn the_cap_and_sides_are_in_their_own_polygons_sets() {
    let mut m = grid();
    let sets = &mut m.attributes.polygon_sets;
    sets.insert("Own".into(), set(&[4]));
    sets.insert("Around".into(), set(&[1, 3, 5, 7]));
    for group in [false, true] {
        let out = bevel(&m, &[4], group);
        let all = 0..out.faces.len() as u32;
        let own: BTreeSet<u32> = all.filter(|&f| from_square_4(&out, f)).collect();
        assert_eq!(own.len(), 5);
        let sets = &out.attributes.polygon_sets;
        assert_eq!(sets["Own"], own);
        assert_eq!(sets["Around"], m.attributes.polygon_sets["Around"]);
    }
}

/// EXS-32: also for the rest of the outline, which isn't in the set.
#[test]
fn a_raised_edge_joins_the_sets_of_the_edge_below() {
    let mut m = grid();
    let sets = &mut m.attributes.edge_sets;
    sets.insert("Set".into(), set(&[(5, 6), (6, 10)]));
    sets.insert("#hardedge".into(), set(&[(5, 6)]));
    let out = bevel(&m, &[4], false);
    let up = |v| raised(&out, v)[0];
    let key = |a, b| topology::edge_key(up(a), up(b));
    let want = set(&[(5, 6), (6, 10), key(5, 6), key(6, 10)]);
    assert_eq!(out.attributes.edge_sets["Set"], want);
    // Our own marks aren't selection sets, and stay as they were.
    assert_eq!(out.attributes.edge_sets["#hardedge"], set(&[(5, 6)]));
}

/// EXS-33 and EXS-34, on the edge squares 4 and 5 share.
#[test]
fn the_edge_between_two_bevelled_polygons() {
    let mut m = grid();
    let edges = set(&[(6, 10)]);
    m.attributes.edge_sets.insert("Set".into(), edges.clone());
    let apart = bevel(&m, &[4, 5], false);
    let got = &apart.attributes.edge_sets["Set"];
    assert_eq!(got.len(), 3);
    assert!(got.is_superset(&edges));
    for &(a, b) in got.difference(&edges) {
        assert!(a >= 16 && b >= 16);
        let level = apart.vertices[a as usize].z == apart.vertices[b as usize].z;
        assert!(level, "an upright edge joined");
    }
    let together = bevel(&m, &[4, 5], true);
    assert!(together.attributes.edge_sets["Set"].is_empty());
}

/// Bevelled polygons, the edge in the set, and the base point whose upright
/// edge joins it.
type UprightCase = (&'static [u32], (u32, u32), Option<u32>);

/// EXS-35, EXS-36: which old edge an upright edge takes its sets from.
#[test]
fn an_upright_edge_joins_the_sets_of_the_first_edge_outside() {
    let cases: [UprightCase; 6] = [
        // Two outside edges at point 5. Square 0 is 0, 1, 5, 4, so from its
        // closing edge 4-0 on, 1-5 comes before 5-4.
        (&[4], (1, 5), Some(5)),
        (&[4], (4, 5), None),
        // The outline is never the source.
        (&[4], (5, 6), None),
        // One outside edge at point 5, and one at point 9.
        (&[3, 4], (1, 5), Some(5)),
        (&[3, 4], (9, 13), Some(9)),
        // The shared edge isn't either.
        (&[3, 4], (5, 9), None),
    ];
    for (faces, edge, joins) in cases {
        let mut m = grid();
        m.attributes.edge_sets.insert("Set".into(), set(&[edge]));
        let out = bevel(&m, faces, true);
        let uprights: Vec<_> = out.attributes.edge_sets["Set"]
            .iter()
            .filter(|&&(a, b)| (a < 16) != (b < 16))
            .copied()
            .collect();
        let want: Vec<_> = joins.map(|v| (v, raised(&out, v)[0])).into_iter().collect();
        assert_eq!(uprights, want, "{faces:?} {edge:?}");
        let apart = bevel(&m, faces, false);
        let sets = &apart.attributes.edge_sets["Set"];
        assert!(sets.iter().all(|&(a, b)| (a < 16) == (b < 16)));
    }
}

/// Smart Inset is built on Bevel, but was not measured: as before, what it
/// adds joins nothing.
#[test]
fn smart_inset_adds_nothing_to_the_sets() {
    let mut m = grid();
    let a = &mut m.attributes;
    a.vertex_sets.insert("Points".into(), set(&[5]));
    a.polygon_sets.insert("Polygons".into(), set(&[4]));
    let params = SmartInsetParameters {
        offset: 0.1,
        group: true,
        ..Default::default()
    };
    let out = smart_inset_geometry(&m, &[4], &params).unwrap().mesh;
    assert!(out.faces.len() > m.faces.len());
    assert_eq!(out.attributes.vertex_sets, m.attributes.vertex_sets);
    assert_eq!(out.attributes.polygon_sets, m.attributes.polygon_sets);
}
