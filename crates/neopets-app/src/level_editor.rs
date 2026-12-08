//! The level editor (docs/LEVEL-EDITOR.md; this build's own feature, the user's request of 2026-12-08, not the
//! original's). With dev mode on, Insert or the developer menu's row opens it on the world the hero is in: the game
//! pauses, the free camera flies (WASD, E/Q, right-drag look, Shift faster) and the mouse picks and moves the
//! level's placed objects, the pieces of its scenery mesh and the user's own solids. Every change is saved as it is made, to
//! private/levels/<pack>.txt (`neopets_sim::level_edit`), and read again whenever the world loads. `--no-edits` or
//! NEOPETS_NO_EDITS=1 leaves every edit out for a run, and a `--play-trace` run leaves them out unless
//! NEOPETS_LEVELS_DIR names a folder of test levels (traces, scenarios and report replays see the disc's levels).

use crate::dev_menu::{DevMenu, FreeCam};
use crate::orbit::Orbit;
use crate::PlayState;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use neopets_data::model::{MeshPart, ModelData};
use neopets_sim::level_edit::{Edits, ObjectEdit, Piece, Place, SceneryKey, Shape, Solid};
use std::collections::HashMap;
use std::path::PathBuf;

/// Where the edited levels are kept.
pub const FOLDER: &str = "private/levels";

/// The folder in use: NEOPETS_LEVELS_DIR names another (the scenario checks' own test levels).
pub fn folder() -> PathBuf {
    std::env::var_os("NEOPETS_LEVELS_DIR").map_or_else(|| PathBuf::from(FOLDER), PathBuf::from)
}

/// Whether edits are read at all: not with `--no-edits` or NEOPETS_NO_EDITS, and not in a `--play-trace` run (the
/// checks see the disc's levels) unless it names a folder of edits to try.
pub fn edits_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        let off = std::env::var_os("NEOPETS_NO_EDITS").is_some() || args.iter().any(|a| a == "--no-edits");
        let trace = args.iter().any(|a| a == "--play-trace");
        !off && (!trace || std::env::var_os("NEOPETS_LEVELS_DIR").is_some())
    })
}

/// A world's edit file.
pub fn path(pack: u32) -> PathBuf {
    folder().join(format!("{pack}.txt"))
}

/// A world's saved edits and how many lines couldn't be read (none when edits are off or there is no file).
pub fn read(pack: u32) -> (Edits, usize) {
    if !edits_on() {
        return (Edits::default(), 0);
    }
    match std::fs::read_to_string(path(pack)) {
        Ok(text) => {
            let (edits, errors) = Edits::parse(&text);
            for e in &errors {
                warn!("{} line {}: {}", path(pack).display(), e.line, e.message);
            }
            (edits, errors.len())
        }
        Err(_) => (Edits::default(), 0),
    }
}

/// A world's saved edits, for the world's load.
pub fn stored(pack: u32) -> Edits {
    read(pack).0
}

/// Writes a world's edits (through a temporary file, so a crash can't leave half a file); no edits removes the file.
fn save(pack: u32, edits: &Edits) -> Result<(), String> {
    let file = path(pack);
    if edits.is_empty() {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(folder()).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("tmp");
    std::fs::write(&tmp, edits.write()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &file).map_err(|e| e.to_string())
}

/// One piece of a scene's mesh: a connected run of one part's triangles (`level_edit::pieces`), and its box.
pub struct SceneryPiece {
    pub key: SceneryKey,
    pub part: usize,
    /// Its triangles, by number in the part.
    pub tris: Vec<u32>,
    pub lo: Vec3,
    pub hi: Vec3,
}

impl SceneryPiece {
    /// The point its place stands on: the middle of its box's bottom.
    pub fn pivot(&self) -> Vec3 {
        Vec3::new((self.lo.x + self.hi.x) / 2.0, self.lo.y, (self.lo.z + self.hi.z) / 2.0)
    }

    /// Its place before any edit.
    pub fn home(&self) -> Place {
        Place { at: self.pivot().to_array(), ..Place::default() }
    }

    /// What its place does to its disc positions.
    pub fn delta(&self, place: &Place) -> Mat4 {
        Mat4::from_cols_array(&place.matrix()) * Mat4::from_translation(-self.pivot())
    }
}

/// A world's scene model as the disc builds it, and its pieces (worked out the first time they are wanted).
pub struct SceneModel {
    pub model: std::sync::Arc<ModelData>,
    pieces: std::sync::OnceLock<(Vec<SceneryPiece>, HashMap<SceneryKey, usize>)>,
}

impl SceneModel {
    pub fn new(model: ModelData) -> Self {
        Self { model: std::sync::Arc::new(model), pieces: std::sync::OnceLock::new() }
    }

    /// Each part's connected pieces. A part with the tree and leaf of an earlier part (a sign's words laid on its
    /// board) has none of its own.
    pub fn pieces(&self) -> &(Vec<SceneryPiece>, HashMap<SceneryKey, usize>) {
        self.pieces.get_or_init(|| {
            let started = std::time::Instant::now();
            let mut out = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for (i, p) in self.model.parts.iter().enumerate() {
                let (tree, leaf) = (p.tree as u32, p.leaf_offset as u32);
                if !seen.insert((tree, leaf)) {
                    continue;
                }
                let (each, count) = neopets_sim::level_edit::pieces(&p.positions, &p.indices);
                let first = out.len();
                for piece in 0..count {
                    out.push(SceneryPiece { key: SceneryKey { tree, leaf, piece }, part: i, tris: Vec::new(), lo: Vec3::MAX, hi: Vec3::MIN });
                }
                for (t, (&c, tri)) in each.iter().zip(p.indices.chunks_exact(3)).enumerate() {
                    let q = &mut out[first + c as usize];
                    q.tris.push(t as u32);
                    for &v in tri {
                        if let Some(&pos) = p.positions.get(v as usize) {
                            q.lo = q.lo.min(Vec3::from(pos));
                            q.hi = q.hi.max(Vec3::from(pos));
                        }
                    }
                }
            }
            let by_key = out.iter().enumerate().map(|(i, q)| (q.key, i)).collect();
            info!("scenery: {} pieces in {} parts, {:.1} ms", out.len(), self.model.parts.len(), started.elapsed().as_secs_f64() * 1000.0);
            (out, by_key)
        })
    }
}

/// The scene model of each world drawn (by pack), as the disc builds it, for the editor's picking.
#[derive(Resource, Default)]
pub struct SceneStore(pub HashMap<u32, std::sync::Arc<SceneModel>>);

/// The scene to draw: the disc's, with hidden pieces taken out and moved ones taken out and added again (as new
/// parts after the disc's) where they now stand.
pub fn drawn_scene(source: &SceneModel, edits: &std::collections::BTreeMap<SceneryKey, ObjectEdit>) -> std::sync::Arc<ModelData> {
    if edits.is_empty() {
        return source.model.clone();
    }
    let (pieces, by_key) = source.pieces();
    let mut m = (*source.model).clone();
    let mut out: HashMap<usize, std::collections::HashSet<u32>> = HashMap::new();
    let mut moved = Vec::new();
    for (k, e) in edits {
        let Some(q) = by_key.get(k).map(|&i| &pieces[i]) else { continue };
        if !e.hidden && e.place.is_none() {
            continue;
        }
        out.entry(q.part).or_default().extend(q.tris.iter().copied());
        if let (false, Some(place)) = (e.hidden, e.place) {
            moved.push(moved_part(&source.model.parts[q.part], &q.tris, q.delta(&place)));
        }
    }
    for (part, tris) in out {
        let p = &mut m.parts[part];
        p.indices = p.indices.chunks_exact(3).enumerate().filter(|(t, _)| !tris.contains(&(*t as u32))).flat_map(|(_, c)| c.iter().copied()).collect();
    }
    m.parts.extend(moved);
    std::sync::Arc::new(m)
}

/// Some of a part's triangles as a part of their own, moved by `m`: only their own corners kept.
fn moved_part(p: &MeshPart, tris: &[u32], m: Mat4) -> MeshPart {
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut used: Vec<usize> = Vec::new();
    let mut indices = Vec::with_capacity(tris.len() * 3);
    for &t in tris {
        for k in 0..3 {
            let Some(&v) = p.indices.get(t as usize * 3 + k) else { continue };
            let n = *map.entry(v).or_insert_with(|| {
                used.push(v as usize);
                used.len() as u32 - 1
            });
            indices.push(n);
        }
    }
    fn pick<T: Copy>(all: &[T], used: &[usize]) -> Vec<T> {
        if all.is_empty() {
            return Vec::new();
        }
        used.iter().filter_map(|&i| all.get(i).copied()).collect()
    }
    let normal = Mat3::from_mat4(m).inverse().transpose();
    MeshPart {
        positions: pick(&p.positions, &used).into_iter().map(|q| m.transform_point3(Vec3::from(q)).to_array()).collect(),
        normals: pick(&p.normals, &used).into_iter().map(|n| (normal * Vec3::from(n)).normalize_or(Vec3::Y).to_array()).collect(),
        uvs: pick(&p.uvs, &used),
        colors: pick(&p.colors, &used),
        raw_colors: pick(&p.raw_colors, &used),
        weights: pick(&p.weights, &used),
        bones: pick(&p.bones, &used),
        pass1: p.pass1.as_ref().map(|q| neopets_data::model::Pass1 { uvs: pick(&q.uvs, &used), ..q.clone() }),
        cull: p.cull.map(|(at, d1, f)| (m.transform_point3(Vec3::from(at)).to_array(), d1, f)),
        indices,
        ..p.clone()
    }
}

/// What is picked: one of the level's placed objects (by index), a piece of its scenery, or one of the user's
/// pieces (by id).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sel {
    Object(u32),
    Scenery(SceneryKey),
    Piece(u32),
}

