//! The animation and rig that go with items cut out of a scene: Copy of
//! items (commands/clipboard/item_clipboard.rs), Item and Assembly presets.
//! Loading them is animation.rs.
//!
//! What is whole without the rest of the scene comes along: the items' keys,
//! locked and user channels and actors, and every rig piece whose ends are
//! all among the items or other pieces that come. A piece that reaches an
//! item left behind stays behind too (CLP-Q1468).
use super::PresetSource;
use crate::Scene;
use crate::animation::ChannelKey;
use crate::rig::{Piece, Rig, UNBOUND_MODIFIER_ITEM};
use crate::rigging::rig_carry;
use crate::scene_items::new_ids::NewIds;
use crate::transform_channel::CHANNELS;
use std::collections::{BTreeMap, BTreeSet};

/// Gives `cut`, built from some of `source`'s items, their animation and
/// rig. Returns how many rig pieces on them stayed behind.
pub(super) fn add(cut: &mut Scene, source: &Scene, kind: PresetSource) -> usize {
    let from = &source.animation;
    let items: BTreeSet<u64> = cut.items.iter().map(|i| i.id).collect();
    let (pieces, left) = whole_pieces(&from.rig, &items);
    let stays: BTreeMap<u64, u64> = items.iter().chain(&pieces).map(|&id| (id, id)).collect();
    // The ids don't change here; `whole_scene` empties the links out of it.
    let ids = NewIds {
        map: &stays,
        whole_scene: true,
    };
    let placed = placed_anew(cut, source, kind);
    let gone = |k: &ChannelKey| placed.contains(&k.item) && is_transform(&k.channel);
    let to = &mut cut.animation;
    for p in from.rig.pieces.iter().filter(|p| pieces.contains(&p.id)) {
        to.rig.pieces.push(cut_piece(p, &ids));
    }
    rig_carry::carry(&mut to.rig, &from.rig, &ids);
    let user = from.rig.user.iter().filter(|u| items.contains(&u.item));
    to.rig.user = user.cloned().collect();
    let locked = from.locked.iter().filter(|k| stays.contains_key(&k.item));
    to.locked = locked.cloned().collect();
    let keyed = from.channels.iter();
    to.channels = keyed
        .filter(|(k, _)| stays.contains_key(&k.item) && !gone(k))
        .map(|(k, c)| (k.clone(), c.clone()))
        .collect();
    // Copies of actors take ids of their own, clear of the pieces'.
    let last = stays.keys().last().copied().unwrap_or(0);
    let mut next = cut.next_id.max(last + 1);
    cut.next_id = next;
    cut.carry_actors(&mut next, source, &stays);
    cut.animation.actors.leave_out(gone);
    if !cut.animation.channels.is_empty() {
        // A scene with no keys of its own plays them as they were made.
        cut.time = source.time;
        cut.animation.settings = from.settings.clone();
    }
    left
}

/// The items whose transform keys no longer say where they are: those taken
/// out from under a parent that moves them, and the meshes of an Item
/// preset, which keep no transform (PB-44).
fn placed_anew(cut: &Scene, source: &Scene, kind: PresetSource) -> BTreeSet<u64> {
    let moved = |id: u64| {
        let parent = source.item(id).and_then(|i| i.parent);
        parent.is_some_and(|p| source.world_matrix(p) != Ok(glam::DMat4::IDENTITY))
    };
    let tops = cut.items.iter().filter(|i| i.parent.is_none());
    tops.filter(|i| (kind == PresetSource::Items && super::is_mesh(i)) || moved(i.id))
        .map(|i| i.id)
        .collect()
}

fn is_transform(channel: &str) -> bool {
    CHANNELS.iter().any(|c| c.eq_ignore_ascii_case(channel))
}

/// The pieces on `items` with everything they read, and how many others on
/// them reach something left behind.
fn whole_pieces(rig: &Rig, items: &BTreeSet<u64>) -> (BTreeSet<u64>, usize) {
    let mut broken = BTreeSet::new();
    loop {
        let coming = reached(rig, items, &broken);
        let has = |id: u64| items.contains(&id) || coming.contains(&id);
        let out = coming.iter().filter(|&&id| {
            let piece = rig.piece(id);
            piece.is_some_and(|p| !ends(p).into_iter().all(has))
        });
        let out: Vec<u64> = out.copied().collect();
        if out.is_empty() {
            let on_items = |id: &&u64| rig.piece(**id).is_some_and(|p| items.contains(&p.item));
            let left = broken.iter().filter(on_items).count();
            return (coming, left);
        }
        broken.extend(out);
    }
}

/// The pieces that act on `items`, or on a piece that does, and the
/// modifiers feeding them, without those in `broken`.
fn reached(rig: &Rig, items: &BTreeSet<u64>, broken: &BTreeSet<u64>) -> BTreeSet<u64> {
    let mut coming: BTreeSet<u64> = BTreeSet::new();
    loop {
        let before = coming.len();
        for p in rig.pieces.iter().filter(|p| !broken.contains(&p.id)) {
            if items.contains(&p.item) || coming.contains(&p.item) {
                coming.insert(p.id);
            }
        }
        coming = super::animation::with_inputs(rig, coming);
        coming.retain(|id| !broken.contains(id));
        if coming.len() == before {
            return coming;
        }
    }
}

/// Everything `piece` reads, by id. Not what it acts on: a modifier taken
/// for its output alone leaves that behind, as it does when it is loaded.
fn ends(piece: &Piece) -> Vec<u64> {
    let named = ["mid", "end"].iter().filter_map(|n| piece.names.get(*n));
    let named = named.filter_map(|id| id.parse().ok());
    let inputs = crate::rig::modifier_inputs(piece).into_iter();
    let wired = inputs.map(|(_, k)| k.item);
    let links = piece.targets.iter().chain(piece.refs.values()).copied();
    // 0 is a link to nothing.
    links
        .chain(named)
        .chain(wired)
        .filter(|&id| id != 0)
        .collect()
}

/// `piece` as it goes along: free of what it acts on when that stays, and
/// no longer part of an Auto Rig whose root stays. That rig would take the
/// pasted piece for one of its own, and delete it.
fn cut_piece(piece: &Piece, ids: &NewIds) -> Piece {
    let mut copy = piece.clone();
    if ids.get(copy.item).is_none() {
        copy.names.remove("driven");
        copy.item = UNBOUND_MODIFIER_ITEM;
    }
    let root = copy.names.get("acs3").and_then(|t| t.rsplit_once(':'));
    let root = root.and_then(|(_, id)| id.parse().ok());
    if root.is_some_and(|id| ids.get(id).is_none()) {
        copy.names.remove("acs3");
    }
    rig_carry::piece_names(&mut copy, ids);
    copy
}
