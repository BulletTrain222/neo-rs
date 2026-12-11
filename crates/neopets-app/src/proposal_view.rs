//! A proposal over the world (docs/EDITOR-ROADMAP.md part 85; this build's own, not the game's): while the editor is
//! open on a world that has changes waiting as a proposal (proposal.rs, `WORLD.proposal.json`), it shows them over the
//! world and lists them in the Proposal panel at the scene's top left, each with Accept and Reject, and Accept all and
//! Reject all. New pieces are drawn see-through in green (a model's own shape when its drawing is made, part 44's
//! ghosts), changed ones outlined in orange where they would be (a moved one's old place faintly, with a line to the
//! new), removed ones in a red see-through box, crossed out. The proposal file is read again when it changes (or when
//! the live link says one came, part 70), and the picture made again when the level changes.
//!
//! What is accepted is written as one batch (proposal.rs's `accept`), which the editor reads back as one undo step; what
//! is rejected is dropped. Accepting a change takes the changes it needs along, rejecting one the changes that need it.

use super::ui::{by_hier, font, hier_w, Docked, Hit, Pane, BUTTON, BUTTON_HOVER, DIM, EDGE, TAB, TAB_H, TEXT, TOOLBAR_H};
use super::*;
use crate::proposal::{self as pp, Proposal, Which};
use bevy::window::PrimaryWindow;
use serde_json::{json, Value as J};
use std::collections::BTreeMap;

/// The changes listed at once.
const ROWS: usize = 8;
/// The colours of what is new, changed and removed.
const NEW: Color = Color::srgb(0.35, 1.0, 0.45);
const CHANGED: Color = Color::srgb(1.0, 0.62, 0.15);
const REMOVED: Color = Color::srgb(1.0, 0.25, 0.25);

/// What the editor shows of the proposal of the world it has open (a field of `Editor`, so it starts again when a world
/// is opened).
#[derive(Default)]
pub(crate) struct Shown {
    /// The world it was read for, and whether it has been.
    pack: u32,
    read: bool,
    /// The proposal file's time and length when read.
    stamp: Option<(std::time::SystemTime, u64)>,
    pub(crate) proposal: Option<Proposal>,
    /// Why its file can't be read.
    error: Option<String>,
    /// The level the picture was made on.
    base: Option<Edits>,
    /// The changes that can't go in on the level as it is now, and why.
    cant: BTreeMap<u32, String>,
    /// The pieces new, changed (as they are, and as they would be) and removed, with every change that can go in.
    pub(crate) new: BTreeMap<u32, Piece>,
    pub(crate) changed: BTreeMap<u32, (Piece, Piece)>,
    pub(crate) removed: BTreeMap<u32, Piece>,
    /// Counted up when the picture changes.
    pub(crate) serial: u64,
    /// Time to the next look at the file.
    clock: f32,
    /// The first change listed.
    top: usize,
    /// What the last Accept or Reject did.
    note: String,
    /// A script's click (`proposal click accept|reject N|all`): accept or not, and which.
    aim: Option<(bool, Which)>,
}

impl Shown {
    /// Whether there is a proposal to show.
    fn any(&self) -> bool {
        self.proposal.as_ref().is_some_and(|p| !p.changes.is_empty())
    }
}

/// The proposal file read again when it changed (or `force`), and the picture made again when it or the level changed.
pub(crate) fn refresh(ed: &mut Editor, force: bool) {
    let pack = ed.pack;
    let s = &mut ed.proposal;
    let force = force || !s.read || s.pack != pack;
    if s.pack != pack || !s.read {
        *s = Shown { pack, read: true, serial: s.serial + 1, ..default() };
    }
    let f = pp::file(pack);
    let stamp = std::fs::metadata(&f).ok().and_then(|m| Some((m.modified().ok()?, m.len())));
    if force || stamp != s.stamp {
        s.stamp = stamp;
        (s.proposal, s.error) = match pp::read(pack) {
            Ok(p) => (p, None),
            Err(e) => (None, Some(e)),
        };
        // What the last Accept or Reject did is said again by it (`act`), not under a proposal read afresh.
        s.note.clear();
        s.base = None;
        s.serial += 1;
    }
    if !s.any() {
        if s.base.is_some() || !s.new.is_empty() || !s.changed.is_empty() || !s.removed.is_empty() {
            (s.base, s.new, s.changed, s.removed, s.cant) = (None, default(), default(), default(), default());
            s.serial += 1;
        }
        return;
    }
    if s.base.as_ref() == Some(&ed.edits) {
        return;
    }
    remake(s, &ed.edits, pack);
    s.base = Some(ed.edits.clone());
    s.serial += 1;
}

