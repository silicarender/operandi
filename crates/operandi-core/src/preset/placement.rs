//! Where a mesh preset or imported file lands (preset browser gaps
//! PG-04, PG-06). PG-03 (no item transform kept) is PB-44, in
//! `PresetSource::build`.
use crate::Scene;
use crate::animation::Animation;
use glam::DVec3;
use std::collections::BTreeSet;

/// The world-space box of every mesh point in `scene`, if it has any.
pub fn mesh_bounds(scene: &Scene) -> Option<(DVec3, DVec3)> {
    let mut bounds: Option<(DVec3, DVec3)> = None;
    for item in scene.items.iter().filter(|i| i.is_mesh()) {
        let Ok(world) = scene.world_matrix(item.id) else {
            continue;
        };
        for &p in &item.mesh.vertices {
            let w = world.transform_point3(p);
            bounds = Some(match bounds {
                Some((lo, hi)) => (lo.min(w), hi.max(w)),
                None => (w, w),
            });
        }
    }
    bounds
}

/// Move `scene`'s top-level items so its meshes' box has the middle of its
/// bottom (centred on X and Z, lowest Y) at `point`: PG-06's Shift-drop
/// onto a surface, and PG-04's Centre on Ground with `point` at the
/// origin. Returns whether anything moved (a scene with no mesh points
/// stays as it is).
pub fn rest_on(scene: &mut Scene, point: DVec3) -> bool {
    let Some((lo, hi)) = mesh_bounds(scene) else {
        return false;
    };
    let base = DVec3::new((lo.x + hi.x) / 2., lo.y, (lo.z + hi.z) / 2.);
    let offset = point - base;
    if offset == DVec3::ZERO {
        return false;
    }
    let mut moved = BTreeSet::new();
    for item in scene.items.iter_mut().filter(|i| i.parent.is_none()) {
        item.transform.translation += offset;
        moved.insert(item.id);
    }
    shift_keys(&mut scene.animation, &moved, offset);
    true
}

/// Moves the position keys of `items` by `offset`, so an animated item
/// plays from where it was put instead of jumping back. Keys an actor plays
/// stay as they are: its actions and layers hold them.
fn shift_keys(animation: &mut Animation, items: &BTreeSet<u64>, offset: DVec3) {
    let actors = &animation.actors.list;
    for (key, channel) in &mut animation.channels {
        let axis = ["pos.X", "pos.Y", "pos.Z"]
            .iter()
            .position(|c| *c == key.channel);
        let Some(axis) = axis.filter(|_| items.contains(&key.item)) else {
            continue;
        };
        if actors.iter().any(|a| a.has(key)) {
            continue;
        }
        channel.rest += offset[axis];
        channel.curve.shift_values(offset[axis]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube_scene() -> Scene {
        let mut scene = Scene::default();
        scene.new_mesh().unwrap();
        let item = scene.items.last_mut().unwrap();
        item.mesh = crate::primitive::cube_geometry(DVec3::ZERO, DVec3::ONE)
            .unwrap()
            .into();
        item.transform.translation = DVec3::new(2., 0., 0.);
        item.transform.rotation = DVec3::new(0., 0.5, 0.);
        scene
    }

    /// PG-04: at the origin, the cube sits at the origin; resting it puts its
    /// bottom centre on the given point.
    #[test]
    fn clear_and_rest_on_a_point() {
        let mut s = cube_scene();
        s.items[0].transform = Default::default();
        let (lo, hi) = mesh_bounds(&s).unwrap();
        assert!((lo + hi).length() < 1e-9, "{lo} {hi}");
        assert!(rest_on(&mut s, DVec3::ZERO));
        let (lo, hi) = mesh_bounds(&s).unwrap();
        assert!(lo.y.abs() < 1e-9 && (lo.x + hi.x).abs() < 1e-9 && (lo.z + hi.z).abs() < 1e-9);
        assert!(rest_on(&mut s, DVec3::new(0., 3., 1.)));
        let (lo, _) = mesh_bounds(&s).unwrap();
        assert!((lo.y - 3.).abs() < 1e-9);
        assert!(!rest_on(&mut Scene::default(), DVec3::ONE));
    }

    /// An animated item plays from where it was put.
    #[test]
    fn resting_moves_the_position_keys_too() {
        let mut s = cube_scene();
        let item = s.items[0].id;
        let mut curve = crate::anim_curve::Curve::default();
        curve.set(crate::time_tick::Tick::from_seconds(0.), 1.);
        curve.set(crate::time_tick::Tick::from_seconds(1.), 2.);
        let channel = crate::animation::AnimChannel { curve, rest: 1. };
        let key = crate::animation::ChannelKey::new(item, "pos.Y");
        s.animation.channels.insert(key.clone(), channel);
        let before = s.items[0].transform.translation.y;
        rest_on(&mut s, DVec3::new(0., 3., 0.));
        let by = s.items[0].transform.translation.y - before;
        let keys = &s.animation.channels[&key].curve.keys;
        assert_eq!((keys[0].value, keys[1].value), (1. + by, 2. + by));
    }
}