/// One of the nine numbers of a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Field {
    At(usize),
    Turn(usize),
    Size(usize),
}

impl Field {
    const ALL: [Field; 9] = [Field::At(0), Field::At(1), Field::At(2), Field::Turn(0), Field::Turn(1), Field::Turn(2), Field::Size(0), Field::Size(1), Field::Size(2)];

    fn get(self, p: &Place) -> f32 {
        match self {
            Field::At(k) => p.at[k],
            Field::Turn(k) => p.turn[k],
            Field::Size(k) => p.size[k],
        }
    }

    fn set(self, p: &mut Place, v: f32) {
        match self {
            Field::At(k) => p.at[k] = v,
            Field::Turn(k) => p.turn[k] = wrap_degrees(v),
            Field::Size(k) => p.size[k] = v.max(0.05),
        }
    }

    /// The wheel's step on this number (`fine` with Alt held).
    fn step(self, fine: bool) -> f32 {
        match (self, fine) {
            (Field::Turn(_), false) => 15.0,
            (Field::Turn(_), true) => 1.0,
            (_, false) => 0.25,
            (_, true) => 0.01,
        }
    }
}

fn wrap_degrees(v: f32) -> f32 {
    let w = (v + 180.0).rem_euclid(360.0) - 180.0;
    if (w - -180.0).abs() < 1e-4 { 180.0 } else { w }
}

fn snap(v: f32, step: f32) -> f32 {
    (v / step).round() * step
}

/// A drag of the picked thing: across the floor, or up and down with Ctrl.
struct Drag {
    sel: Sel,
    before: Edits,
    start: Place,
    /// A point of the plane the mouse moves on and the plane's normal.
    grab: Vec3,
    normal: Vec3,
    vertical: bool,
    moved: bool,
    /// The others picked with it and where they started.
    others: Vec<(Sel, Place)>,
}

#[derive(Resource, Default)]
pub struct Editor {
    pub open: bool,
    pack: u32,
    edits: Edits,
    undo: Vec<Edits>,
    redo: Vec<Edits>,
    selected: Option<Sel>,
    /// The others picked with it (Shift+click), moved, turned and hidden with it.
    also: Vec<Sel>,
    drag: Option<Drag>,
    /// The game speed to put back on leaving.
    speed: usize,
    /// A number being typed into a field.
    typing: Option<(Field, String)>,
    /// A message under the panel, and the seconds it has left.
    note: String,
    note_left: f32,
    /// Hidden objects drawn (outlined in red) so they can be picked and shown again.
    show_hidden: bool,
    /// Lines of the file that couldn't be read when it was opened.
    skipped: usize,
    /// The panel's Leave button was pressed.
    leave: bool,
    /// NEOPETS_EDITOR_TEST's cursor (fractions of the window) and its actions for this frame.
    test_cursor: Option<Vec2>,
    test_do: Vec<String>,
    /// NEOPETS_EDITOR_TEST's Shift key, held between `shift` actions.
    test_shift: bool,
    /// The world's scene model as the disc builds it (`SceneStore`), for its scenery pieces.
    scene: Option<std::sync::Arc<SceneModel>>,
    /// When a dragged scenery piece was last put in the world (seconds): the scene is made again each time, so
    /// not every frame.
    last_apply: f32,
}

impl Editor {
    fn say(&mut self, text: impl Into<String>) {
        self.note = text.into();
        self.note_left = 4.0;
    }

    /// The edits as the world should have them: with hidden objects shown while `show_hidden` is on.
    fn applied(&self) -> Edits {
        let mut e = self.edits.clone();
        if self.show_hidden {
            for o in e.objects.values_mut().chain(e.scenery.values_mut()) {
                o.hidden = false;
            }
        }
        e
    }

    /// A piece of the world's scenery.
    fn scenery_piece(&self, k: SceneryKey) -> Option<&SceneryPiece> {
        let (pieces, by_key) = self.scene.as_ref()?.pieces();
        by_key.get(&k).map(|&i| &pieces[i])
    }

    /// How many of the level's own things (placed objects and scenery pieces) are hidden.
    fn hidden_count(&self) -> usize {
        self.edits.objects.values().chain(self.edits.scenery.values()).filter(|o| o.hidden).count()
    }

    fn apply(&self, play: &mut crate::play::Play) {
        let e = self.applied();
        if play.world.pack == self.pack {
            play.world.apply_edits(&e);
        }
        if let Some(w) = play.other.as_mut().filter(|w| w.pack == self.pack) {
            w.apply_edits(&e);
        }
    }

    fn save_now(&mut self) {
        if let Err(e) = save(self.pack, &self.edits) {
            self.say(format!("Couldn't save {}: {e}", path(self.pack).display()));
        }
    }

    /// One change, with its undo step, applied to the world and saved.
    fn change(&mut self, play: &mut crate::play::Play, f: impl FnOnce(&mut Edits)) {
        self.undo.push(self.edits.clone());
        self.redo.clear();
        f(&mut self.edits);
        self.apply(play);
        self.save_now();
    }

    /// The place of what is picked: an object's edited place or the disc's, a piece's own.
    fn place_of(&self, play: &crate::play::Play, sel: Sel) -> Option<Place> {
        match sel {
            Sel::Object(i) => {
                if let Some(p) = self.edits.objects.get(&i).and_then(|e| e.place) {
                    return Some(p);
                }
                let w = &play.world;
                let obj = w.objects.get(i as usize)?.as_ref()?;
                Some(Place::from_matrix(&obj.rest))
            }
            Sel::Scenery(k) => self.edits.scenery.get(&k).and_then(|e| e.place).or_else(|| Some(self.scenery_piece(k)?.home())),
            Sel::Piece(id) => match self.edits.pieces.get(&id)? {
                Piece::Solid(s) => Some(s.place),
                Piece::Added(a) => Some(a.place),
                Piece::Event(e) => Some(e.place),
            },
        }
    }

    /// Everything picked: the main thing first.
    fn picked(&self) -> Vec<Sel> {
        self.selected.into_iter().chain(self.also.iter().copied().filter(|s| Some(*s) != self.selected)).collect()
    }