/// The picture of the proposal over `edits`: each change's operations done in memory in turn (one that can't be done
/// on the level as it is now is left out and said), and the pieces new, changed and removed by them all.
fn remake(s: &mut Shown, edits: &Edits, pack: u32) {
    s.new.clear();
    s.changed.clear();
    s.removed.clear();
    s.cant.clear();
    let Some(p) = &s.proposal else { return };
    let mut cur = edits.clone();
    for c in &p.changes {
        let mut next = cur.clone();
        let mut why = None;
        for o in &c.ops {
            let done = crate::level_op::to_op(o).map_err(|(e, _)| e).and_then(|(_, op)| neopets_sim::level_ops::apply(&mut next, &op, pack).map(|_| ()).map_err(|f| f.error));
            if let Err(e) = done {
                why = Some(e);
                break;
            }
        }
        match why {
            Some(w) => {
                s.cant.insert(c.n, w);
            }
            None => cur = next,
        }
    }
    for (id, p) in &cur.pieces {
        match edits.pieces.get(id) {
            None => {
                s.new.insert(*id, p.clone());
            }
            Some(old) if old != p || edits.names.get(id) != cur.names.get(id) => {
                s.changed.insert(*id, (old.clone(), p.clone()));
            }
            _ => {}
        }
    }
    for (id, p) in &edits.pieces {
        if !cur.pieces.contains_key(id) {
            s.removed.insert(*id, p.clone());
        }
    }
}

/// Changes accepted (written into the level as one batch, read back as one undo step) or rejected (dropped), from the
/// panel or a script: the level file's own changes read first. Their answers (proposal.rs's).
pub(crate) fn act(ed: &mut Editor, play: &mut crate::play::Play, accept: bool, which: &Which) -> Vec<J> {
    let world = if ed.open { ed.pack } else { play.edit_pack() };
    if ed.open {
        reload(ed, play, false);
    }
    let answers = if accept { pp::accept(world, which) } else { pp::reject(world, which) };
    let ok = answers.first().is_some_and(|a| a.get("error").is_none());
    if ed.open {
        if accept && ok && answers[0]["written"] == json!(true) {
            reload(ed, play, true);
        }
        refresh(ed, true);
        let note = said(&answers, accept);
        ed.say(note.clone());
        ed.proposal.note = note;
    }
    answers
}

/// What an Accept or a Reject did, in a line.
fn said(answers: &[J], accept: bool) -> String {
    let Some(a) = answers.first() else { return String::new() };
    if let Some(e) = a.get("error").and_then(J::as_str) {
        return format!("Couldn't {}: {e}", if accept { "accept" } else { "reject" });
    }
    let list = |k: &str| a[k].as_array().map_or(String::new(), |v| v.iter().map(J::to_string).collect::<Vec<_>>().join(", "));
    let with = if list("with").is_empty() { String::new() } else { format!(" (and {}, which go with it)", list("with")) };
    let left = match a["left"].as_u64() {
        Some(0) | None => "; nothing is left".to_string(),
        Some(n) => format!("; {n} left"),
    };
    if accept {
        format!("Accepted {}{with}: one undo step (Ctrl+Z){left}", list("accepted"))
    } else {
        format!("Rejected {}{with}{left}", list("rejected"))
    }
}

