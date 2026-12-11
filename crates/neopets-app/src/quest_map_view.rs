//! The editor's Quest map page (docs/EDITOR-ROADMAP.md part 86; this build's own, not the game's): File > Quest map
//! shows the quest map (quest_map.rs) of the campaign the world being edited is in (else of that world and the user's
//! worlds its ways lead to) over the editor, its picture fitted to the page. A click on a node picks its piece: an
//! event, talk or mode in its world; a step or a quest its quest line, in the quest's home world; a world or a hook of
//! the game's script goes to that world. A piece of another world opens that world first (the hero goes there, the
//! editor opens there and picks it).
//!
//! The page is read-only: what a node stands for is changed where it is (the Inspector, or part 67's operations), which
//! is what writes the file; Refresh makes the map again. The game's scripts are read on threads of their own the first
//! time (`script_info::read_soon`), the map made again once they are.

use super::ui::{font, Hit, Pane, BUTTON, BUTTON_HOVER, DIM, EDGE, TAB, TEXT, TOOLBAR_H};
use super::*;
use bevy::window::PrimaryWindow;
use neopets_sim::quest_map::{self as qm, Kind};
use serde_json::{json, Value as J};

/// What the page shows and is asked to do (a field of `Editor`, kept when another world is opened).
#[derive(Default)]
pub(crate) struct Page {
    pub(crate) open: bool,
    dirty: bool,
    /// Time to the next look for game scripts still being read.
    clock: f32,
    shown: Option<Shown>,
    error: Option<String>,
    /// A piece a click asked for in another world: picked once the editor is open there.
    pick: Option<(u32, u32)>,
    /// A script's click (`graph click NODE`).
    aim: Option<String>,
    note: String,
}

/// A map made for the page: the world it was made for, its scope, the picture's size, where each node is in it, the
/// nodes, how many problems (and errors), the picture's pixels until they are an image, and the image.
struct Shown {
    pack: u32,
    graph: String,
    size: [u32; 2],
    boxes: Vec<(String, [f32; 4])>,
    nodes: Vec<qm::Node>,
    problems: usize,
    errors: usize,
    waiting: bool,
    rgba: Option<Vec<u8>>,
    handle: Option<Handle<Image>>,
}

/// File > Quest map, or a script's `graph open`.
pub(crate) fn open(ed: &mut Editor) {
    ed.quest_map.open = true;
    ed.quest_map.dirty = true;
    ed.say("The quest map of this world's campaign: click a piece, step or world to go to it");
}

pub(crate) fn close(ed: &mut Editor) {
    ed.quest_map.open = false;
}

/// A script's `graph click NODE`: the node clicked where it is on the page (at the next frame).
pub(crate) fn aim(ed: &mut Editor, node: &str) {
    ed.quest_map.aim = Some(node.to_string());
}

/// A script's `graph shown`: `{open, world (the map's), editing (the world open), picked (the piece picked), graph, size,
/// nodes, problems, errors, waiting, error, note}`.
pub(crate) fn shown_json(ed: &Editor) -> J {
    let p = &ed.quest_map;
    let picked = match ed.selected {
        Some(Sel::Piece(id)) => json!(id),
        _ => J::Null,
    };
    match &p.shown {
        Some(s) => json!({"open": p.open, "world": s.pack, "editing": ed.pack, "picked": picked, "graph": s.graph, "size": s.size, "nodes": s.nodes.len(), "problems": s.problems, "errors": s.errors, "waiting": s.waiting, "error": p.error, "note": p.note}),
        None => json!({"open": p.open, "world": ed.pack, "editing": ed.pack, "picked": picked, "error": p.error, "note": p.note}),
    }
}

/// The map made again for world `pack`.
fn remake(p: &mut Page, pack: u32) {
    p.dirty = false;
    let scope = crate::quest_map::editor_scope(pack);
    let ask = crate::quest_map::Ask { scope: scope.clone(), quest: None, flag: None, solve: false, game: crate::quest_map::Game::Soon };
    match crate::quest_map::make(&ask) {
        Ok(m) => {
            let (c, lay) = crate::quest_map::picture(&m);
            p.error = None;
            p.shown = Some(Shown {
                pack,
                graph: crate::quest_map::scope_text(&scope),
                size: [c.w, c.h],
                boxes: lay.boxes,
                problems: m.map.problems.len(),
                errors: m.map.problems.iter().filter(|x| x.error).count(),
                nodes: m.map.nodes,
                waiting: m.waiting,
                rgba: Some(c.px),
                handle: p.shown.as_mut().and_then(|s| s.handle.take()),
            });
        }
        Err((e, fix)) => {
            p.error = Some(format!("{e} ({fix})"));
            p.shown = None;
        }
    }
}