    /// The others picked with `sel`, and their places.
    fn others(&self, play: &crate::play::Play, sel: Sel) -> Vec<(Sel, Place)> {
        self.picked().into_iter().filter(|s| *s != sel).filter_map(|s| Some((s, self.place_of(play, s)?))).collect()
    }

    /// The picked thing put at `p` as one change, the others picked with it moved, turned and sized the same way
    /// about it.
    fn place_picked(&mut self, play: &mut crate::play::Play, sel: Sel, p: Place) {
        let Some(old) = self.place_of(play, sel) else { return };
        let d = Mat4::from_cols_array(&p.matrix()) * Mat4::from_cols_array(&old.matrix()).inverse();
        let others = self.others(play, sel);
        self.change(play, |e| {
            Editor::set_place(e, sel, p);
            for (s, q) in others {
                Editor::set_place(e, s, carried(&q, d));
            }
        });
    }

    fn set_place(edits: &mut Edits, sel: Sel, place: Place) {
        match sel {
            Sel::Object(i) => edits.objects.entry(i).or_default().place = Some(place),
            Sel::Scenery(k) => edits.scenery.entry(k).or_default().place = Some(place),
            Sel::Piece(id) => match edits.pieces.get_mut(&id) {
                Some(Piece::Solid(s)) => s.place = place,
                Some(Piece::Added(a)) => a.place = place,
                Some(Piece::Event(e)) => e.place = place,
                None => {}
            },
        }
    }

    fn describe(&self, sel: Sel) -> String {
        match sel {
            Sel::Object(i) => {
                let e = self.edits.objects.get(&i);
                let state = match e {
                    Some(ObjectEdit { hidden: true, .. }) => " (hidden)",
                    Some(ObjectEdit { place: Some(_), .. }) => " (moved)",
                    _ => "",
                };
                format!("Placed object {i} of the level{state}")
            }
            Sel::Scenery(k) => {
                let state = match self.edits.scenery.get(&k) {
                    Some(ObjectEdit { hidden: true, .. }) => " (hidden)",
                    Some(ObjectEdit { place: Some(_), .. }) => " (moved)",
                    _ => "",
                };
                let tris = self.scenery_piece(k).map_or(0, |q| q.tris.len());
                format!("Scenery piece {}.{}.{} of the level, {tris} triangles{state}", k.tree, k.leaf, k.piece)
            }
            Sel::Piece(id) => match self.edits.pieces.get(&id) {
                Some(Piece::Solid(s)) => format!("{} {id}", if s.shape == Shape::Ramp { "Ramp" } else { "Box" }),
                Some(Piece::Added(_)) => format!("Added thing {id}"),
                Some(Piece::Event(_)) => format!("Event area {id}"),
                None => "Nothing".into(),
            },
        }
    }

    /// The floor under a point: the level's and the other solids' (not the piece itself).
    fn floor_under(&self, play: &crate::play::Play, x: f32, z: f32, ceiling: f32, except: Option<u32>) -> Option<f32> {
        let hit = play.world.probe_level(x, z, ceiling);
        let mut best = hit.found.then_some(hit.height);
        for (id, p) in &self.edits.pieces {
            if Some(*id) == except {
                continue;
            }
            if let Piece::Solid(s) = p {
                if let Some((h, _)) = s.top(x, z, ceiling) {
                    best = Some(best.map_or(h, |b: f32| b.max(h)));
                }
            }
        }
        best
    }
}

/// The ray's nearest meeting with a push box (its low corner, axes and signed extents), if any.
fn ray_box(o: Vec3, d: Vec3, b: &neopets_sim::contact::BoxShape) -> Option<f32> {
    let (mut near, mut far) = (0.0f32, f32::MAX);
    for k in 0..3 {
        let axis = Vec3::from(b.axes[k]);
        let (lo, hi) = if b.extents[k] >= 0.0 { (0.0, b.extents[k]) } else { (b.extents[k], 0.0) };
        let start = (o - Vec3::from(b.origin)).dot(axis);
        let speed = d.dot(axis);
        if speed.abs() < 1e-9 {
            if start < lo || start > hi {
                return None;
            }
            continue;
        }
        let (mut t0, mut t1) = ((lo - start) / speed, (hi - start) / speed);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        near = near.max(t0);
        far = far.min(t1);
        if near > far {
            return None;
        }
    }
    Some(near)
}

/// The ray's nearest meeting with a triangle (either side).
fn ray_triangle(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1.0e-9 {
        return None;
    }
    let s = o - a;
    let u = s.dot(p) / det;
    let q = s.cross(e1);
    let v = d.dot(q) / det;
    let t = e2.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}

/// A place carried by a change `d` of another place.
fn carried(q: &Place, d: Mat4) -> Place {
    let mut p = Place::from_matrix(&(d * Mat4::from_cols_array(&q.matrix())).to_cols_array());
    // Keep the numbers tidy where the change left them whole.
    for v in p.at.iter_mut().chain(p.turn.iter_mut()).chain(p.size.iter_mut()) {
        let r = (*v * 1000.0).round() / 1000.0;
        if (*v - r).abs() < 1e-4 {
            *v = r;
        }
    }
    p
}

/// The ray's nearest meeting with a box along the axes (from its start if it starts inside).
fn ray_aabb(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> Option<f32> {
    let (mut near, mut far) = (0.0f32, f32::MAX);
    for k in 0..3 {
        if d[k].abs() < 1e-12 {
            if o[k] < lo[k] || o[k] > hi[k] {
                return None;
            }
            continue;
        }
        let (mut t0, mut t1) = ((lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        near = near.max(t0);
        far = far.min(t1);
        if near > far {
            return None;
        }
    }
    Some(near)
}

/// The rotation of a place, for drawing.
fn rotation(p: &Place) -> Quat {
    let [x, y, z] = p.axes();
    Quat::from_mat3(&Mat3::from_cols(Vec3::from(x), Vec3::from(y), Vec3::from(z)))
}

/// The panel's parts.
#[derive(Component)]
pub struct EditorPanel;
#[derive(Component)]
pub struct EditorTitle;
#[derive(Component)]
pub struct EditorCounts;
#[derive(Component)]
pub struct EditorPicked;
#[derive(Component)]
pub struct EditorNote;
#[derive(Component)]
pub struct EditorValue(usize);
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum EditorButton {
    NewBox,
    NewRamp,
    ShowHidden,
    Value(usize),
    Reset,
    Remove,
    Leave,
}
#[derive(Component)]
pub struct EditorButtonText(EditorButton);

const PANEL: Color = Color::srgba(0.05, 0.06, 0.10, 0.92);
const ROW: Color = Color::srgba(1.0, 1.0, 1.0, 0.06);
const ROW_HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.16);
const ROW_TYPING: Color = Color::srgba(0.95, 0.75, 0.25, 0.35);
const GOLD: Color = Color::srgb(0.98, 0.80, 0.35);
const TEXT: Color = Color::srgb(0.92, 0.93, 0.96);
const DIM: Color = Color::srgb(0.60, 0.63, 0.70);
const ON: Color = Color::srgb(0.45, 0.90, 0.50);

fn font(size: f32) -> TextFont {
    TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }
}

const HELP: &str = "Camera: WASD, E/Q up and down, right-drag to look, Shift faster\n\
Mouse: click picks (Shift+click picks more), drag moves across the floor (Ctrl+drag: up and down; Alt: no snapping), wheel turns\n\
Numbers: click one to type it, or turn the wheel over it\n\
Keys: Delete hides or removes, G drops to the floor, Ctrl+D copies, Ctrl+Z / Ctrl+Y undo and redo, H shows hidden things, Insert leaves";

fn spawn_panel(commands: &mut Commands) {
    let button = |ui: &mut ChildSpawnerCommands, label: &str, b: EditorButton| {
        ui.spawn((Button, Node { padding: UiRect::axes(px(8), px(3)), margin: UiRect::right(px(6)), ..default() }, BackgroundColor(ROW), b))
            .with_children(|row| {
                row.spawn((Text::new(label), font(13.0), TextColor(TEXT), TextLayout::no_wrap(), EditorButtonText(b)));
            });
    };
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: px(12), top: px(12), width: px(520), flex_direction: FlexDirection::Column, padding: UiRect::all(px(12)), row_gap: px(4), ..default() },
            crate::ui_fit::FitToWindow::Left,
            BackgroundColor(PANEL),
            GlobalZIndex(5005),
            Interaction::default(),
            EditorPanel,
        ))
        .with_children(|ui| {
            ui.spawn((Text::default(), font(20.0), TextColor(GOLD), EditorTitle));
            ui.spawn((Text::default(), font(12.0), TextColor(TEXT), EditorCounts));
            ui.spawn((Text::new(HELP), font(11.0), TextColor(DIM)));
            ui.spawn(Node { flex_direction: FlexDirection::Row, margin: UiRect::vertical(px(4)), ..default() }).with_children(|row| {
                button(row, "New box", EditorButton::NewBox);
                button(row, "New ramp", EditorButton::NewRamp);
                button(row, "Show hidden: off", EditorButton::ShowHidden);
                button(row, "Leave", EditorButton::Leave);
            });
            ui.spawn((Text::default(), font(15.0), TextColor(TEXT), EditorPicked));
            for (r, label) in ["At", "Turn", "Size"].iter().enumerate() {
                ui.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() }).with_children(|row| {
                    row.spawn((Text::new(*label), font(13.0), TextColor(DIM), Node { width: px(48), ..default() }));
                    for k in 0..3 {
                        let i = r * 3 + k;
                        row.spawn((Button, Node { width: px(110), padding: UiRect::axes(px(6), px(2)), margin: UiRect::right(px(6)), ..default() }, BackgroundColor(ROW), EditorButton::Value(i)))
                            .with_children(|cell| {
                                cell.spawn((Text::default(), font(13.0), TextColor(TEXT), TextLayout::no_wrap(), EditorValue(i)));
                            });
                    }
                });
            }
            ui.spawn(Node { flex_direction: FlexDirection::Row, margin: UiRect::top(px(4)), ..default() }).with_children(|row| {
                button(row, "Back to the level's place", EditorButton::Reset);
                button(row, "Hide / remove", EditorButton::Remove);
            });
            ui.spawn((Text::default(), font(13.0), TextColor(ON), EditorNote));
        });
}

