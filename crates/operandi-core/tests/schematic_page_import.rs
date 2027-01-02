//! #3348: a scene that joins another one (File > Import, Make Local) brings
//! its Schematic pages, notes, wire elbows, groups and nodegraph ports.
use operandi_core::rig::Rig;
use operandi_core::*;

fn ok(e: &mut Editor, text: &str) {
    if let Err(err) = command_line::run_line(e, text).expect("headless") {
        panic!("{text}: {err}");
    }
}

/// Two items on page Main, a's pos.X driving b's pos.Y.
struct Parts {
    a: u64,
    b: u64,
    link: u64,
    page: u64,
}

fn parts(e: &mut Editor) -> Parts {
    e.scene.new_mesh().unwrap();
    let a = e.scene.items.last().unwrap().id;
    e.scene.new_mesh().unwrap();
    let b = e.scene.items.last().unwrap().id;
    ok(
        e,
        &format!("operandi.rig.linkAdd driven:{b}:pos.Y driver:{a}:pos.X mode:relationship"),
    );
    let link = e.scene.animation.rig.pieces.last().unwrap().id;
    ok(
        e,
        &format!(
            "operandi.rig.workspaceAdd name:Main place:{{item:{a}@1/2,item:{b}@400/0,piece:{link}@200/0}}"
        ),
    );
    let page = e.scene.animation.rig.workspaces.last().unwrap().id;
    Parts { a, b, link, page }
}

/// [`parts`] with a note, an elbow, a closed group and a nodegraph port.
fn laid_out() -> (Editor, Parts) {
    let mut e = Editor::default();
    let p = parts(&mut e);
    let Parts { a, b, link, page } = p;
    for text in [
        format!("operandi.graph.noteAdd workspace:{page} at:10/20 text:Hips"),
        format!(
            "operandi.graph.wireElbows workspace:{page} wire:{{item:{a}|pos.X>piece:{link}|driver}} points:{{10/20,30/40}}"
        ),
        format!("operandi.graph.group nodes:item:{b},piece:{link} name:Arm"),
        format!(
            "operandi.graph.ngPortAdd workspace:{page} node:item:{a} channel:pos.X name:Height scope:global at:200/40"
        ),
    ] {
        ok(&mut e, &text);
    }
    let group = e.scene.animation.rig.graph_groups[0].id;
    let rig = &e.scene.animation.rig;
    if !rig.graph_groups[0].closed.contains(&page) {
        ok(
            &mut e,
            &format!("operandi.graph.groupOpen group:{group} workspace:{page} open:false"),
        );
    }
    (e, p)
}

fn import(e: &mut Editor, from: &Editor) {
    let scene = persistence::decode(&persistence::encode(&from.scene).unwrap()).unwrap();
    let scene = Box::new(scene);
    e.dispatch(Command::ImportScene { scene }).unwrap();
}

/// Every id a layout names must be an item, piece or layout part of `e`.
fn whole(e: &Editor, rig: &Rig) {
    let saved = persistence::encode(&e.scene).unwrap();
    let again = persistence::decode(&saved).unwrap();
    assert_eq!(&again.animation.rig, rig, "saved and reopened");
}

#[test]
fn an_import_brings_the_layout_under_its_own_ids() {
    let (from, old) = laid_out();
    // Same names here, and other ids: two items, a link and a page.
    let mut e = Editor::default();
    let here = parts(&mut e);
    let before = e.scene.animation.rig.clone();
    import(&mut e, &from);

    let rig = e.scene.animation.rig.clone();
    assert_eq!(rig.workspaces[0], before.workspaces[0], "ours stays");
    let source = &from.scene.animation.rig;
    let new = |i: usize| e.scene.items[e.scene.items.len() - i].id;
    let (a, b) = (new(2), new(1));
    let link = rig.pieces.last().unwrap().id;
    assert!(a != here.a && a != old.a && link != here.link);

    let page = &rig.workspaces[1];
    assert_eq!(page.name, "Main (2)");
    assert_ne!(page.id, rig.workspaces[0].id);
    let keys = |w: &rigging::schematic_pages::Workspace| -> Vec<(String, f32, f32)> {
        w.nodes.iter().map(|n| (n.key.clone(), n.x, n.y)).collect()
    };
    let arrived = |key: &str| {
        let swap = [
            (format!("item:{}", old.a), format!("item:{a}")),
            (format!("item:{}", old.b), format!("item:{b}")),
            (format!("piece:{}", old.link), format!("piece:{link}")),
        ];
        swap.into_iter().find(|(o, _)| o == key).map(|(_, n)| n)
    };
    for (key, x, y) in keys(&source.workspaces[0]) {
        if let Some(key) = arrived(&key) {
            assert!(keys(page).contains(&(key, x, y)));
        }
    }
    assert_eq!(page.nodes.len(), source.workspaces[0].nodes.len());

    assert_eq!(page.notes.len(), 1);
    assert_eq!(page.notes[0].text, "Hips");
    let wire = format!("item:{a}|pos.X>piece:{link}|driver");
    assert_eq!(
        rigging::schematic_elbows::elbows(&e.scene, page.id, &wire),
        &[[10., 20.], [30., 40.]]
    );
    let group = &rig.graph_groups[0];
    assert_eq!(group.name, "Arm");
    assert_eq!(group.closed, [page.id]);
    let mut members = group.members.clone();
    members.sort();
    assert_eq!(members, [format!("item:{b}"), format!("piece:{link}")]);
    let port = &rig.graph_ports[0];
    assert_eq!(
        (port.name.as_str(), port.node.clone()),
        ("Height", format!("item:{a}"))
    );
    assert_eq!(port.instances[0].workspace, page.id);
    whole(&e, &rig);
}

#[test]
fn importing_twice_keeps_two_layouts_and_undo_takes_one_away() {
    let (from, _) = laid_out();
    let mut e = Editor::default();
    import(&mut e, &from);
    let once = e.scene.animation.rig.clone();
    import(&mut e, &from);
    let rig = e.scene.animation.rig.clone();
    let names: Vec<_> = rig.workspaces.iter().map(|w| w.name.as_str()).collect();
    assert_eq!(names, ["Main", "Main (2)"]);
    assert_eq!(rig.graph_ports[1].name, "Height (2)");
    assert_ne!(rig.graph_groups[0].id, rig.graph_groups[1].id);
    assert_ne!(rig.workspaces[0].notes[0].id, rig.workspaces[1].notes[0].id);
    whole(&e, &rig);
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene.animation.rig, once);
    e.dispatch(Command::Redo).unwrap();
    assert_eq!(e.scene.animation.rig, rig);
}