/// What the editor shows of the proposal, for a script's `proposal shown` and the live link: the world, whether the
/// editor is open and shows it, its changes, the pieces new, changed (moved among them) and removed, and the changes
/// that can't go in now.
pub(crate) fn shown_json(ed: &Editor) -> J {
    let s = &ed.proposal;
    let moved: Vec<u32> = s.changed.iter().filter(|(_, (a, b))| a.place().at != b.place().at || a.place().turn != b.place().turn).map(|(id, _)| *id).collect();
    json!({
        "world": ed.pack,
        "editor": ed.open,
        "shown": ed.open && ed.played.is_none() && s.pack == ed.pack && s.any(),
        "changes": s.proposal.as_ref().map_or(0, |p| p.changes.len()),
        "new": s.new.keys().collect::<Vec<_>>(),
        "changed": s.changed.keys().collect::<Vec<_>>(),
        "moved": moved,
        "removed": s.removed.keys().collect::<Vec<_>>(),
        "cant": s.cant.iter().map(|(n, why)| json!({"change": n, "why": why})).collect::<Vec<_>>(),
        "error": s.error,
    })
}

/// A script's `proposal click accept|reject N|all`: the panel's button clicked where it is (at the next frame).
pub(crate) fn aim(ed: &mut Editor, accept: bool, which: Which) {
    ed.proposal.aim = Some((accept, which));
}

// --- The panel ---------------------------------------------------------------------------------------------------------

#[derive(Component)]
pub(crate) struct ProposalRoot;

/// The panel's buttons.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) enum PHit {
    AcceptAll,
    RejectAll,
    Prev,
    Next,
    Accept(usize),
    Reject(usize),
}

/// The panel's words that change.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum PTxt {
    Title,
    About,
    Mark(usize),
    Row(usize),
    Note,
}

#[derive(Component)]
pub(crate) struct PRow(usize);

