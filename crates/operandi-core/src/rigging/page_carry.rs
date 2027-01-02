//! The Schematic layout of a scene that joins another (File > Import, Make
//! Local): its pages with their notes and elbows, groups and nodegraph
//! ports, under ids of their own here, naming the items and rig pieces that
//! arrived with them (#3348). A copy of some items has no pages: cut out of
//! a scene, it leaves them there.
use super::schematic_elbows::{parse_wire_key, wire_key};
use super::{graph_ports, schematic_pages::Workspace};
use crate::Scene;
use crate::rig::Rig;
use std::collections::BTreeMap;

/// The ids the layout's parts got, by the id they had.
struct Ids<'a> {
    /// Items and rig pieces.
    nodes: &'a BTreeMap<u64, u64>,
    pages: BTreeMap<u64, u64>,
    notes: BTreeMap<u64, u64>,
    groups: BTreeMap<u64, u64>,
    ports: BTreeMap<u64, u64>,
}

/// Brings `from`'s layout into `scene`. `nodes` says which id each arriving
/// item and rig piece got, `next` is the next free one.
pub(crate) fn carry(scene: &mut Scene, next: &mut u64, from: &Rig, nodes: &BTreeMap<u64, u64>) {
    let mut fresh = |ids: &mut dyn Iterator<Item = u64>| -> BTreeMap<u64, u64> {
        ids.map(|old| {
            let id = (*next).max(scene.next_id);
            *next = id + 1;
            scene.next_id = *next;
            (old, id)
        })
        .collect()
    };
    let ids = Ids {
        nodes,
        pages: fresh(&mut from.workspaces.iter().map(|w| w.id)),
        notes: fresh(&mut from.workspaces.iter().flat_map(|w| &w.notes).map(|n| n.id)),
        groups: fresh(&mut from.graph_groups.iter().map(|g| g.id)),
        ports: fresh(&mut from.graph_ports.iter().map(|p| p.id)),
    };
    let rig = &mut scene.animation.rig;
    for page in &from.workspaces {
        let mut copy = page.clone();
        copy.name = free_name(&page.name, |n| rig.workspaces.iter().any(|w| w.name == n));
        ids.page(&mut copy);
        rig.workspaces.push(copy);
    }
    for group in &from.graph_groups {
        let mut copy = group.clone();
        copy.id = ids.groups[&group.id];
        copy.parent = group.parent.and_then(|p| ids.groups.get(&p).copied());
        ids.keys(&mut copy.members);
        copy.closed = of(&ids.pages, &group.closed);
        for port in &mut copy.ports {
            port.source = port.source.as_ref().and_then(|s| ids.end(s));
            ids.ends(&mut port.feeds);
            ids.ends(&mut port.targets);
        }
        rig.graph_groups.push(copy);
    }
    for port in &from.graph_ports {
        let mut copy = port.clone();
        copy.id = ids.ports[&port.id];
        copy.name = free_name(&port.name, |n| rig.graph_ports.iter().any(|p| p.name == n));
        // A port whose source is gone is unbound (NG-69).
        match ids.key(&port.node) {
            Some(node) => copy.node = node,
            None => (copy.node, copy.channel) = Default::default(),
        }
        for instance in &mut copy.instances {
            // An instance keeps its place in the list: wires name it by it.
            instance.workspace = ids.pages.get(&instance.workspace).copied().unwrap_or(0);
            ids.ends(&mut instance.feeds);
        }
        rig.graph_ports.push(copy);
    }
}

/// `name`, or the first of `name (2)`, `name (3)`... not `taken`.
fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let numbered = (2..).map(|n| format!("{name} ({n})"));
    let mut names = std::iter::once(name.to_owned()).chain(numbered);
    names.find(|n| !taken(n)).expect("an unused number")
}

fn of(ids: &BTreeMap<u64, u64>, old: &[u64]) -> Vec<u64> {
    old.iter().filter_map(|id| ids.get(id).copied()).collect()
}

impl Ids<'_> {
    fn page(&self, page: &mut Workspace) {
        page.id = self.pages[&page.id];
        page.nodes
            .retain_mut(|p| relink(&mut p.key, |k| self.key(k)));
        for note in &mut page.notes {
            note.id = self.notes[&note.id];
        }
        page.elbows
            .retain_mut(|e| relink(&mut e.wire, |w| self.wire(w)));
    }

    /// A node's key with its new id; `None` when that didn't arrive.
    fn key(&self, key: &str) -> Option<String> {
        let (kind, rest) = key.split_once(':')?;
        let ids = match kind {
            // `op` is a step of an item's Mesh Stack, `op:<item>:<step>`.
            "item" | "piece" | "driver" | "op" => self.nodes,
            "note" => &self.notes,
            "group" => &self.groups,
            "ngport" => &self.ports,
            _ => return None,
        };
        // What follows the id stays: a driver's slot, an instance's number.
        let digits = rest.find(|c: char| !c.is_ascii_digit());
        let (id, tail) = rest.split_at(digits.unwrap_or(rest.len()));
        let id = ids.get(&id.parse().ok()?)?;
        Some(format!("{kind}:{id}{tail}"))
    }

    /// An end, `node|channel`.
    fn end(&self, end: &str) -> Option<String> {
        let (node, channel) = end.split_once('|')?;
        Some(graph_ports::feed(&self.key(node)?, channel))
    }

    /// A wire's name. A closed group's port may be named after the end it
    /// carries, which is an end itself.
    fn wire(&self, wire: &str) -> Option<String> {
        let (from, from_port, to, to_port) = parse_wire_key(wire)?;
        let port = |p: &str| match p.contains('|') {
            true => self.end(p),
            false => Some(p.to_owned()),
        };
        let (from_port, to_port) = (port(from_port)?, port(to_port)?);
        Some(wire_key(
            &self.key(from)?,
            &from_port,
            &self.key(to)?,
            &to_port,
        ))
    }

    fn keys(&self, list: &mut Vec<String>) {
        list.retain_mut(|k| relink(k, |k| self.key(k)));
    }

    fn ends(&self, list: &mut Vec<String>) {
        list.retain_mut(|e| relink(e, |e| self.end(e)));
    }
}

/// Renames `text`; false when what it names didn't arrive.
fn relink(text: &mut String, new: impl Fn(&str) -> Option<String>) -> bool {
    match new(text) {
        Some(new) => {
            *text = new;
            true
        }
        None => false,
    }
}