/// What a click on node `id` does: the piece picked in its world (the world opened first when it isn't this one), or
/// the world gone to; what it did in words.
fn act(ed: &mut Editor, play: &mut crate::play::Play, id: &str) -> J {
    let Some(s) = ed.quest_map.shown.as_ref() else { return json!({"error": "no map shown"}) };
    let Some(n) = s.nodes.iter().find(|n| n.id == id).cloned() else { return json!({"error": format!("no node {id} on the map"), "fix": "graph (the JSON lines) lists the nodes"}) };
    // The piece and the world it is in.
    let target = match n.kind {
        Kind::Event | Kind::Talk | Kind::Mode => n.world.zip(n.piece),
        Kind::Quest => n.world.zip(n.piece),
        Kind::Step => {
            let quest = id.strip_prefix("step:").and_then(|r| r.rsplit_once(':')).map(|(q, _)| qm::quest_id(q));
            quest.and_then(|q| s.nodes.iter().find(|x| x.id == q)).and_then(|q| q.world.zip(q.piece))
        }
        _ => None,
    };
    let said = match (n.kind, target) {
        (_, Some((w, piece))) if w == ed.pack => {
            ed.pick_only(Sel::Piece(piece));
            ed.quest_map.open = false;
            format!("Picked {} (File > Quest map shows the map again)", n.label)
        }
        (_, Some((w, piece))) => {
            ed.quest_map.pick = Some((w, piece));
            ed.quest_map.open = false;
            open_world(ed, play, w);
            format!("Going to world {w} for {}", n.label)
        }
        (Kind::World | Kind::Game, None) => match n.world {
            Some(w) if w != ed.pack => {
                ed.quest_map.open = false;
                open_world(ed, play, w);
                format!("Going to world {w}{}", if n.kind == Kind::Game { format!(" ({}: {})", n.label, n.detail.join(" ")) } else { String::new() })
            }
            _ => format!("{}: {}", n.label, n.detail.join("; ")),
        },
        _ => format!("{}{}", n.label, n.meaning.as_ref().map_or(String::new(), |m| format!(": {m}"))),
    };
    ed.say(said.clone());
    ed.quest_map.note = said.clone();
    json!({"node": id, "kind": n.kind.word(), "world": target.map(|t| t.0).or(n.world), "id": target.map(|t| t.1), "said": said})
}

// --- The page -----------------------------------------------------------------------------------------------------------

#[derive(Component)]
pub(crate) struct MapRoot;

/// The page's buttons.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) enum MHit {
    Refresh,
    Close,
}

/// The page's words that change.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum MTxt {
    Title,
    Note,
}

/// The room the picture is fitted into, and the picture.
#[derive(Component)]
pub(crate) struct MapFrame;
#[derive(Component)]
pub(crate) struct MapPicture;