/// The Proposal panel: shown while the editor is open on a world with a proposal, its clicks (and a script's), and its
/// words.
#[allow(clippy::too_many_arguments)]
pub fn proposal_panel(
    mut commands: Commands,
    time: Res<Time<bevy::time::Real>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    roots: Query<Entity, With<ProposalRoot>>,
    mut hits: Query<(&PHit, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, &mut BackgroundColor)>,
    mut texts: Query<(&PTxt, &mut Text, &mut TextColor)>,
    mut rows: Query<(&PRow, &mut Node)>,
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
    ed.proposal.clock -= time.delta_secs();
    if ed.proposal.clock <= 0.0 || ed.proposal.pack != ed.pack {
        ed.proposal.clock = 0.25;
        refresh(&mut ed, false);
    }
    if !ed.proposal.any() {
        despawn(&mut commands);
        ed.proposal.aim = None;
        return;
    }
    if roots.is_empty() {
        spawn(&mut commands);
        return;
    }
    let count = ed.proposal.proposal.as_ref().map_or(0, |p| p.changes.len());
    // A script's click: the button found (its page shown), and the cursor put on it.
    let mut aimed = false;
    if let Some((accept, which)) = ed.proposal.aim.clone() {
        let target = match &which {
            Which::All => Some(if accept { PHit::AcceptAll } else { PHit::RejectAll }),
            Which::Some(ns) => ns.first().and_then(|n| ed.proposal.proposal.as_ref().and_then(|p| p.changes.iter().position(|c| c.n == *n))).map(|i| {
                ed.proposal.top = i / ROWS * ROWS;
                let k = i - ed.proposal.top;
                if accept { PHit::Accept(k) } else { PHit::Reject(k) }
            }),
        };
        ed.proposal.aim = None;
        match (target, windows.iter().next()) {
            (Some(t), Some(w)) => {
                if let Some((_, node, gt, ..)) = hits.iter().find(|(h, ..)| **h == t) {
                    if node.size().x > 0.0 {
                        let c = gt.affine().translation / w.scale_factor();
                        ed.test_cursor = Some(c / Vec2::new(w.width(), w.height()).max(Vec2::ONE));
                        aimed = true;
                    }
                }
            }
            _ => println!("script: proposal click: no such change"),
        }
    }
    // The button under the mouse (or a script's cursor).
    let mut under = None;
    if let Some(w) = windows.iter().next() {
        let cursor = match ed.test_cursor {
            Some(f) => Some(f * Vec2::new(w.width(), w.height())),
            None => w.cursor_position(),
        };
        if let Some(p) = cursor.map(|c| c * w.scale_factor()) {
            for (hit, node, t, seen, _) in &hits {
                if (seen.get() || aimed) && node.contains_point(*t, p) {
                    under = Some(*hit);
                }
            }
        }
    }
    if mouse.just_pressed(MouseButton::Left) || aimed {
        let top = ed.proposal.top;
        let number = |k: usize| ed.proposal.proposal.as_ref().and_then(|p| p.changes.get(top + k)).map(|c| c.n);
        let done = match under {
            Some(PHit::AcceptAll) => Some((true, Which::All)),
            Some(PHit::RejectAll) => Some((false, Which::All)),
            Some(PHit::Accept(k)) => number(k).map(|n| (true, Which::Some(vec![n]))),
            Some(PHit::Reject(k)) => number(k).map(|n| (false, Which::Some(vec![n]))),
            Some(PHit::Prev) => {
                ed.proposal.top = top.saturating_sub(ROWS);
                None
            }
            Some(PHit::Next) => {
                if top + ROWS < count {
                    ed.proposal.top += ROWS;
                }
                None
            }
            None => None,
        };
        if let Some((accept, which)) = done {
            let answers = act(&mut ed, play, accept, &which);
            if aimed {
                for a in &answers {
                    println!("script: proposal click {a}");
                }
            }
        }
    }
    let s = &ed.proposal;
    let Some(p) = s.proposal.as_ref().filter(|p| !p.changes.is_empty()) else { return };
    let top = if s.top >= p.changes.len() { (p.changes.len() - 1) / ROWS * ROWS } else { s.top };
    for (hit, _, _, _, mut bg) in &mut hits {
        let c = if under == Some(*hit) { BUTTON_HOVER } else { BUTTON };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (row, mut node) in &mut rows {
        let d = if top + row.0 < p.changes.len() { Display::Flex } else { Display::None };
        if node.display != d {
            node.display = d;
        }
    }
    let n = p.changes.len();
    for (t, mut text, mut colour) in &mut texts {
        let (words, c) = match *t {
            PTxt::Title => (
                format!("Proposal: {n} change{}{}", if n == 1 { "" } else { "s" }, if n > ROWS { format!(" ({} to {})", top + 1, (top + ROWS).min(n)) } else { String::new() }),
                Color::WHITE,
            ),
            PTxt::About => {
                let by = if p.by.is_empty() { String::new() } else { format!("by {}, {}", p.by, super::ago(p.made, super::now_secs())) };
                (if p.about.is_empty() { by } else { format!("{}  ({by})", p.about) }, DIM)
            }
            PTxt::Mark(k) => match p.changes.get(top + k) {
                Some(c) => (
                    c.mark().to_string(),
                    match c.mark() {
                        '+' => NEW,
                        '-' => REMOVED,
                        _ => CHANGED,
                    },
                ),
                None => (String::new(), TEXT),
            },
            PTxt::Row(k) => match p.changes.get(top + k) {
                Some(c) => {
                    let mut w = format!("{}  {}", c.n, c.what);
                    if !c.needs.is_empty() {
                        w.push_str(&format!("  (needs {})", c.needs.iter().map(|(n, _)| n.to_string()).collect::<Vec<_>>().join(", ")));
                    }
                    match s.cant.get(&c.n) {
                        Some(why) => (format!("{w}  can't go in now: {why}"), REMOVED),
                        None => (w, TEXT),
                    }
                }
                None => (String::new(), TEXT),
            },
            PTxt::Note => (if s.note.is_empty() { "Green: new.  Orange: changed (a faint outline where it was).  Red: removed.".to_string() } else { s.note.clone() }, DIM),
        };
        if text.0 != words {
            text.0 = words;
        }
        if colour.0 != c {
            colour.0 = c;
        }
    }
}

/// A button of the panel.
fn button(ui: &mut ChildSpawnerCommands, label: &str, hit: PHit) {
    ui.spawn((
        Node { padding: UiRect::axes(px(7), px(1)), margin: UiRect::left(px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), align_items: AlignItems::Center, ..default() },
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
                top: px(TOOLBAR_H + TAB_H + 8.0),
                left: px(hier_w() + 8.0),
                width: px(460),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                padding: UiRect::all(px(6)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            Docked { left: Some(by_hier(8.0)), ..default() },
            BackgroundColor(Color::srgba(0.12, 0.12, 0.12, 0.94)),
            BorderColor::all(EDGE),
            GlobalZIndex(5006),
            // Over the scene: its clicks are the panel's, not the view's.
            Hit::Pane(Pane::Status),
            EditorPanel,
            ProposalRoot,
        ))
        .with_children(|p| {
            p.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::horizontal(px(4)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                h.spawn((Text::new(""), font(13.0), TextColor(Color::WHITE), TextLayout::no_wrap(), Node { flex_grow: 1.0, overflow: Overflow::clip(), ..default() }, PTxt::Title));
                button(h, "Accept all", PHit::AcceptAll);
                button(h, "Reject all", PHit::RejectAll);
                button(h, "<", PHit::Prev);
                button(h, ">", PHit::Next);
            });
            p.spawn((Text::new(""), font(11.0), TextColor(DIM), Node { overflow: Overflow::clip(), ..default() }, PTxt::About));
            for k in 0..ROWS {
                p.spawn((Node { min_height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(2)), ..default() }, PRow(k))).with_children(|r| {
                    r.spawn((Text::new(""), font(14.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(14), ..default() }, PTxt::Mark(k)));
                    r.spawn((Text::new(""), font(12.0), TextColor(TEXT), Node { flex_grow: 1.0, flex_shrink: 1.0, overflow: Overflow::clip(), ..default() }, PTxt::Row(k)));
                    button(r, "Accept", PHit::Accept(k));
                    button(r, "Reject", PHit::Reject(k));
                });
            }
            p.spawn((Text::new(""), font(11.0), TextColor(DIM), PTxt::Note));
        });
}