/// A digit, point or minus sign for a typed number.
fn typed(key: KeyCode) -> Option<char> {
    use KeyCode::*;
    const DIGITS: [KeyCode; 10] = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    const PAD: [KeyCode; 10] = [Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9];
    if let Some(i) = DIGITS.iter().position(|&k| k == key).or_else(|| PAD.iter().position(|&k| k == key)) {
        return Some((b'0' + i as u8) as char);
    }
    match key {
        Period | NumpadDecimal => Some('.'),
        Minus | NumpadSubtract => Some('-'),
        _ => None,
    }
}

/// Opening and closing, and the editor's keys. Runs before the developer menu's input, which it holds off while it
/// is up (`DevMenu::editor_open`).
#[allow(clippy::too_many_arguments)]
pub fn editor_keys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<crate::display::DisplaySettings>,
    menu: Option<Res<crate::menu_view::Menu>>,
    mut dev: ResMut<DevMenu>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    cameras: Query<&Transform, With<Orbit>>,
    panels: Query<Entity, With<EditorPanel>>,
    time: Res<Time>,
    store: Res<SceneStore>,
    movies: Option<Res<crate::movie_view::Movies>>,
) {
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    ed.note_left -= time.delta_secs();
    // Not over the menus or a movie.
    let in_game = menu.as_deref().is_none_or(|m| m.flow.game_on) && !play.menu_open && !movies.as_deref().is_some_and(|m| m.playing());
    let asked = std::mem::take(&mut dev.want_editor);
    if !ed.open {
        if (asked || (settings.dev_mode && keys.just_pressed(KeyCode::Insert))) && in_game {
            let pack = play.world.pack;
            let (edits, skipped) = read(pack);
            *ed = Editor { open: true, pack, edits, skipped, speed: dev.note_begin(), scene: store.0.get(&pack).cloned(), ..default() };
            dev.free = cameras.iter().next().map(FreeCam::from_transform);
            dev.editor_open = true;
            ed.apply(play);
            ed.say(if skipped > 0 { format!("{skipped} lines of {} couldn't be read and were left out", path(pack).display()) } else { format!("Editing world {pack}; changes are saved as you make them") });
            spawn_panel(&mut commands);
        }
        return;
    }
    // Leaving: Insert, dev mode turned off, or the world changed under it.
    if keys.just_pressed(KeyCode::Insert) || !settings.dev_mode || play.world.pack != ed.pack || ed.leave {
        ed.leave = false;
        if ed.show_hidden {
            ed.show_hidden = false;
            ed.apply(play);
        }
        ed.open = false;
        ed.drag = None;
        dev.free = None;
        dev.note_end(ed.speed);
        dev.editor_open = false;
        dev.swallow = true;
        for e in &panels {
            commands.entity(e).despawn();
        }
        return;
    }
    // The scene's model is made again when the story's layers change it.
    if let Some(s) = store.0.get(&ed.pack).filter(|s| ed.scene.as_ref().is_none_or(|e| !std::sync::Arc::ptr_eq(e, s))) {
        ed.scene = Some(s.clone());
    }
    // The free camera stays on while the editor is up.
    if dev.free.is_none() {
        dev.free = cameras.iter().next().map(FreeCam::from_transform);
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    // A number being typed into a field.
    if let Some((field, mut text)) = ed.typing.take() {
        for k in keys.get_just_pressed() {
            if let Some(c) = typed(*k) {
                text.push(c);
            }
        }
        if keys.just_pressed(KeyCode::Backspace) {
            text.pop();
        }
        if keys.just_pressed(KeyCode::Escape) {
            return;
        }
        if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
            match (text.trim().parse::<f32>(), ed.selected) {
                (Ok(v), Some(sel)) if v.is_finite() => {
                    if let Some(mut p) = ed.place_of(play, sel) {
                        field.set(&mut p, v);
                        ed.place_picked(play, sel, p);
                    }
                }
                _ => ed.say("That isn't a number"),
            }
            return;
        }
        ed.typing = Some((field, text));
        return;
    }
    if ctrl && keys.just_pressed(KeyCode::KeyZ) {
        if let Some(prev) = ed.undo.pop() {
            let now = std::mem::replace(&mut ed.edits, prev);
            ed.redo.push(now);
            ed.apply(play);
            ed.save_now();
            ed.say("Undone");
        }
        return;
    }
    if ctrl && keys.just_pressed(KeyCode::KeyY) {
        if let Some(next) = ed.redo.pop() {
            let now = std::mem::replace(&mut ed.edits, next);
            ed.undo.push(now);
            ed.apply(play);
            ed.save_now();
            ed.say("Redone");
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        toggle_hidden(&mut ed, play);
    }
    let Some(sel) = ed.selected else { return };
    if keys.just_pressed(KeyCode::Delete) {
        remove(&mut ed, play);
    }
    if keys.just_pressed(KeyCode::KeyG) {
        to_floor(&mut ed, play, sel);
    }
    if ctrl && keys.just_pressed(KeyCode::KeyD) {
        if let Sel::Piece(id) = sel {
            if let Some(piece) = ed.edits.pieces.get(&id).cloned() {
                let new = ed.edits.next_id();
                let mut piece = piece;
                if let Piece::Solid(s) = &mut piece {
                    let [x, ..] = s.place.axes();
                    let w = s.place.size[0];
                    s.place.at = (Vec3::from(s.place.at) + Vec3::from(x) * w).to_array();
                }
                ed.change(play, |e| {
                    e.pieces.insert(new, piece);
                });
                ed.selected = Some(Sel::Piece(new));
                ed.say(format!("Copied to {new}"));
            }
        } else {
            ed.say("The level's own things can't be copied yet");
        }
    }
}

fn toggle_hidden(ed: &mut Editor, play: &mut crate::play::Play) {
    ed.show_hidden = !ed.show_hidden;
    ed.apply(play);
    let n = ed.hidden_count();
    ed.say(if ed.show_hidden { format!("Showing {n} hidden things, outlined in red: pick one and press Delete to show it again") } else { "Hidden things hidden".to_string() });
}

/// Delete: the level's own things picked are hidden (or shown again, when the main one is hidden), the user's
/// pieces removed, all as one change.
fn remove(ed: &mut Editor, play: &mut crate::play::Play) {
    let picked = ed.picked();
    let Some(&main) = picked.first() else { return };
    let hidden = match main {
        Sel::Object(i) => ed.edits.objects.get(&i).is_some_and(|o| o.hidden),
        Sel::Scenery(k) => ed.edits.scenery.get(&k).is_some_and(|o| o.hidden),
        Sel::Piece(_) => false,
    };
    ed.change(play, |e| {
        for &sel in &picked {
            match sel {
                Sel::Object(i) => {
                    let o = e.objects.entry(i).or_default();
                    o.hidden = !hidden;
                    if *o == ObjectEdit::default() {
                        e.objects.remove(&i);
                    }
                }
                Sel::Scenery(k) => {
                    let o = e.scenery.entry(k).or_default();
                    o.hidden = !hidden;
                    if *o == ObjectEdit::default() {
                        e.scenery.remove(&k);
                    }
                }
                Sel::Piece(id) => {
                    e.pieces.remove(&id);
                }
            }
        }
    });
    let what = if picked.len() > 1 { format!("{} things", picked.len()) } else { ed.describe(main) };
    if hidden {
        ed.say(format!("{what}: shown again"));
    } else {
        ed.say(format!("{what}: hidden or removed (H shows hidden things)"));
        // Still picked while hidden things are shown; the user's pieces are gone.
        if !ed.show_hidden {
            ed.selected = None;
            ed.also.clear();
        } else {
            ed.also.retain(|s| !matches!(s, Sel::Piece(_)));
            if matches!(ed.selected, Some(Sel::Piece(_))) {
                ed.selected = ed.also.pop();
            }
        }
    }
}

fn to_floor(ed: &mut Editor, play: &mut crate::play::Play, sel: Sel) {
    let Some(mut p) = ed.place_of(play, sel) else { return };
    // An object's lowest point is its mesh box's lowest corner under its matrix; a solid stands on its place.
    let bottom = match sel {
        Sel::Object(i) => {
            let low = play.world.objects.get(i as usize).and_then(|o| o.as_ref()).and_then(|o| o.mesh_box).map(|(lo, size)| {
                let m = Mat4::from_cols_array(&p.matrix());
                let mut y = f32::MAX;
                for c in 0..8 {
                    let corner = Vec3::new(lo[0] + if c & 1 != 0 { size[0] } else { 0.0 }, lo[1] + if c & 2 != 0 { size[1] } else { 0.0 }, lo[2] + if c & 4 != 0 { size[2] } else { 0.0 });
                    y = y.min(m.transform_point3(corner).y);
                }
                y
            });
            low.unwrap_or(p.at[1])
        }
        Sel::Scenery(_) | Sel::Piece(_) => p.at[1],
    };
    let except = if let Sel::Piece(id) = sel { Some(id) } else { None };
    match ed.floor_under(play, p.at[0], p.at[2], bottom + 0.5, except) {
        Some(h) => {
            p.at[1] += h - bottom;
            ed.place_picked(play, sel, p);
            ed.say("Dropped to the floor");
        }
        None => ed.say("No floor under it"),
    }
}

/// A new solid ahead of the camera, standing on the floor there, turned to face away from it.
fn new_solid(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, shape: Shape) {
    let f = camera.forward().as_vec3();
    let flat = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::Z);
    // Where the view's centre meets the floor within 80 units, else 14 ahead.
    let spot = (1..=80)
        .map(|k| camera.translation + f * k as f32)
        .find(|p| ed.floor_under(play, p.x, p.z, p.y + 0.5, None).is_some_and(|h| p.y <= h + 0.5))
        .unwrap_or(camera.translation + flat * 14.0);
    let yaw = snap(flat.x.atan2(flat.z).to_degrees(), 15.0);
    let floor = ed.floor_under(play, spot.x, spot.z, camera.translation.y, None).unwrap_or(spot.y - 6.0);
    let size = if shape == Shape::Ramp { [4.0, 2.0, 8.0] } else { [4.0, 2.0, 4.0] };
    let place = Place { at: [snap(spot.x, 0.25), floor, snap(spot.z, 0.25)], turn: [wrap_degrees(yaw), 0.0, 0.0], size };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Solid(Solid { shape, place }));
    });
    ed.selected = Some(Sel::Piece(id));
    ed.say(format!("{} {id} added", if shape == Shape::Ramp { "Ramp" } else { "Box" }));
}