/// The Quest map page: shown while it is open in the open editor, its picture, its clicks (and a script's) and words;
/// and a piece a click asked for in another world, picked once the editor is open there.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn quest_map_page(
    mut commands: Commands,
    time: Res<Time<bevy::time::Real>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<MapRoot>>,
    frames: Query<&ComputedNode, With<MapFrame>>,
    mut pics: Query<(&mut ImageNode, &mut Node, &ComputedNode, &UiGlobalTransform), With<MapPicture>>,
    mut hits: Query<(&MHit, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, &mut BackgroundColor)>,
    mut texts: Query<(&MTxt, &mut Text, &mut TextColor)>,
) {
    let despawn = |commands: &mut Commands| {
        for e in &roots {
            commands.entity(e).despawn();
        }
    };
    let Some(mut state) = play else { return };
    let play = &mut state.play;
    if !ed.open || ed.played.is_some() {
        despawn(&mut commands);
        return;
    }
    // A piece of this world a click asked for from another's map.
    if let Some((w, id)) = ed.quest_map.pick {
        if w == ed.pack {
            ed.quest_map.pick = None;
            ed.pick_only(Sel::Piece(id));
            ed.say(format!("Picked piece {id} from the quest map (File > Quest map shows it again)"));
        }
    }
    if !ed.quest_map.open {
        despawn(&mut commands);
        ed.quest_map.aim = None;
        return;
    }
    // The map made again when asked, for another world, or while a game's script is still being read.
    ed.quest_map.clock -= time.delta_secs();
    let stale = ed.quest_map.shown.as_ref().is_none_or(|s| s.pack != ed.pack || (s.waiting && ed.quest_map.clock <= 0.0));
    if ed.quest_map.dirty || (stale && ed.quest_map.error.is_none()) {
        ed.quest_map.clock = 1.0;
        let pack = ed.pack;
        remake(&mut ed.quest_map, pack);
    }
    if roots.is_empty() {
        spawn(&mut commands);
        return;
    }
    // The picture into an image, and fitted to the page.
    if let Some(s) = ed.quest_map.shown.as_mut() {
        if let Some(px) = s.rgba.take() {
            let mut image = crate::rgba_image(s.size[0], s.size[1], px);
            image.sampler = bevy::image::ImageSampler::linear();
            match &s.handle {
                Some(h) => {
                    let _ = images.insert(h.id(), image);
                }
                None => s.handle = Some(images.add(image)),
            }
        }
    }
    let shown_size = ed.quest_map.shown.as_ref().map(|s| s.size);
    let handle = ed.quest_map.shown.as_ref().and_then(|s| s.handle.clone());
    if let (Some(frame), Some(size)) = (frames.iter().next(), shown_size) {
        let room = frame.size() * frame.inverse_scale_factor();
        let k = (room.x / size[0] as f32).min(room.y / size[1] as f32).min(1.25).max(0.05);
        for (mut img, mut node, ..) in &mut pics {
            if let Some(h) = &handle {
                if img.image != *h {
                    img.image = h.clone();
                }
            }
            let (w, h) = (px(size[0] as f32 * k), px(size[1] as f32 * k));
            if node.width != w || node.height != h {
                node.width = w;
                node.height = h;
            }
        }
    }
    // A script's click: the node's box found on the picture, and the cursor put on it.
    let window = windows.iter().next();
    let mut aimed = false;
    if let Some(target) = ed.quest_map.aim.take() {
        let spot = ed.quest_map.shown.as_ref().and_then(|s| s.boxes.iter().find(|(b, _)| *b == target).map(|(_, r)| ([(r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5], s.size)));
        match (spot, pics.iter().next(), window) {
            (Some((at, size)), Some((_, _, node, gt)), Some(w)) if node.size().x > 0.0 => {
                let centre = gt.affine().translation;
                let top_left = centre - node.size() * 0.5;
                let p = top_left + Vec2::new(at[0] / size[0] as f32, at[1] / size[1] as f32) * node.size();
                ed.test_cursor = Some(p / w.scale_factor() / Vec2::new(w.width(), w.height()).max(Vec2::ONE));
                aimed = true;
            }
            _ => println!("script: graph click {}", json!({"error": format!("no node {target} on the map shown"), "fix": "graph open, then graph (its JSON lines) for the nodes' ids"})),
        }
    }
    // What is under the mouse (or a script's cursor): a button, or a node of the picture.
    let mut under: Option<MHit> = None;
    let mut node_under: Option<String> = None;
    if let Some(w) = window {
        let cursor = match ed.test_cursor {
            Some(f) => Some(f * Vec2::new(w.width(), w.height())),
            None => w.cursor_position(),
        };
        if let Some(p) = cursor.map(|c| c * w.scale_factor()) {
            for (hit, node, t, seen, _) in &hits {
                if seen.get() && node.contains_point(*t, p) {
                    under = Some(*hit);
                }
            }
            if let (Some((_, _, node, gt)), Some(s)) = (pics.iter().next(), ed.quest_map.shown.as_ref()) {
                if node.size().x > 0.0 && node.contains_point(*gt, p) {
                    let top_left = gt.affine().translation - node.size() * 0.5;
                    let rel = (p - top_left) / node.size() * Vec2::new(s.size[0] as f32, s.size[1] as f32);
                    node_under = s.boxes.iter().find(|(_, r)| rel.x >= r[0] && rel.x <= r[2] && rel.y >= r[1] && rel.y <= r[3]).map(|(id, _)| id.clone());
                }
            }
        }
    }
    if mouse.just_pressed(MouseButton::Left) || aimed {
        match under {
            Some(MHit::Refresh) => {
                ed.quest_map.dirty = true;
                ed.quest_map.error = None;
            }
            Some(MHit::Close) => close(&mut ed),
            None => {
                if let Some(id) = node_under {
                    let a = act(&mut ed, play, &id);
                    if aimed {
                        println!("script: graph click {a}");
                    }
                } else if aimed {
                    println!("script: graph click {}", json!({"error": "the click found no node", "fix": "graph shown says what the page shows"}));
                }
            }
        }
    }
    for (hit, _, _, _, mut bg) in &mut hits {
        let c = if under == Some(*hit) { BUTTON_HOVER } else { BUTTON };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    let p = &ed.quest_map;
    for (t, mut text, mut colour) in &mut texts {
        let (words, c) = match *t {
            MTxt::Title => match (&p.shown, &p.error) {
                (_, Some(e)) => (format!("Quest map: {e}"), Color::srgb(1.0, 0.4, 0.35)),
                (Some(s), None) => (
                    format!("Quest map of {}{}: {} problem{} ({} error{})", if s.graph == "campaign" { "the campaign".to_string() } else { format!("worlds {}", s.graph) }, if s.waiting { " (reading the game's scripts...)" } else { "" }, s.problems, if s.problems == 1 { "" } else { "s" }, s.errors, if s.errors == 1 { "" } else { "s" }),
                    if s.errors > 0 { Color::srgb(1.0, 0.55, 0.45) } else { Color::WHITE },
                ),
                (None, None) => ("Quest map".to_string(), Color::WHITE),
            },
            MTxt::Note => (
                if p.note.is_empty() { "Click a piece, a step or a world to go to it. Read-only: change things in the Inspector or with --level-op, then Refresh.".to_string() } else { p.note.clone() },
                DIM,
            ),
        };
        if text.0 != words {
            text.0 = words;
        }
        if colour.0 != c {
            colour.0 = c;
        }
    }
}

/// A button of the page.
fn button(ui: &mut ChildSpawnerCommands, label: &str, hit: MHit) {
    ui.spawn((
        Node { padding: UiRect::axes(px(8), px(2)), margin: UiRect::left(px(6)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), align_items: AlignItems::Center, ..default() },
        BackgroundColor(BUTTON),
        BorderColor::all(EDGE),
        hit,
    ))
    .with_children(|b| {
        b.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
    });
}

fn spawn(commands: &mut Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(TOOLBAR_H + 6.0),
                left: px(6.0),
                right: px(6.0),
                bottom: px(6.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                padding: UiRect::all(px(6)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.09, 0.10, 0.12, 0.97)),
            BorderColor::all(EDGE),
            GlobalZIndex(5010),
            // Over the editor: its clicks are the page's.
            Hit::Pane(Pane::Status),
            EditorPanel,
            MapRoot,
        ))
        .with_children(|p| {
            p.spawn((Node { height: px(24), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::horizontal(px(4)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                h.spawn((Text::new(""), font(13.0), TextColor(Color::WHITE), TextLayout::no_wrap(), Node { flex_grow: 1.0, overflow: Overflow::clip(), ..default() }, MTxt::Title));
                button(h, "Refresh", MHit::Refresh);
                button(h, "Close", MHit::Close);
            });
            p.spawn((Node { flex_grow: 1.0, min_height: px(0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() }, MapFrame)).with_children(|f| {
                f.spawn((Node { width: px(10), height: px(10), flex_shrink: 0.0, ..default() }, ImageNode::default(), MapPicture));
            });
            p.spawn((Text::new(""), font(11.0), TextColor(DIM), Node { flex_shrink: 0.0, ..default() }, MTxt::Note));
        });
}