// --- The pieces over the world -----------------------------------------------------------------------------------------

/// What is drawn of the proposal in the scene: see-through boxes and model ghosts (made again when the picture changes).
#[derive(Component)]
pub(crate) struct ProposalMark;

/// The marks' meshes and looks, kept between pictures.
#[derive(Default)]
pub(crate) struct Made {
    serial: u64,
    ready: usize,
    cube: Option<Handle<Mesh>>,
    boxes: Vec<(u8, Handle<StandardMaterial>)>,
    ghosts: Vec<(crate::asset_pics::PicKey, u8, Vec<(Handle<Mesh>, Handle<StandardMaterial>)>)>,
}

/// A piece's outline: its box for an added thing, a solid's, else as the editor draws it (a diamond for one it draws
/// nothing of).
fn outline(ed: &Editor, p: &Piece, play: &crate::play::Play) -> Vec<(Vec3, Vec3)> {
    // An event without an area that waits on an added thing (a talk, a pickup, a defeat): its diamond over the thing's
    // head (the thing proposed too, or the level's), with a line down to it.
    if let Piece::Event(ev) = p {
        if let (false, Trigger::Talk(t) | Trigger::Pickup(t) | Trigger::Defeat(t)) = (ev.trigger.has_area(), &ev.trigger) {
            if let Some(Piece::Added(a)) = ed.proposal.new.get(t).or_else(|| ed.edits.pieces.get(t)) {
                let (m, lo, hi) = ed.added_box(a);
                let head = m.transform_point3(Vec3::new((lo.x + hi.x) * 0.5, hi.y, (lo.z + hi.z) * 0.5));
                let (at, r) = (head + Vec3::Y * 1.2, 0.45);
                let k = [at + Vec3::X * r, at + Vec3::Z * r, at - Vec3::X * r, at - Vec3::Z * r];
                let mut v: Vec<(Vec3, Vec3)> = (0..4).flat_map(|i| [(k[i], k[(i + 1) % 4]), (k[i], at + Vec3::Y * r), (k[i], at - Vec3::Y * r)]).collect();
                v.push((at - Vec3::Y * r, head));
                return v;
            }
        }
    }
    let e = match p {
        Piece::Added(a) => {
            let (m, lo, hi) = ed.added_box(a);
            let size = hi - lo;
            let c: [Vec3; 8] = std::array::from_fn(|k| m.transform_point3(lo + size * Vec3::new((k & 1) as f32, ((k >> 1) & 1) as f32, ((k >> 2) & 1) as f32)));
            [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)].iter().map(|&(a, b)| (c[a], c[b])).collect()
        }
        Piece::Solid(s) => solid_edges(s),
        _ => piece_edges(p, play),
    };
    if !e.is_empty() {
        return e;
    }
    let at = Vec3::from(p.place().at) + Vec3::Y;
    let r = 0.5;
    let k = [at + Vec3::X * r, at + Vec3::Z * r, at - Vec3::X * r, at - Vec3::Z * r];
    (0..4).flat_map(|i| [(k[i], k[(i + 1) % 4]), (k[i], at + Vec3::Y * r), (k[i], at - Vec3::Y * r)]).collect()
}