/// The mouse: picking, dragging and turning in the view, and the panel's buttons and numbers.
#[allow(clippy::too_many_arguments)]
pub fn editor_mouse(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform, &Transform), With<Orbit>>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    meshes: Res<Assets<Mesh>>,
    shapes: Query<(&Mesh3d, &GlobalTransform, &ViewVisibility)>,
    roots: Query<(&crate::ObjectRoot, &Children)>,
    descendants: Query<&Children>,
    panel: Query<&Interaction, With<EditorPanel>>,
    buttons: Query<(&Interaction, &EditorButton)>,
    time: Res<Time<bevy::time::Real>>,
) {
    if !ed.open {
        return;
    }
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let Some((camera, at, cam_t)) = cameras.iter().next() else { return };
    let now = time.elapsed_secs();
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / crate::PIXELS_PER_LINE,
    };
    let mut notches = lines.round() as i32;
    // NEOPETS_EDITOR_TEST's actions for this frame (diagnostic).
    for act in std::mem::take(&mut ed.test_do) {
        match act.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["box"] => new_solid(&mut ed, play, cam_t, Shape::Box),
            ["ramp"] => new_solid(&mut ed, play, cam_t, Shape::Ramp),
            ["wheel", n] => notches += n.parse::<i32>().unwrap_or(0),
            ["field", k, v] => {
                if let (Ok(k), Ok(v), Some(sel)) = (k.parse::<usize>(), v.parse::<f32>(), ed.selected) {
                    if let Some(mut p) = ed.place_of(play, sel) {
                        Field::ALL[k.min(8)].set(&mut p, v);
                        ed.place_picked(play, sel, p);
                    }
                }
            }
            ["nudge", k, v] => {
                if let (Ok(k), Ok(v), Some(sel)) = (k.parse::<usize>(), v.parse::<f32>(), ed.selected) {
                    if let Some(mut p) = ed.place_of(play, sel) {
                        let field = Field::ALL[k.min(8)];
                        let to = field.get(&p) + v;
                        field.set(&mut p, to);
                        ed.place_picked(play, sel, p);
                    }
                }
            }
            ["delete"] => remove(&mut ed, play),
            ["shift"] => ed.test_shift = !ed.test_shift,
            ["floor"] => {
                if let Some(sel) = ed.selected {
                    to_floor(&mut ed, play, sel);
                }
            }
            ["hidden"] => toggle_hidden(&mut ed, play),
            ["undo"] => {
                if let Some(prev) = ed.undo.pop() {
                    let now = std::mem::replace(&mut ed.edits, prev);
                    ed.redo.push(now);
                    ed.apply(play);
                    ed.save_now();
                }
            }
            _ => {}
        }
        let places: Vec<String> = ed.picked().into_iter().map(|s| format!("{s:?} {:?}", ed.place_of(play, s).map(|p| (p.at, p.turn[0])))).collect();
        info!("NEOPETS_EDITOR_TEST: {act}; picked {:?}; places {}", ed.selected.map(|s| ed.describe(s)), places.join(", "));
    }
    let fine = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let over_panel = panel.iter().any(|i| *i != Interaction::None);
    // The panel: buttons on a click, numbers under the wheel.
    for (i, b) in &buttons {
        if *i == Interaction::Hovered && notches != 0 {
            if let (EditorButton::Value(k), Some(sel)) = (*b, ed.selected) {
                if let Some(mut p) = ed.place_of(play, sel) {
                    let field = Field::ALL[k];
                    let v = field.get(&p) + field.step(fine) * notches as f32;
                    field.set(&mut p, v);
                    ed.place_picked(play, sel, p);
                }
            }
        }
    }
    if mouse.just_pressed(MouseButton::Left) && over_panel {
        let pressed = buttons.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, b)| *b);
        match pressed {
            Some(EditorButton::NewBox) => new_solid(&mut ed, play, cam_t, Shape::Box),
            Some(EditorButton::NewRamp) => new_solid(&mut ed, play, cam_t, Shape::Ramp),
            Some(EditorButton::ShowHidden) => toggle_hidden(&mut ed, play),
            Some(EditorButton::Leave) => ed.leave = true,
            Some(EditorButton::Value(k)) => {
                if ed.selected.is_some() {
                    ed.typing = Some((Field::ALL[k], String::new()));
                }
            }
            Some(EditorButton::Reset) => {
                let picked = ed.picked();
                let own = |s: &Sel| match s {
                    Sel::Object(i) => ed.edits.objects.contains_key(i),
                    Sel::Scenery(k) => ed.edits.scenery.contains_key(k),
                    Sel::Piece(_) => false,
                };
                let back: Vec<Sel> = picked.iter().copied().filter(own).collect();
                if !back.is_empty() {
                    ed.change(play, |e| {
                        for s in &back {
                            match s {
                                Sel::Object(i) => {
                                    e.objects.remove(i);
                                }
                                Sel::Scenery(k) => {
                                    e.scenery.remove(k);
                                }
                                Sel::Piece(_) => {}
                            }
                        }
                    });
                    ed.say(format!("{} back as the level has it", if back.len() > 1 { format!("{} things are", back.len()) } else { "It is".to_string() }));
                }
            }
            Some(EditorButton::Remove) => remove(&mut ed, play),
            None => {}
        }
        return;
    }
    if over_panel {
        return;
    }
    let window = windows.iter().next();
    let Some(cursor) = (match ed.test_cursor {
        Some(f) => window.map(|w| f * Vec2::new(w.width(), w.height())),
        None => window.and_then(|w| w.cursor_position()),
    }) else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(at, cursor) else { return };
    let (o, d) = (ray.origin, *ray.direction);
    // The wheel over the view turns the picked thing about the up axis.
    if notches != 0 && !mouse.pressed(MouseButton::Right) {
        if let Some(sel) = ed.selected {
            if let Some(mut p) = ed.place_of(play, sel) {
                p.turn[0] = wrap_degrees(p.turn[0] + if fine { 1.0 } else { 15.0 } * notches as f32);
                ed.place_picked(play, sel, p);
            }
        }
    }
    if mouse.just_pressed(MouseButton::Left) {
        ed.typing = None;
        // The nearest of the user's solids and the level's drawn placed objects under the cursor.
        let mut best: Option<(f32, Sel)> = None;
        fn take(best: &mut Option<(f32, Sel)>, t: f32, s: Sel) {
            if best.is_none_or(|(b, _)| t < b) {
                *best = Some((t, s));
            }
        }
        for (id, p) in &ed.edits.pieces {
            if let Piece::Solid(s) = p {
                for b in s.boxes() {
                    if let Some(t) = ray_box(o, d, &b) {
                        take(&mut best, t, Sel::Piece(*id));
                    }
                }
            }
        }
        for (root, children) in &roots {
            if root.0 != ed.pack {
                continue;
            }
            let mut stack: Vec<Entity> = children.iter().collect();
            while let Some(e) = stack.pop() {
                if let Ok(kids) = descendants.get(e) {
                    stack.extend(kids.iter());
                }
                let Ok((mesh, gt, shown)) = shapes.get(e) else { continue };
                if !shown.get() {
                    continue;
                }
                let Some(m) = meshes.get(&mesh.0) else { continue };
                let Some(pos) = m.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()) else { continue };
                let Some(ix) = m.indices() else { continue };
                let to = Mat4::from(gt.affine());
                let from = to.inverse();
                let (lo, ld) = (from.transform_point3(o), from.transform_vector3(d));
                let ix: Vec<usize> = ix.iter().collect();
                for t in ix.chunks_exact(3) {
                    let (Some(a), Some(b), Some(c)) = (pos.get(t[0]), pos.get(t[1]), pos.get(t[2])) else { continue };
                    if let Some(h) = ray_triangle(lo, ld, Vec3::from(*a), Vec3::from(*b), Vec3::from(*c)) {
                        // Back to a world distance along the unit ray.
                        let world = to.transform_point3(lo + ld * h);
                        take(&mut best, (world - o).length(), Sel::Object(root.1 as u32));
                    }
                }
            }
        }
        // The level's scenery pieces, where their edits have put them (hidden ones only while shown).
        if let Some(scene) = ed.scene.clone() {
            let (pieces, _) = scene.pieces();
            for q in pieces {
                let edit = ed.edits.scenery.get(&q.key);
                if edit.is_some_and(|e| e.hidden) && !ed.show_hidden {
                    continue;
                }
                let to = edit.and_then(|e| e.place).map_or(Mat4::IDENTITY, |place| q.delta(&place));
                let from = to.inverse();
                let (lo, ld) = (from.transform_point3(o), from.transform_vector3(d));
                let near = ray_aabb(lo, ld, q.lo - Vec3::splat(0.01), q.hi + Vec3::splat(0.01));
                // The local ray's parameter is the world distance (the edit's matrix is affine).
                if near.is_none_or(|t| best.is_some_and(|(b, _)| t > b)) {
                    continue;
                }
                let p = &scene.model.parts[q.part];
                // A textured part's triangle with all three corners below half alpha isn't drawn (`drawn_indices`).
                let cut = |v: u32| p.texture.is_some() && p.colors.get(v as usize).is_some_and(|c| c[3].min(1.0) < 0.5);
                for &t in &q.tris {
                    let Some(tri) = p.indices.get(t as usize * 3..t as usize * 3 + 3) else { continue };
                    if tri.iter().all(|&v| cut(v)) {
                        continue;
                    }
                    let (Some(a), Some(b), Some(c)) = (p.positions.get(tri[0] as usize), p.positions.get(tri[1] as usize), p.positions.get(tri[2] as usize)) else { continue };
                    if let Some(h) = ray_triangle(lo, ld, Vec3::from(*a), Vec3::from(*b), Vec3::from(*c)) {
                        let world = to.transform_point3(lo + ld * h);
                        take(&mut best, (world - o).length(), Sel::Scenery(q.key));
                    }
                }
            }
        }
        let shift = ed.test_shift || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        match best {
            // Shift+click picks another thing to go with the first, or lets one go.
            Some((_, sel)) if shift => {
                if ed.selected == Some(sel) {
                    ed.selected = ed.also.pop();
                } else if let Some(i) = ed.also.iter().position(|s| *s == sel) {
                    ed.also.remove(i);
                } else if ed.selected.is_some() {
                    ed.also.push(sel);
                    let n = ed.also.len() + 1;
                    ed.say(format!("{n} things picked; they move together"));
                } else {
                    ed.selected = Some(sel);
                }
            }
            Some((t, sel)) => {
                // A click on one of the things picked keeps them all, with it first; on anything else, picks it alone.
                if ed.selected != Some(sel) {
                    if let Some(i) = ed.also.iter().position(|s| *s == sel) {
                        ed.also.remove(i);
                        if let Some(main) = ed.selected {
                            ed.also.push(main);
                        }
                    } else {
                        ed.also.clear();
                    }
                }
                ed.selected = Some(sel);
                let hit = o + d * t;
                let Some(start) = ed.place_of(play, sel) else { return };
                let forward = cam_t.forward().as_vec3();
                let normal = if ctrl { Vec3::new(forward.x, 0.0, forward.z).normalize_or(Vec3::Z) } else { Vec3::Y };
                let others = ed.others(play, sel);
                ed.drag = Some(Drag { sel, before: ed.edits.clone(), start, grab: hit, normal, vertical: ctrl, moved: false, others });
            }
            None if shift => {}
            None => {
                ed.selected = None;
                ed.also.clear();
                ed.drag = None;
            }
        }
        return;
    }
    if mouse.pressed(MouseButton::Left) {
        let Some(drag) = ed.drag.as_ref() else { return };
        let denom = d.dot(drag.normal);
        if denom.abs() < 1e-6 {
            return;
        }
        let t = (drag.grab - o).dot(drag.normal) / denom;
        if t <= 0.0 {
            return;
        }
        let delta = o + d * t - drag.grab;
        let step = if fine { 0.0 } else { 0.25 };
        let mut p = drag.start;
        // The move snaps (not the place: a level's own things stand off the grid, and a click must not move them).
        let moved_by = |v: f32| if step > 0.0 { snap(v, step) } else { v };
        if drag.vertical {
            p.at[1] = drag.start.at[1] + moved_by(delta.y);
        } else {
            for k in [0, 2] {
                p.at[k] = drag.start.at[k] + moved_by(delta[k]);
            }
        }
        let sel = drag.sel;
        // Nothing changes until it moves (a click picks).
        if p == drag.start && !drag.moved {
            return;
        }
        let shift = Mat4::from_translation(Vec3::from(p.at) - Vec3::from(drag.start.at));
        let others: Vec<(Sel, Place)> = drag.others.iter().map(|(s, q)| (*s, carried(q, shift))).collect();
        Editor::set_place(&mut ed.edits, sel, p);
        for (s, q) in others {
            Editor::set_place(&mut ed.edits, s, q);
        }
        if let Some(drag) = ed.drag.as_mut() {
            drag.moved = true;
        }
        // A scenery piece's scene is made again each time it is put in the world: a few times a second while it
        // is dragged (its outline follows the mouse).
        if ed.picked().iter().any(|s| matches!(s, Sel::Scenery(_))) && now - ed.last_apply < 0.2 {
            return;
        }
        ed.last_apply = now;
        let e = ed.applied();
        if play.world.pack == ed.pack {
            play.world.apply_edits(&e);
        }
        return;
    }
    if mouse.just_released(MouseButton::Left) {
        if let Some(drag) = ed.drag.take() {
            if drag.moved {
                ed.undo.push(drag.before);
                ed.redo.clear();
                ed.apply(play);
                ed.save_now();
            } else {
                // A click without a move changed nothing.
                ed.edits = drag.before;
            }
        }
    }
}

/// The panel's words and colours.
#[allow(clippy::too_many_arguments)]
pub fn editor_panel(
    mut ed: ResMut<Editor>,
    play: Option<Res<PlayState>>,
    mut title: Query<&mut Text, (With<EditorTitle>, Without<EditorPicked>, Without<EditorNote>, Without<EditorValue>, Without<EditorButtonText>, Without<EditorCounts>)>,
    mut count_text: Query<&mut Text, (With<EditorCounts>, Without<EditorTitle>, Without<EditorPicked>, Without<EditorNote>, Without<EditorValue>, Without<EditorButtonText>)>,
    mut picked: Query<&mut Text, (With<EditorPicked>, Without<EditorTitle>, Without<EditorNote>, Without<EditorValue>, Without<EditorButtonText>, Without<EditorCounts>)>,
    mut note: Query<&mut Text, (With<EditorNote>, Without<EditorTitle>, Without<EditorPicked>, Without<EditorValue>, Without<EditorButtonText>, Without<EditorCounts>)>,
    mut values: Query<(&mut Text, &EditorValue), (Without<EditorTitle>, Without<EditorPicked>, Without<EditorNote>, Without<EditorButtonText>, Without<EditorCounts>)>,
    mut labels: Query<(&mut Text, &EditorButtonText), (Without<EditorTitle>, Without<EditorPicked>, Without<EditorNote>, Without<EditorValue>, Without<EditorCounts>)>,
    mut rows: Query<(&Interaction, &EditorButton, &mut BackgroundColor)>,
) {
    if !ed.open {
        return;
    }
    let Some(play) = play else { return };
    let play = &play.play;
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    let counts = {
        let solids = ed.edits.pieces.values().filter(|p| matches!(p, Piece::Solid(_))).count();
        let objects = ed.edits.objects.len();
        let scenery = ed.edits.scenery.len();
        let skipped = if ed.skipped > 0 { format!("; {} unreadable lines left out", ed.skipped) } else { String::new() };
        format!("{objects} placed objects and {scenery} scenery pieces changed, {solids} solids{skipped}  ({})", path(ed.pack).display())
    };
    for mut t in &mut title {
        set(&mut t, format!("Level editor: world {}", ed.pack));
    }
    for mut t in &mut count_text {
        set(&mut t, counts.clone());
    }
    let place = ed.selected.and_then(|s| ed.place_of(play, s));
    for mut t in &mut picked {
        let more = if ed.also.is_empty() { String::new() } else { format!(", and {} more picked with it", ed.also.len()) };
        set(&mut t, ed.selected.map_or("Nothing picked: click something in the level".to_string(), |s| format!("{}{more}", ed.describe(s))));
    }
    for (mut t, v) in &mut values {
        let field = Field::ALL[v.0];
        let s = match (&ed.typing, place) {
            (Some((f, text)), _) if *f == field => format!("{text}_"),
            (_, Some(p)) => match field {
                Field::Turn(_) => format!("{:.1}", field.get(&p)),
                _ => format!("{:.2}", field.get(&p)),
            },
            _ => "-".to_string(),
        };
        set(&mut t, s);
    }
    for (mut t, b) in &mut labels {
        if b.0 == EditorButton::ShowHidden {
            let n = ed.hidden_count();
            set(&mut t, format!("Show hidden ({n}): {}", if ed.show_hidden { "on" } else { "off" }));
        }
    }
    for (i, b, mut bg) in &mut rows {
        let typing = matches!((b, &ed.typing), (EditorButton::Value(k), Some((f, _))) if Field::ALL[*k] == *f);
        let c = if typing { ROW_TYPING } else if *i != Interaction::None { ROW_HOVER } else { ROW };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    if ed.note_left <= 0.0 && !ed.note.is_empty() {
        ed.note.clear();
    }
    for mut t in &mut note {
        set(&mut t, ed.note.clone());
    }
}

/// The outlines: the picked thing in gold, the other solids faintly, hidden objects in red while shown.
pub fn editor_draw(ed: Res<Editor>, play: Option<Res<PlayState>>, mut gizmos: Gizmos) {
    if !ed.open {
        return;
    }
    let Some(play) = play else { return };
    let play = &play.play;
    let edges = |g: &mut Gizmos, corners: [Vec3; 8], color: Color| {
        for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
            g.line(corners[a], corners[b], color);
        }
    };
    let box_corners = |b: &neopets_sim::contact::BoxShape| -> [Vec3; 8] {
        let o = Vec3::from(b.origin);
        let [v, a, c] = b.axes.map(Vec3::from);
        let [ev, ea, ec] = b.extents;
        std::array::from_fn(|k| o + a * if k & 1 != 0 { ea } else { 0.0 } + v * if k & 2 != 0 { ev } else { 0.0 } + c * if k & 4 != 0 { ec } else { 0.0 })
    };
    for (id, p) in &ed.edits.pieces {
        if let Piece::Solid(s) = p {
            let picked = ed.selected == Some(Sel::Piece(*id)) || ed.also.contains(&Sel::Piece(*id));
            let color = if picked { Color::srgb(1.0, 0.85, 0.3) } else { Color::srgba(1.0, 1.0, 1.0, 0.25) };
            if s.shape == Shape::Ramp {
                // The wedge's nine edges: the floor's four, the top back edge and the four that rise to it.
                let [w, h, d] = s.place.size;
                let c = |x: f32, y: f32, z: f32| Vec3::from(s.place.point([x, y, z]));
                let (fl, fr, bl, br, tl, tr) = (c(-w / 2.0, 0.0, -d / 2.0), c(w / 2.0, 0.0, -d / 2.0), c(-w / 2.0, 0.0, d / 2.0), c(w / 2.0, 0.0, d / 2.0), c(-w / 2.0, h, d / 2.0), c(w / 2.0, h, d / 2.0));
                for (a, b) in [(fl, fr), (bl, br), (fl, bl), (fr, br), (tl, tr), (fl, tl), (fr, tr), (bl, tl), (br, tr)] {
                    gizmos.line(a, b, color);
                }
            } else {
                for b in s.boxes() {
                    edges(&mut gizmos, box_corners(&b), color);
                }
            }
        }
    }
    let object_box = |i: u32| -> Option<[Vec3; 8]> {
        let m = Mat4::from_cols_array(&play.object_matrix(ed.pack, i as usize)?);
        let (lo, size) = play.world.objects.get(i as usize)?.as_ref()?.mesh_box?;
        Some(std::array::from_fn(|k| m.transform_point3(Vec3::new(lo[0] + if k & 1 != 0 { size[0] } else { 0.0 }, lo[1] + if k & 2 != 0 { size[1] } else { 0.0 }, lo[2] + if k & 4 != 0 { size[2] } else { 0.0 }))))
    };
    if ed.show_hidden {
        for (i, o) in &ed.edits.objects {
            if o.hidden {
                if let Some(c) = object_box(*i) {
                    edges(&mut gizmos, c, Color::srgb(1.0, 0.3, 0.3));
                }
            }
        }
    }
    for sel in ed.picked() {
        if let Sel::Object(i) = sel {
            if let Some(c) = object_box(i) {
                edges(&mut gizmos, c, Color::srgb(1.0, 0.85, 0.3));
            }
        }
    }
    // A scenery piece: its box where its edit puts it.
    let scenery_box = |k: SceneryKey| -> Option<[Vec3; 8]> {
        let q = ed.scenery_piece(k)?;
        let m = ed.edits.scenery.get(&k).and_then(|e| e.place).map_or(Mat4::IDENTITY, |p| q.delta(&p));
        let size = q.hi - q.lo;
        Some(std::array::from_fn(|c| m.transform_point3(q.lo + Vec3::new(if c & 1 != 0 { size.x } else { 0.0 }, if c & 2 != 0 { size.y } else { 0.0 }, if c & 4 != 0 { size.z } else { 0.0 }))))
    };
    if ed.show_hidden {
        for (k, o) in &ed.edits.scenery {
            if o.hidden {
                if let Some(c) = scenery_box(*k) {
                    edges(&mut gizmos, c, Color::srgb(1.0, 0.3, 0.3));
                }
            }
        }
    }
    for sel in ed.picked() {
        if let Sel::Scenery(k) = sel {
            if let Some(c) = scenery_box(k) {
                edges(&mut gizmos, c, Color::srgb(1.0, 0.85, 0.3));
            }
        }
    }
}