/// The box round an outline: its middle and size.
fn bounds_of(lines: &[(Vec3, Vec3)]) -> (Vec3, Vec3) {
    let (lo, hi) = lines.iter().flat_map(|(a, b)| [*a, *b]).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)));
    if lo.x > hi.x {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    ((lo + hi) * 0.5, (hi - lo).max(Vec3::splat(0.2)) + Vec3::splat(0.1))
}

/// The ghost of an added thing: its drawing's key and where it stands (as `level_add::add_ghost` stands one).
fn ghost_of(a: &Added, here: u32) -> Option<(crate::asset_pics::PicKey, Transform)> {
    let key = crate::asset_pics::PicKey::of(&a.thing, here)?;
    let place = match a.thing {
        Thing::Model { .. } | Thing::Scenery { .. } => a.place,
        _ => Place { size: [1.0; 3], ..a.place },
    };
    Some((key, Transform::from_matrix(Mat4::from_cols_array(&place.matrix()))))
}

/// The proposal drawn over the world while the editor is open on it: outlines each frame, and see-through boxes and
/// ghosts made again when the picture changes (or a ghost's drawing comes in).
#[allow(clippy::too_many_arguments)]
pub fn proposal_marks(
    mut commands: Commands,
    ed: Res<Editor>,
    play: Option<Res<PlayState>>,
    mut gizmos: Gizmos,
    mut pics: ResMut<crate::asset_pics::Pics>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    marks: Query<Entity, With<ProposalMark>>,
    mut made: Local<Made>,
) {
    let s = &ed.proposal;
    let shown = ed.open && ed.played.is_none() && s.pack == ed.pack && s.any();
    let Some(play) = play.as_deref().map(|p| &p.play).filter(|_| shown) else {
        if !marks.is_empty() {
            for e in &marks {
                commands.entity(e).despawn();
            }
            made.serial = 0;
        }
        return;
    };
    // The outlines.
    let cross = |g: &mut Gizmos, lines: &[(Vec3, Vec3)], c: Color| {
        let (m, size) = bounds_of(lines);
        let h = size * 0.5;
        for (a, b) in [(Vec3::new(-1.0, -1.0, -1.0), Vec3::ONE), (Vec3::new(1.0, -1.0, -1.0), Vec3::new(-1.0, 1.0, 1.0)), (Vec3::new(-1.0, -1.0, 1.0), Vec3::new(1.0, 1.0, -1.0)), (Vec3::new(1.0, -1.0, 1.0), Vec3::new(-1.0, 1.0, -1.0))] {
            g.line(m + a * h, m + b * h, c);
        }
    };
    for p in s.new.values() {
        for (a, b) in outline(&ed, p, play) {
            gizmos.line(a, b, NEW);
        }
    }
    for (old, new) in s.changed.values() {
        let now = outline(&ed, new, play);
        for (a, b) in &now {
            gizmos.line(*a, *b, CHANGED);
        }
        if old.place().at != new.place().at || old.place().turn != new.place().turn {
            let was = outline(&ed, old, play);
            for (a, b) in &was {
                gizmos.line(*a, *b, CHANGED.with_alpha(0.35));
            }
            gizmos.line(bounds_of(&was).0, bounds_of(&now).0, CHANGED.with_alpha(0.6));
        }
    }
    for p in s.removed.values() {
        let lines = outline(&ed, p, play);
        for (a, b) in &lines {
            gizmos.line(*a, *b, REMOVED);
        }
        cross(&mut gizmos, &lines, REMOVED);
    }
    // The ghosts wanted: the new added things in green, the moved ones where they would go in orange.
    let mut wanted: Vec<(crate::asset_pics::PicKey, u8, Transform)> = Vec::new();
    for p in s.new.values() {
        if let Some((k, t)) = match p {
            Piece::Added(a) => ghost_of(&a, ed.pack),
            _ => None,
        } {
            wanted.push((k, 0, t));
        }
    }
    for (old, new) in s.changed.values() {
        if let (Piece::Added(a), true) = (new, old.place() != new.place()) {
            if let Some((k, t)) = ghost_of(&a, ed.pack) {
                wanted.push((k, 1, t));
            }
        }
    }
    let drawings: Vec<Option<std::sync::Arc<crate::asset_pics::Drawing>>> = wanted.iter().map(|(k, ..)| pics.ghost(*k).flatten()).collect();
    let ready = drawings.iter().filter(|d| d.is_some()).count();
    if made.serial == s.serial && made.ready == ready && !marks.is_empty() {
        return;
    }
    made.serial = s.serial;
    made.ready = ready;
    for e in &marks {
        commands.entity(e).despawn();
    }
    let cube = made.cube.get_or_insert_with(|| meshes.add(Cuboid::new(1.0, 1.0, 1.0))).clone();
    let mut look = |tint: u8, made: &mut Made| -> Handle<StandardMaterial> {
        if let Some((_, h)) = made.boxes.iter().find(|(t, _)| *t == tint) {
            return h.clone();
        }
        let c = [NEW.with_alpha(0.16), REMOVED.with_alpha(0.2)][tint as usize];
        let h = materials.add(StandardMaterial { base_color: c, alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, ..default() });
        made.boxes.push((tint, h.clone()));
        h
    };
    let mut boxes: Vec<(u8, Vec3, Vec3)> = Vec::new();
    for p in s.new.values() {
        let (m, size) = bounds_of(&outline(&ed, p, play));
        boxes.push((0, m, size));
    }
    for p in s.removed.values() {
        let (m, size) = bounds_of(&outline(&ed, p, play));
        boxes.push((1, m, size));
    }
    for (tint, m, size) in boxes {
        if size == Vec3::ZERO {
            continue;
        }
        let material = look(tint, &mut *made);
        commands.spawn((Mesh3d(cube.clone()), MeshMaterial3d(material), Transform::from_translation(m).with_scale(size), bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver, ProposalMark));
    }
    for ((key, tint, t), d) in wanted.iter().zip(&drawings) {
        let Some(d) = d else { continue };
        let parts = match made.ghosts.iter().position(|(k, n, _)| k == key && n == tint) {
            Some(i) => made.ghosts[i].2.clone(),
            None => {
                let colour = [NEW.with_alpha(0.55), CHANGED.with_alpha(0.55)][*tint as usize];
                let parts = crate::level_add::tinted_parts(d, colour, &mut meshes, &mut materials, &mut images);
                made.ghosts.push((*key, *tint, parts.clone()));
                if made.ghosts.len() > 24 {
                    made.ghosts.remove(0);
                }
                parts
            }
        };
        commands.spawn((*t, Visibility::Visible, ProposalMark)).with_children(|c| {
            for (mesh, material) in parts {
                c.spawn((Mesh3d(mesh), MeshMaterial3d(material), bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver));
            }
        });
    }
}