/// A user solid's drawn block (this build's own look: plain stone).
#[derive(Component)]
pub struct SolidPart;

/// The ramp's wedge in its own frame: from the front bottom edge (−Z) up to the full height at the back (+Z).
fn wedge(w: f32, h: f32, d: f32) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let (x, z) = (w / 2.0, d / 2.0);
    let (fl, fr, bl, br, tl, tr) = (Vec3::new(-x, 0.0, -z), Vec3::new(x, 0.0, -z), Vec3::new(-x, 0.0, z), Vec3::new(x, 0.0, z), Vec3::new(-x, h, z), Vec3::new(x, h, z));
    // Each face its own corners, so its normal is flat.
    let faces: [&[Vec3]; 5] = [&[fl, fr, tr, tl], &[bl, br, fr, fl], &[br, bl, tl, tr], &[fl, tl, bl], &[fr, br, tr]];
    let (mut pos, mut nor, mut uv, mut ix) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for f in faces {
        let n = (f[1] - f[0]).cross(f[2] - f[0]).normalize_or(Vec3::Y);
        let base = pos.len() as u32;
        for (k, p) in f.iter().enumerate() {
            pos.push(p.to_array());
            nor.push(n.to_array());
            uv.push([(k & 1) as f32, (k >> 1) as f32]);
        }
        ix.extend([base, base + 1, base + 2]);
        if f.len() == 4 {
            ix.extend([base, base + 2, base + 3]);
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(ix));
    m
}

/// The current world's solids, drawn in play as in the editor; built again whenever they change.
pub fn sync_solids(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    parts: Query<Entity, With<SolidPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut built: Local<(u32, Vec<Solid>)>,
    mut stone: Local<Option<Handle<StandardMaterial>>>,
) {
    let Some(play) = play else { return };
    let w = &play.play.world;
    if built.0 == w.pack && built.1 == w.user_solids {
        return;
    }
    *built = (w.pack, w.user_solids.clone());
    for e in &parts {
        commands.entity(e).despawn();
    }
    let stone = stone.get_or_insert_with(|| materials.add(StandardMaterial { base_color: Color::srgb(0.58, 0.56, 0.52), perceptual_roughness: 0.95, reflectance: 0.1, ..default() })).clone();
    for s in &w.user_solids {
        let [wd, h, d] = s.place.size;
        let rot = rotation(&s.place);
        let (mesh, at) = match s.shape {
            Shape::Ramp => (wedge(wd, h, d), Vec3::from(s.place.at)),
            _ => (Mesh::from(Cuboid::new(wd, h, d)), Vec3::from(s.place.point([0.0, h / 2.0, 0.0]))),
        };
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(stone.clone()), Transform::from_translation(at).with_rotation(rot), SolidPart));
    }
}

/// NEOPETS_EDITOR_TEST="9:at 0.5 0.6;9.2:down;9.6:at 0.55 0.6;10:up;11:wheel 1;12:box" (diagnostic): the editor's
/// mouse and buttons from a script, seconds after the start, for checks in a hidden window. `at u v` puts the cursor
/// at those fractions of the window, `down` and `up` press and release the left button, and `box`, `ramp`,
/// `wheel n`, `field k v` (the panel's number k, 0 to 8, set to v), `nudge k v` (v added to it), `delete`, `floor`,
/// `hidden` and `undo` do what the panel's buttons and the keys do; `shift` holds Shift down until the next `shift`.
pub fn editor_test(time: Res<Time<bevy::time::Real>>, mut mouse: ResMut<ButtonInput<MouseButton>>, mut ed: ResMut<Editor>, mut plan: Local<Option<Vec<(f32, String, bool)>>>) {
    let plan = plan.get_or_insert_with(|| {
        std::env::var("NEOPETS_EDITOR_TEST")
            .unwrap_or_default()
            .split(';')
            .filter_map(|w| {
                let (at, act) = w.split_once(':')?;
                Some((at.trim().parse().ok()?, act.trim().to_string(), false))
            })
            .collect()
    });
    if plan.is_empty() {
        return;
    }
    let now = time.elapsed_secs();
    for (at, act, done) in plan.iter_mut() {
        if *done || now < *at {
            continue;
        }
        *done = true;
        let words: Vec<&str> = act.split_whitespace().collect();
        match words.as_slice() {
            ["at", u, v] => {
                if let (Ok(u), Ok(v)) = (u.parse::<f32>(), v.parse::<f32>()) {
                    ed.test_cursor = Some(Vec2::new(u, v));
                }
            }
            // Bevy clears the just-pressed and just-released marks at the next frame's start.
            ["down"] => mouse.press(MouseButton::Left),
            ["up"] => mouse.release(MouseButton::Left),
            _ => ed.test_do.push(act.clone()),
        }
    }
}
