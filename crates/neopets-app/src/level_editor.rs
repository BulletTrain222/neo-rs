//! The level editor (docs/LEVEL-EDITOR.md; this build's own feature, the user's request of 2026-12-08, not the
//! original's). With dev mode on, Insert or the developer menu's row opens it on the world the hero is in: the game
//! pauses, the panels come up laid out as Unity's editor (`ui`: toolbar, Hierarchy, Inspector, Project), the camera
//! moves as Unity's scene view does and the mouse picks and moves the level's placed objects, the pieces of its
//! scenery mesh, the things added and the user's own solids. Every change is saved as it is made, to
//! private/levels/<pack>.txt (`neopets_sim::level_edit`), and read again whenever the world loads. `--no-edits` or
//! NEOPETS_NO_EDITS=1 leaves every edit out for a run, and a `--play-trace` run leaves them out unless
//! NEOPETS_LEVELS_DIR names a folder of test levels (traces, scenarios and report replays see the disc's levels).

use crate::dev_menu::{DevMenu, FreeCam};
use crate::orbit::Orbit;
use crate::PlayState;
use bevy::prelude::*;
use neopets_data::model::{MeshPart, ModelData};
use neopets_sim::prefab::{Copied, WorldFile};
use neopets_sim::terrain::{Brush, GroundTexture, Layer, Terrain};
use neopets_sim::level_edit::{NewLevel, NodeNext, Once, Op, QuestIs, Speaker, TalkWho, Test, Trigger, Action as EvAction, Added, Edits, Event, ObjectEdit, Path as WalkPath, Piece, Place, SceneryKey, Shape, Solid, Thing, PATH_POINTS};
use std::collections::HashMap;
use std::path::PathBuf;

/// The panels, laid out as Unity's editor (a child module, so it reaches the editor's own parts).
#[path = "editor_ui.rs"]
pub(crate) mod ui;

/// The play-test panel (docs/EDITOR-ROADMAP.md part 37; a child module too).
#[path = "test_panel.rs"]
pub(crate) mod test_panel;

/// The live link (docs/EDITOR-ROADMAP.md part 70): the MCP server talks to the open editor (a child module too).
#[path = "live_link.rs"]
pub(crate) mod live_link;

/// Changes to look at first (docs/EDITOR-ROADMAP.md part 85): a proposal shown over the world, and its panel (a child
/// module too).
#[path = "proposal_view.rs"]
pub(crate) mod proposal_view;

/// The quest map's page (docs/EDITOR-ROADMAP.md part 86, quest_map.rs): File > Quest map (a child module too).
#[path = "quest_map_view.rs"]
pub(crate) mod quest_map_view;

/// Where the next Play puts the hero (part 37): a spot and heading (Play here), or an entry point of the level (Play
/// from this point).
#[derive(Clone, Copy, Debug, PartialEq)]
enum PlayFrom {
    At([f32; 3], f32),
    Point(u32),
}

/// Where the edited levels are kept.
pub const FOLDER: &str = "private/levels";

/// The folder in use: NEOPETS_LEVELS_DIR names another (the scenario checks' own test levels).
pub fn folder() -> PathBuf {
    crate::envs::var_os("NEOPETS_LEVELS_DIR").map_or_else(|| PathBuf::from(FOLDER), PathBuf::from)
}

/// Whether edits are read at all: not with `--no-edits` or NEOPETS_NO_EDITS, and not in a `--play-trace` run (the
/// checks see the disc's levels) unless it names a folder of edits to try.
pub fn edits_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        let off = crate::envs::var_os("NEOPETS_NO_EDITS").is_some() || args.iter().any(|a| a == "--no-edits");
        let trace = args.iter().any(|a| a == "--play-trace");
        !off && (!trace || crate::envs::var_os("NEOPETS_LEVELS_DIR").is_some())
    })
}

/// A world's edit file.
pub fn path(pack: u32) -> PathBuf {
    folder().join(format!("{pack}.txt"))
}

/// A world's land file, beside its edit file: its terrain's heights (`neopets_sim::terrain::Terrain::to_bytes`).
pub fn land_path(pack: u32) -> PathBuf {
    folder().join(format!("{pack}.land"))
}

/// Online (docs/EDITOR-ROADMAP.md part 57): the host's level files while this computer plays in the host's game, in
/// place of its own (which are neither read nor written meanwhile; the files are kept here, in memory).
static RECEIVED: std::sync::RwLock<Option<std::sync::Arc<neopets_sim::level_edit::LevelFiles>>> = std::sync::RwLock::new(None);

/// The host's level files in use (a joiner in the host's game), if any.
pub fn received() -> Option<std::sync::Arc<neopets_sim::level_edit::LevelFiles>> {
    RECEIVED.read().ok().and_then(|r| r.clone())
}

/// The host's level files to play from now (a joiner's net.rs, once they have all come), or None: this computer's own
/// again (left the host's game).
pub fn set_received(files: Option<neopets_sim::level_edit::LevelFiles>) {
    if let Ok(mut r) = RECEIVED.write() {
        *r = files.map(std::sync::Arc::new);
    }
}

/// Whether world `pack` has a level file: the host's while this computer plays in its game, else its own.
pub fn has_level(pack: u32) -> bool {
    match received() {
        Some(r) => r.files.contains_key(&pack),
        None => path(pack).exists(),
    }
}

/// The level files a host sends its joiners (part 57): each world's level file and land file in the folder in use, by
/// pack (none with edits off); while this computer itself plays in a host's game, that host's.
pub fn bundle() -> neopets_sim::level_edit::LevelFiles {
    if let Some(r) = received() {
        return (*r).clone();
    }
    let mut out = neopets_sim::level_edit::LevelFiles::default();
    if !edits_on() {
        return out;
    }
    let Ok(dir) = std::fs::read_dir(folder()) else { return out };
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(pack) = name.strip_suffix(".txt").and_then(|n| n.parse::<u32>().ok()) else { continue };
        if out.files.len() >= neopets_sim::level_edit::LEVEL_FILES_MOST {
            warn!("more than {} level files: the rest aren't sent to joiners", out.files.len());
            break;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else { continue };
        out.files.insert(pack, (text, std::fs::read(land_path(pack)).ok()));
    }
    out
}

/// A world's saved edits and how many lines couldn't be read (none when edits are off or there is no file). While this
/// computer plays in a host's game, the host's (part 57).
pub fn read(pack: u32) -> (Edits, usize) {
    if let Some(r) = received() {
        let Some((text, land)) = r.files.get(&pack) else { return (Edits::default(), 0) };
        let (mut edits, errors) = Edits::parse(text);
        let mut bad = errors.len();
        if let (Some(t), Some(bytes)) = (edits.terrain.as_mut(), land.as_ref()) {
            if let Err(e) = t.read_bytes(bytes) {
                warn!("the host's land file of {pack}: {e}; the terrain is flat");
                bad += 1;
            }
        }
        return (edits, bad);
    }
    if !edits_on() {
        return (Edits::default(), 0);
    }
    match std::fs::read_to_string(path(pack)) {
        Ok(text) => {
            let (mut edits, errors) = Edits::parse(&text);
            for e in &errors {
                warn!("{} line {}: {}", path(pack).display(), e.line, e.message);
            }
            let mut bad = errors.len();
            // The terrain's heights: none (flat) when there is no land file.
            if let (Some(t), Ok(bytes)) = (edits.terrain.as_mut(), std::fs::read(land_path(pack))) {
                if let Err(e) = t.read_bytes(&bytes) {
                    warn!("{}: {e}; the terrain is flat", land_path(pack).display());
                    bad += 1;
                }
            }
            (edits, bad)
        }
        Err(_) => (Edits::default(), 0),
    }
}

/// A world's saved edits, for the world's load. The Whinny races mod's racetrack is built in code (play/race.rs),
/// and its way in is added to Meridell's while the mod is on.
pub fn stored(pack: u32) -> Edits {
    if pack == crate::play::race::RACE_WORLD {
        // The Crokabek Shoot's path, line and sign (play/gallery.rs), on the mod's racetrack or the user's copy.
        let mut e = racetrack_edits();
        crate::play::gallery::add_gallery(pack, &mut e);
        return e;
    }
    let mut e = read(pack).0;
    crate::play::race::add_way_in(pack, &mut e);
    e
}

/// The Whinny races mod's racetrack (built in code, play/race.rs) with the World settings changed in the editor (its
/// name, ground, sky, music, light and haze), kept in its file (report 381: its Music went back to Meridell's when the
/// editor opened again). Once the user has changed more than those, the file holds the whole world as the user left
/// it, which is the racetrack from then on (user report 396, "I want the ability to save the world and close the game
/// then be able to play the same world with edits"); taking the file away brings the code's back.
pub(crate) fn racetrack_edits() -> Edits {
    let file = read(crate::play::race::RACE_WORLD).0;
    if racetrack_own(&file) {
        return file;
    }
    let mut e = crate::play::race::world_edits();
    if let Some(level) = file.level {
        e.level = Some(level);
    }
    e
}

/// Whether a racetrack file is the user's own copy of the whole world (anything besides its `level` line).
fn racetrack_own(file: &Edits) -> bool {
    Edits { level: None, ..file.clone() } != Edits::default()
}

/// Whether the racetrack's edits differ from the code's in more than its World settings, so that the whole world is
/// saved (report 396).
fn racetrack_whole(edits: &Edits, code: &Edits) -> bool {
    Edits { level: None, ..edits.clone() } != Edits { level: None, ..code.clone() }
}

/// Writes a world's edits (through a temporary file, so a crash can't leave half a file); no edits removes the file.
/// Nothing is written while this computer plays the host's levels (part 57).
pub(crate) fn save(pack: u32, edits: &Edits) -> Result<(), String> {
    if received().is_some() {
        return Err("this computer is in the host's game, whose levels are the host's: nothing is saved here".into());
    }
    let file = path(pack);
    // The Whinny races mod's racetrack is built in code (play/race.rs): while the rest is the code's its file keeps
    // only its World settings, and only while they differ from the code's (`racetrack_edits`); once the rest differs
    // the whole world is saved, as any world of the user's (report 396).
    let code = (pack == crate::play::race::RACE_WORLD).then(crate::play::race::world_edits);
    if let Some(code) = code.filter(|c| !racetrack_whole(edits, c)) {
        if edits.level == code.level {
            return match std::fs::remove_file(&file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            };
        }
        let kept = Edits { level: edits.level.clone(), ..Edits::default() };
        std::fs::create_dir_all(folder()).map_err(|e| e.to_string())?;
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, kept.write()).map_err(|e| e.to_string())?;
        return std::fs::rename(&tmp, &file).map_err(|e| e.to_string());
    }
    let gone = |f: &std::path::Path| match std::fs::remove_file(f) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    };
    // The land file goes with its terrain.
    if edits.terrain.is_none() {
        gone(&land_path(pack))?;
    }
    if edits.is_empty() {
        return gone(&file);
    }
    std::fs::create_dir_all(folder()).map_err(|e| e.to_string())?;
    if let Some(t) = &edits.terrain {
        let tmp = land_path(pack).with_extension("landtmp");
        std::fs::write(&tmp, t.to_bytes()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, land_path(pack)).map_err(|e| e.to_string())?;
    }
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
pub(crate) fn moved_part(p: &MeshPart, tris: &[u32], m: Mat4) -> MeshPart {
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
    /// Point k of the walking path with this id.
    PathPoint(u32, usize),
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
}

fn wrap_degrees(v: f32) -> f32 {
    let w = (v + 180.0).rem_euclid(360.0) - 180.0;
    if (w - -180.0).abs() < 1e-4 { 180.0 } else { w }
}

fn snap(v: f32, step: f32) -> f32 {
    (v / step).round() * step
}

/// The grid (docs/EDITOR-ROADMAP.md part 29; this build's own, as Unity's): the step moves snap to, the step turns
/// snap to, whether they snap without Ctrl (Ctrl then lets them go free; with it off Ctrl snaps), and whether the
/// grid is drawn. Kept in the editor's settings file (`grid_step 1`, `grid_angle 15`, `grid_snap on`, `grid_shown on`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GridSet {
    pub(crate) step: f32,
    pub(crate) angle: f32,
    pub(crate) snap: bool,
    pub(crate) shown: bool,
}

impl Default for GridSet {
    fn default() -> Self {
        GridSet { step: 1.0, angle: 15.0, snap: false, shown: false }
    }
}

/// The steps the scene bar's buttons go through.
pub(crate) const GRID_STEPS: [f32; 7] = [0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0];
pub(crate) const ANGLE_STEPS: [f32; 5] = [5.0, 15.0, 30.0, 45.0, 90.0];

impl GridSet {
    /// Its lines in a settings file (others are not its own); what a line doesn't give is the default.
    pub(crate) fn read(text: &str) -> GridSet {
        let mut g = GridSet::default();
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            let on = |v: &str| v == "on";
            match w.as_slice() {
                ["grid_step", v] => g.step = v.parse::<f32>().ok().filter(|v| (0.01..=100.0).contains(v)).unwrap_or(g.step),
                ["grid_angle", v] => g.angle = v.parse::<f32>().ok().filter(|v| (1.0..=180.0).contains(v)).unwrap_or(g.angle),
                ["grid_snap", v] => g.snap = on(v),
                ["grid_shown", v] => g.shown = on(v),
                _ => {}
            }
        }
        g
    }

    /// A settings file with these lines: its other lines kept as they were, these after them.
    pub(crate) fn into_text(self, old: &str) -> String {
        let mut s = String::new();
        for line in old.lines().filter(|l| !l.trim_start().starts_with("grid_")) {
            s.push_str(line);
            s.push('\n');
        }
        if s.is_empty() {
            s.push_str("# The level editor's own settings (this build's, not the game's).\n");
        }
        let on = |b: bool| if b { "on" } else { "off" };
        s += &format!("grid_step {}\ngrid_angle {}\ngrid_snap {}\ngrid_shown {}\n", self.step, self.angle, on(self.snap), on(self.shown));
        s
    }

    /// The next of `steps` after `v` (round to the first).
    pub(crate) fn next(steps: &[f32], v: f32) -> f32 {
        steps.iter().copied().find(|s| *s > v + 1e-4).unwrap_or(steps[0])
    }

    /// The step before `v` (report 383: the button's right click), round from the first to the last.
    pub(crate) fn prev(steps: &[f32], v: f32) -> f32 {
        steps.iter().copied().rev().find(|s| *s < v - 1e-4).unwrap_or(steps[steps.len() - 1])
    }
}

/// Whether this run is a test's (a level script or NEOPETS_EDITOR_TEST): the user's settings are neither read nor
/// written.
pub(crate) fn scripted() -> bool {
    crate::envs::var_os("NEOPETS_EDITOR_SCRIPT").is_some() || crate::envs::var_os("NEOPETS_EDITOR_TEST").is_some()
}

/// The grid's settings written to the settings file (a button of the scene bar changed them).
pub(crate) fn save_grid(ed: &Editor) {
    if scripted() {
        return;
    }
    let file = crate::level_add::SETTINGS_FILE;
    let old = std::fs::read_to_string(file).unwrap_or_default();
    let _ = std::fs::create_dir_all("private").and_then(|_| std::fs::write(file, ed.grid.into_text(&old)));
}

/// The kinds of piece the Layers hide (part 43): the settings file's `layers_hidden WORD...` line (the words
/// `level_edit::layer_word` gives).
pub(crate) fn read_layers(text: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for line in text.lines() {
        let mut w = line.split_whitespace();
        if w.next() == Some("layers_hidden") {
            out.extend(w.map(str::to_string));
        }
    }
    out
}

/// A settings file with the Layers' line: its other lines kept as they were, this one after them (none when every
/// kind is shown).
pub(crate) fn layers_text(old: &str, hidden: &std::collections::BTreeSet<String>) -> String {
    let mut s = String::new();
    for line in old.lines().filter(|l| l.split_whitespace().next() != Some("layers_hidden")) {
        s.push_str(line);
        s.push('\n');
    }
    if s.is_empty() {
        s.push_str("# The level editor's own settings (this build's, not the game's).\n");
    }
    if !hidden.is_empty() {
        s += &format!("layers_hidden {}\n", hidden.iter().cloned().collect::<Vec<_>>().join(" "));
    }
    s
}

/// A kind of piece shown or hidden in the editor's view (the Layers, part 43; not the file's, so no undo), kept for
/// the next run.
pub(crate) fn set_layer(ed: &mut Editor, play: &mut crate::play::Play, word: &str, hide: bool) {
    let changed = if hide { ed.layers_hidden.insert(word.to_string()) } else { ed.layers_hidden.remove(word) };
    if !changed {
        return;
    }
    ed.apply(play);
    if !scripted() {
        let file = crate::level_add::SETTINGS_FILE;
        let old = std::fs::read_to_string(file).unwrap_or_default();
        let _ = std::fs::create_dir_all("private").and_then(|_| std::fs::write(file, layers_text(&old, &ed.layers_hidden)));
    }
    let n = ed.edits.pieces.values().filter(|p| neopets_sim::level_edit::layer_word(p) == word).count();
    ed.say(format!("{} {word} {}: {} in the editor's view (the game has them all)", n, if n == 1 { "piece" } else { "pieces" }, if hide { "hidden" } else { "shown" }));
}

/// How far a move of `t` along `axis` goes on the grid: one along a world axis puts the thing's own point (`start`)
/// on a grid line; one along a turned axis goes a whole number of steps.
fn grid_move(start: Vec3, axis: Vec3, t: f32, step: f32) -> f32 {
    if axis.abs().max_element() > 0.9999 {
        let s0 = start.dot(axis);
        snap(s0 + t, step) - s0
    } else {
        snap(t, step)
    }
}

/// What the measuring tool says of a line from `a` to `b`.
pub(crate) fn measure_text(a: Vec3, b: Vec3) -> String {
    let d = b - a;
    format!(
        "Measured {}: across the ground {}, up {} (x {}, y {}, z {})",
        round2(d.length()),
        round2(Vec2::new(d.x, d.z).length()),
        round2(d.y),
        round2(d.x),
        round2(d.y),
        round2(d.z)
    )
}

fn round2(v: f32) -> f32 {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 { 0.0 } else { r }
}

/// The handles' tool, as in Unity: Q the hand (no handles; the left button pans the view), W moves, E turns, R sizes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool {
    Hand,
    #[default]
    Move,
    Rotate,
    Scale,
}

/// A part of the handles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Grip {
    /// An arrow: moves along its axis.
    Axis(usize),
    /// A square: moves across the plane its axis stands out of.
    Plane(usize),
    /// A ring: turns about its axis.
    Ring(usize),
    /// A cube on an arrow's end: sizes along its axis.
    Size(usize),
    /// The middle cube: sizes along all three.
    SizeAll,
}

/// Where the handles stand: their middle, their three axes (unit), their length (world units) and how many pixels
/// a world unit is there on the screen.
#[derive(Clone, Copy)]
struct Frame {
    o: Vec3,
    axes: [Vec3; 3],
    len: f32,
    px: f32,
}

/// An event area's outline: Unity's trigger green.
const EVENT_COLOR: Color = Color::srgb(0.55, 0.95, 0.50);

/// The handles' colours: X red, Y green, Z blue, and the one under the mouse yellow.
const AXIS_COLOR: [Color; 3] = [Color::srgb(0.95, 0.25, 0.25), Color::srgb(0.40, 0.90, 0.30), Color::srgb(0.30, 0.55, 1.0)];
const LIT: Color = Color::srgb(1.0, 0.92, 0.2);

/// A drag of the picked things by a handle.
struct Drag {
    sel: Sel,
    before: Edits,
    start: Place,
    /// The others picked with it and where they started.
    others: Vec<(Sel, Place)>,
    /// The handle held (always a handle now; a press on the thing itself picks it, or drags out a box).
    handle: Grip,
    on_handle: bool,
    /// The handles as they stood when it started.
    frame: Frame,
    /// Where it started: the point grabbed on the plane it moves across, or (in x) how far along its axis.
    grab: Vec3,
    cursor0: Vec2,
    /// A ring's way round on the screen where it was grabbed.
    tangent: Vec2,
    moved: bool,
}

/// How far a point is from a line between two points (on the screen).
fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}

/// Whether a point is inside a four-cornered shape that doesn't bend inwards (on the screen).
fn in_quad(p: Vec2, q: [Vec2; 4]) -> bool {
    let mut sign = 0.0f32;
    for i in 0..4 {
        let c = (q[(i + 1) % 4] - q[i]).perp_dot(p - q[i]);
        if c.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = c.signum();
        } else if c.signum() != sign {
            return false;
        }
    }
    true
}

/// Where along the line through `o` with unit direction `a` the ray (`ro`, `rd`) passes nearest, unless it runs
/// along it.
fn line_param(o: Vec3, a: Vec3, ro: Vec3, rd: Vec3) -> Option<f32> {
    let w = o - ro;
    let b = a.dot(rd);
    let denom = 1.0 - b * b;
    if denom < 1e-4 {
        return None;
    }
    Some((b * rd.dot(w) - a.dot(w)) / denom)
}

/// The square that moves across the plane axis `k` stands out of, on the sides of the other two that face the
/// camera (as Unity has it).
fn plane_corners(f: &Frame, k: usize, camera: Vec3) -> [Vec3; 4] {
    let toward = |a: Vec3| if (camera - f.o).dot(a) >= 0.0 { a } else { -a };
    let (u, v) = (toward(f.axes[(k + 1) % 3]) * f.len, toward(f.axes[(k + 2) % 3]) * f.len);
    [(0.15, 0.15), (0.4, 0.15), (0.4, 0.4), (0.15, 0.4)].map(|(s, t)| f.o + u * s + v * t)
}

/// Unrounded moves kept to hundredths, snapped ones (Ctrl) to `step`.
fn tidy(v: f32, snapped: bool, step: f32) -> f32 {
    if snapped { snap(v, step) } else { (v * 100.0).round() / 100.0 }
}

#[derive(Resource, Default)]
pub struct Editor {
    /// The Timeline (part 31, editor_ui's `timeline`).
    pub(crate) tl: ui::timeline::Tl,
    /// Time not yet given to the music controller while the editor is open (report 381; `editor_keys`).
    music_clock: f32,
    /// The flag browser (part 49, editor_ui's `flags_panel`).
    pub(crate) fl: ui::flags_panel::Fl,
    /// The proposal shown over the world (part 85, `proposal_view`).
    pub(crate) proposal: proposal_view::Shown,
    /// The Quest map page (part 86, `quest_map_view`; kept when another world is opened).
    pub(crate) quest_map: quest_map_view::Page,
    /// The animation being tried in the view (an Inspector Try box): whose (None the hero), which, what was picked
    /// then (it stops when that changes) and the hero's animation before it.
    anim_try: Option<(Option<u32>, u32, Option<Sel>, u32)>,
    pub open: bool,
    pub(crate) pack: u32,
    edits: Edits,
    undo: Vec<Edits>,
    redo: Vec<Edits>,
    selected: Option<Sel>,
    /// The others picked with it (Shift+click), moved, turned and hidden with it.
    also: Vec<Sel>,
    drag: Option<Drag>,
    /// The game speed to put back on leaving.
    speed: usize,
    /// A number being typed into a field, and whether it is still the number it started as (the first key replaces it,
    /// as Unity has it all chosen).
    typing: Option<(Field, String)>,
    fresh: bool,
    /// One of the picked event area's values being typed (`ui::EvField`; a number, or an action's words), the same way.
    pub(crate) ev_typing: Option<(ui::EvField, String)>,
    /// A message under the panel, and the seconds it has left.
    note: String,
    note_left: f32,
    /// Hidden objects drawn (outlined in red) so they can be picked and shown again.
    show_hidden: bool,
    /// Lines of the file that couldn't be read when it was opened.
    skipped: usize,
    /// The panel's Leave button was pressed.
    leave: bool,
    /// Open again on the next frame (after a new world was made and entered).
    pub(crate) reopen: bool,
    /// NEOPETS_EDITOR_TEST's cursor (fractions of the window) and its actions for this frame.
    test_cursor: Option<Vec2>,
    pub(crate) test_do: Vec<String>,
    /// The first world whose text the Project has read (a new Line action's world when the level names none).
    pub(crate) line_world: Option<u32>,
    /// NEOPETS_EDITOR_TEST's Shift key, held between `shift` actions.
    test_shift: bool,
    /// The world's scene model as the disc builds it (`SceneStore`), for its scenery pieces.
    scene: Option<std::sync::Arc<SceneModel>>,
    /// When a dragged scenery piece was last put in the world (seconds): the scene is made again each time, so
    /// not every frame.
    last_apply: f32,
    /// The grid and its snapping (part 29), whether it has been read from the settings file, and the measuring tool
    /// (M): on, its first end and its second (none while it follows the mouse), and the floor under the mouse.
    pub(crate) grid: GridSet,
    grid_read: bool,
    pub(crate) measuring: bool,
    pub(crate) measure: Option<(Vec3, Option<Vec3>)>,
    measure_hover: Option<Vec3>,
    /// The terrain brush (part 32), the stroke being sculpted and where the brush is on the land under the mouse.
    pub(crate) sculpt: Sculpt,
    stroke: Option<Stroke>,
    sculpt_hover: Option<Vec3>,
    /// The plant brush (part 36), the stroke being painted, where the brush is on the ground under the mouse, and
    /// the dabs' count (each dab's plants come from it).
    pub(crate) planting: PlantPaint,
    plant_stroke: Option<PlantStroke>,
    plant_hover: Option<Vec3>,
    plant_seed: u32,
    /// The texture brush (part 40), the stroke being painted (the edits before it: one undo step) and where the brush
    /// is on the land under the mouse.
    pub(crate) texturing: TexturePaint,
    texture_stroke: Option<Edits>,
    texture_hover: Option<Vec3>,
    /// The Effects folder's last effect (part 38; the + menu's Effect places it), and the clock of the effects'
    /// preview while the editor is up.
    pub(crate) effect_pick: Option<i32>,
    fx_clock: f32,
    /// The user's own names for the game's sounds (part 41), by sound bank and cue, kept in `sound_names_path`
    /// (theirs, not the game's); read when the editor first opens.
    pub(crate) sound_names: std::collections::BTreeMap<(u32, u32), String>,
    sound_names_read: bool,
    /// The names were read or changed: the Project panel's Sounds folder names its tiles again.
    pub(crate) sound_names_changed: bool,
    /// A prefab or a world file was written (part 33): the Project panel reads its folders again.
    pub(crate) prefabs_changed: bool,
    /// Report 405: the Inspector's Favourite button was pressed for this thing; the Project panel (`level_add`), which
    /// keeps the favourites, puts it in Favourites or takes it out.
    pub(crate) favourite_ask: Option<Thing>,
    /// Part 64: the world as it was last saved (File > Save, Ctrl+S) or as the editor found it: its level text and
    /// its land, which File > Revert to saved goes back to and `unsaved` is measured against.
    pub(crate) saved: Option<(String, Option<Vec<u8>>)>,
    /// Part 64: whether the world has changed since `saved` (the Hierarchy's * and the status line say so).
    pub(crate) unsaved: bool,
    /// Part 64: the worlds a version was kept of as the editor first opened them in this run (carried across its
    /// openings).
    pub(crate) opened: std::collections::HashSet<u32>,
    /// Bug report 406: each world's undo and redo steps as the editor last closed on it in this run (carried across its
    /// openings; also kept in the levels folder, `history_folder`).
    kept: HashMap<u32, Kept>,
    /// Part 64: a Project folder to show (the File menu's Open world, Saved versions and Import), taken up by the
    /// Project panel (`level_add`).
    pub(crate) folder_ask: Option<&'static str>,
    /// Part 64: the Project panel's Worlds folders to be read again (a world made or saved).
    pub(crate) worlds_changed: bool,
    /// The Project panel's Stamp is on (part 44): its clicks in the view place its thing (`level_add`), so the view
    /// picks nothing.
    pub(crate) stamping: bool,
    /// The handles' tool, whether they follow the picked thing's own axes (X) and the one under the mouse.
    tool: Tool,
    local: bool,
    hover: Option<Grip>,
    /// A search box has the keys (the Hierarchy's or the Project's; the editor's keys wait).
    pub(crate) search: Option<ui::Search>,
    /// The search box's whole text is picked (a double click on it, or Ctrl+A), so the next key takes it all, and when
    /// a held Backspace deletes again (report 380; `ui::search_keys`).
    pub(crate) search_all: bool,
    pub(crate) search_back: Option<f32>,
    /// The Hierarchy's groups (docs/EDITOR-ROADMAP.md part 43, as Unity's): the group picked (its row clicked; its
    /// pieces are picked with it), the groups folded shut (the editor's own, not the file's), and the kinds of piece the
    /// Layers hide in the view (kept in the editor's settings file, `layers_hidden`).
    pub(crate) group: Option<u32>,
    pub(crate) shut: std::collections::BTreeSet<u32>,
    /// The Hierarchy's rows of the world's own things (the user's words of 2026-12-10, "when I use the editor in a
    /// original world it doesn't show everything in the hierarchy"): its placed objects, its characters and its
    /// scenery pieces, each folded the other way from how it starts (`ui::own_shut`).
    pub(crate) own_fold: [bool; 3],
    pub(crate) layers_hidden: std::collections::BTreeSet<String>,
    /// The handles on the picked thing's own point (Unity's Pivot, Z) rather than its middle (Center).
    pivot: bool,
    /// How far ahead of the camera the view turns about (Alt and the left button), set by F and the wheel.
    view_dist: f32,
    /// A left button press in the view: where, and what was under it (picked on the release, unless the mouse drags
    /// a box out first).
    press: Option<(Vec2, Option<Sel>)>,
    /// The box being dragged out to pick what is in it (its corners on the screen).
    marquee: Option<(Vec2, Vec2)>,
    /// The camera as Play left it and the world it was in, to come back to (Ctrl+P), and how long the note about it
    /// stays up.
    played: Option<(u32, FreeCam)>,
    hint_left: f32,
    /// Where the next Play puts the hero (Play here, Play from this point; part 37).
    play_from: Option<PlayFrom>,
    /// Play was pressed: the editor leaves and the game runs.
    go_play: bool,
    /// The controls' help is up (F1).
    help: bool,
    /// The boxes of the added models read so far, in their own frames, by (pack, object) (`added_view`).
    pub models: HashMap<(u32, u32), (Vec3, Vec3)>,
    /// Likewise the scenery copies', by what they show.
    pub scenery_models: HashMap<crate::added_view::Look, (Vec3, Vec3)>,
    /// The picked thing's name as the Inspector showed it when renaming began (left as it was, it stays unnamed).
    pub(crate) name_was: String,
    /// Each piece's id written over it in the view (the scene bar's Piece ids; a script's `ids on`).
    pub(crate) show_ids: bool,
    /// The world's navigation meshes drawn in the view (part 42; the scene bar's Nav; a script's `nav on`).
    pub(crate) nav_shown: bool,
    /// When the file was last written or read here, and the seconds to the next look at it (a change by another
    /// program has it read again).
    file_time: Option<std::time::SystemTime>,
    file_check: f32,
    /// Part 56 (building kits): the added models and scenery copies read so far that are kit pieces, by what they show,
    /// with their kinds (`added_view::Source::kit`); and kit snapping turned off (the Inspector's Kit, a script's `kit
    /// snap off`).
    pub(crate) kit_kinds: HashMap<crate::added_view::Look, neopets_sim::kit::KitKind>,
    /// Report 405: the kit pieces the Project panel's Kits folder found in every world (`level_add`), so the level's
    /// own pieces are known as kit pieces too (the Inspector's Kit row, and a copy of one made solid by its box).
    pub(crate) panel_kits: HashMap<crate::added_view::Look, neopets_sim::kit::KitKind>,
    pub(crate) kit_free: bool,
}

/// A place moved by `d`, its numbers kept to thousandths.
fn shifted(mut p: Place, d: Vec3) -> Place {
    for k in 0..3 {
        p.at[k] = ((p.at[k] + d[k]) * 1000.0).round() / 1000.0;
    }
    p
}

impl Editor {
    pub(crate) fn say(&mut self, text: impl Into<String>) {
        self.note = text.into();
        self.note_left = 4.0;
    }

    /// A search, a number or an event's value has the keys (the editor's own keys and the camera's wait).
    pub(crate) fn keys_taken(&self) -> bool {
        self.search.is_some() || self.typing.is_some() || self.ev_typing.is_some()
    }

    /// The edits as the world should have them: with hidden objects shown while `show_hidden` is on.
    fn applied(&self) -> Edits {
        let mut e = self.edits.clone();
        // The Whinny races mod's way in stays while Meridell is edited (it is not the user's, so it isn't saved).
        crate::play::race::add_way_in(self.pack, &mut e);
        // So do the Crokabek Shoot's pieces in the racetrack (play/gallery.rs).
        crate::play::gallery::add_gallery(self.pack, &mut e);
        if self.show_hidden {
            for o in e.objects.values_mut().chain(e.scenery.values_mut()) {
                o.hidden = false;
            }
            for p in e.pieces.values_mut() {
                if let Piece::Added(a) = p {
                    a.hidden = false;
                }
            }
        }
        // Part 43: what the editor's view hides (a piece's own hide, a group's, its kind's layer) is left out of the
        // world while the editor is up; it is put back when the editor closes, so the game has it.
        if self.open {
            e.pieces.retain(|id, _| !self.unseen(*id));
        }
        e
    }

    /// Whether the editor's view leaves piece `id` out (part 43): its own hide, a group's it is in, or its kind's layer.
    pub(crate) fn unseen(&self, id: u32) -> bool {
        self.edits.hidden_in_view(id) || (!self.layers_hidden.is_empty() && self.edits.pieces.get(&id).is_some_and(|p| self.layers_hidden.contains(neopets_sim::level_edit::layer_word(p))))
    }

    /// Part 69 (pictures for AIs, ai_pics.rs): the level as the editor has it now, and a piece's middle and how far
    /// its corners reach from it (as F frames it).
    pub(crate) fn level(&self) -> &Edits {
        &self.edits
    }

    pub(crate) fn piece_reach(&self, play: &crate::play::Play, id: u32) -> Option<(Vec3, f32)> {
        self.bounds(play, Sel::Piece(id))
    }

    /// Whether the Scene view picks piece `id` and its handles move it (part 43): it is drawn there and not locked.
    pub(crate) fn pickable(&self, id: u32) -> bool {
        !self.unseen(id) && !self.edits.locked_in_view(id)
    }

    /// Whether the handles move a thing picked: the level's own always, a piece when the Scene view may pick it.
    fn movable(&self, sel: Sel) -> bool {
        match sel {
            Sel::Piece(id) | Sel::PathPoint(id, _) => self.pickable(id),
            Sel::Object(_) | Sel::Scenery(_) => true,
        }
    }

    /// An added thing's box: its frame and its low and high corners there. A model's is its points' box under its
    /// place (a unit box until it has been read); a character's and an item's stand on their place, turned with it.
    fn added_box(&self, a: &Added) -> (Mat4, Vec3, Vec3) {
        let upright = Mat4::from_translation(Vec3::from(a.place.at)) * Mat4::from_rotation_y(a.place.turn[0].to_radians());
        match a.thing {
            Thing::Model { pack, object } => match self.models.get(&(pack, object)) {
                Some(&(lo, hi)) => (Mat4::from_cols_array(&a.place.matrix()), lo, hi),
                None => (Mat4::from_cols_array(&a.place.matrix()), Vec3::splat(-0.5), Vec3::splat(0.5)),
            },
            Thing::Character { .. } => (upright, Vec3::new(-0.8, 0.0, -0.8), Vec3::new(0.8, 3.0, 0.8)),
            Thing::Item { .. } => (upright, Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.5)),
            Thing::Scenery { .. } | Thing::SceneryNear { .. } => match crate::added_view::Look::of(&a.thing).and_then(|l| self.scenery_models.get(&l)) {
                Some(&(lo, hi)) => (Mat4::from_cols_array(&a.place.matrix()), lo, hi),
                None => (Mat4::from_cols_array(&a.place.matrix()), Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.5)),
            },
        }
    }

    fn added(&self, id: u32) -> Option<&Added> {
        match self.edits.pieces.get(&id)? {
            Piece::Added(a) => Some(a),
            _ => None,
        }
    }

    /// What kind of kit piece an added thing is (part 56), once its look has been read.
    pub(crate) fn kit_kind(&self, a: &Added) -> Option<neopets_sim::kit::KitKind> {
        self.kit_kind_of(&a.thing)
    }

    /// What kind of kit piece a thing is (part 56), once its look has been read.
    pub(crate) fn kit_kind_of(&self, t: &Thing) -> Option<neopets_sim::kit::KitKind> {
        crate::added_view::Look::of(t).and_then(|l| self.kit_kinds.get(&l).or_else(|| self.panel_kits.get(&l)).copied())
    }

    /// Report 405: a picked thing as the Project panel's folders hold it: an added model's, character's, item's or
    /// scenery copy's own thing, or the level's own placed object or scenery piece as a model or scenery piece of the
    /// world it is of. None for anything else (an object with no model, a solid, an event...).
    fn thing_of(&self, play: &crate::play::Play, sel: Sel) -> Option<Thing> {
        match sel {
            Sel::Object(i) => play.world.objects.get(i as usize)?.as_ref()?.tree.is_some().then_some(Thing::Model { pack: play.world.pack, object: i }),
            Sel::Scenery(k) => self.scenery_piece(k).map(|_| Thing::Scenery { pack: play.world.pack, tree: k.tree, leaf: k.leaf, piece: k.piece }),
            Sel::Piece(id) => self.added(id).map(|a| a.thing.clone()),
            Sel::PathPoint(..) => None,
        }
    }

    /// Report 405: a copy of the level's own placed object or scenery piece as one of the user's added pieces, where
    /// it stands now, its look only. A kit piece of the scenery is solid by its box, as one put in from the Project
    /// panel; a model keeps its own walls and floors. Its box is noted so the copy has it at once.
    fn copy_of_original(&mut self, play: &crate::play::Play, sel: Sel) -> Option<Added> {
        if !matches!(sel, Sel::Object(_) | Sel::Scenery(_)) {
            return None;
        }
        let thing = self.thing_of(play, sel)?;
        let place = self.place_of(play, sel)?;
        match (sel, &thing) {
            (Sel::Object(i), &Thing::Model { pack, object }) => {
                if let Some((lo, size)) = play.world.objects.get(i as usize).and_then(|o| o.as_ref()).and_then(|o| o.mesh_box) {
                    self.models.entry((pack, object)).or_insert((Vec3::from(lo), Vec3::from(lo) + Vec3::from(size)));
                }
            }
            (Sel::Scenery(k), _) => {
                if let (Some(q), Some(look)) = (self.scenery_piece(k), crate::added_view::Look::of(&thing)) {
                    let b = (q.lo - q.pivot(), q.hi - q.pivot());
                    self.scenery_models.entry(look).or_insert(b);
                }
            }
            _ => {}
        }
        let solid = match (&thing, self.kit_kind_of(&thing)) {
            (Thing::Scenery { .. }, Some(_)) => neopets_sim::level_edit::Collide::Box,
            _ => neopets_sim::level_edit::Collide::Own,
        };
        Some(Added { thing, place, hidden: false, walks: None, emerge: None, own: false, stay: None, fight: Default::default(), sale: None, solid })
    }

    /// Report 405: a picked thing's size where it stands (its box, at its scale), for the Inspector's Model section.
    fn size_of(&self, play: &crate::play::Play, sel: Sel) -> Option<Vec3> {
        let span = |m: Mat4, lo: Vec3, hi: Vec3| Vec3::new(m.transform_vector3(Vec3::X * (hi.x - lo.x)).length(), m.transform_vector3(Vec3::Y * (hi.y - lo.y)).length(), m.transform_vector3(Vec3::Z * (hi.z - lo.z)).length());
        match sel {
            Sel::Object(i) => {
                let (lo, size) = play.world.objects.get(i as usize)?.as_ref()?.mesh_box?;
                let m = Mat4::from_cols_array(&self.place_of(play, sel)?.matrix());
                Some(span(m, Vec3::from(lo), Vec3::from(lo) + Vec3::from(size)))
            }
            Sel::Scenery(k) => {
                let q = self.scenery_piece(k)?;
                let m = Mat4::from_cols_array(&self.place_of(play, sel)?.matrix());
                Some(span(m, q.lo, q.hi))
            }
            Sel::Piece(id) => {
                let a = self.added(id)?;
                let (m, lo, hi) = self.added_box(a);
                Some(span(m, lo, hi))
            }
            Sel::PathPoint(..) => None,
        }
    }

    /// Part 56 (this build's own snapping): the move that makes kit piece `a` meet the kit pieces of the level near it
    /// (its nearest snap point on one of theirs, within `kit::SNAP_REACH`; `kit::snap_points`), those in `except` and
    /// those the view hides left out. None when it isn't a kit piece, none is near, or kit snapping is off.
    pub(crate) fn kit_snap(&self, a: &Added, except: &[u32]) -> Option<Vec3> {
        use neopets_sim::kit;
        if self.kit_free {
            return None;
        }
        // Rocks (report 395) lie where they are put, and nothing snaps to them.
        if !self.kit_kind(a)?.snaps() {
            return None;
        }
        let points = |a: &Added| {
            let (m, lo, hi) = self.added_box(a);
            kit::snap_points(&m.to_cols_array(), lo.to_array(), hi.to_array())
        };
        let others: Vec<[f32; 3]> = self
            .edits
            .pieces
            .iter()
            .filter(|(id, _)| !except.contains(id) && !self.unseen(**id))
            .filter_map(|(_, p)| match p {
                Piece::Added(b) if self.kit_kind(b).is_some_and(|k| k.snaps()) => Some(points(b)),
                _ => None,
            })
            .flatten()
            .collect();
        kit::snap_offset(&points(a), &others, kit::SNAP_REACH).map(Vec3::from)
    }

    /// Kit piece `id` at `place`, snapped (part 56): the place moved on to meet the kit pieces near it, and the move.
    fn kit_snapped(&self, id: u32, place: Place, except: &[u32]) -> (Place, Option<Vec3>) {
        let Some(a) = self.added(id) else { return (place, None) };
        match self.kit_snap(&Added { place, ..a.clone() }, except) {
            Some(d) => (shifted(place, d), Some(d)),
            None => (place, None),
        }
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
        if play.edit_pack() == self.pack {
            play.world.apply_edits(&e);
            // A user's world's music follows its setting at once.
            if crate::play::quests::is_user_world(self.pack) {
                play.world.music = e.level.as_ref().and_then(|l| l.music).map(|k| (k, 0));
            }
        }
        if let Some(w) = play.other.as_mut().filter(|w| w.pack == self.pack) {
            w.apply_edits(&e);
        }
        // The added characters and items come, go and move now: the game is paused. So do painted plants (part 36).
        play.sync_added();
        play.foliage_build();
    }

    fn save_now(&mut self) {
        // A removed piece's Hierarchy mark goes with it (part 43; its id may be given again).
        self.edits.tidy_marks();
        if let Err(e) = save(self.pack, &self.edits) {
            self.say(format!("Couldn't save {}: {e}", path(self.pack).display()));
        }
        self.file_time = file_time(self.pack);
        // Part 64: changed since the last save, or back as it was.
        self.unsaved = self.saved.as_ref().is_some_and(|s| *s != state_of(&self.edits));
    }

    /// The last change undone (Ctrl+Z, the toolbar's Undo); false when there is none.
    pub(crate) fn undo_step(&mut self, play: &mut crate::play::Play) -> bool {
        let Some(prev) = self.undo.pop() else { return false };
        let now = std::mem::replace(&mut self.edits, prev);
        self.redo.push(now);
        self.apply(play);
        self.save_now();
        self.say("Undone");
        true
    }

    /// The last change undone done again (Ctrl+Y, the toolbar's Redo); false when there is none.
    pub(crate) fn redo_step(&mut self, play: &mut crate::play::Play) -> bool {
        let Some(next) = self.redo.pop() else { return false };
        let now = std::mem::replace(&mut self.edits, next);
        self.undo.push(now);
        self.apply(play);
        self.save_now();
        self.say("Redone");
        true
    }

    /// Whether there is a change to undo, and one to redo (the toolbar's buttons are greyed out without).
    pub(crate) fn can_undo(&self) -> (bool, bool) {
        (!self.undo.is_empty(), !self.redo.is_empty())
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
            Sel::Piece(id) => Some(self.edits.pieces.get(&id)?.place()),
            // A path's point stands where it is, turned with its path.
            Sel::PathPoint(id, k) => match self.edits.pieces.get(&id)? {
                Piece::Path(x) => Some(Place { at: x.world_point(k)?, turn: x.place.turn, size: [1.0; 3] }),
                _ => None,
            },
        }
    }

    /// Everything picked: the main thing first.
    fn picked(&self) -> Vec<Sel> {
        self.selected.into_iter().chain(self.also.iter().copied().filter(|s| Some(*s) != self.selected)).collect()
    }

    fn is_picked(&self, s: Sel) -> bool {
        self.selected == Some(s) || self.also.contains(&s)
    }

    /// `s` picked alone.
    fn pick_only(&mut self, s: Sel) {
        self.selected = Some(s);
        self.also.clear();
        self.group = None;
    }

    /// `s` picked with what is picked, as the main one (the handles stand on it).
    fn pick_more(&mut self, s: Sel) {
        if self.selected == Some(s) {
            return;
        }
        self.also.retain(|a| *a != s);
        if let Some(main) = self.selected.replace(s) {
            self.also.push(main);
        }
        self.group = None;
    }

    fn unpick(&mut self, s: Sel) {
        self.group = None;
        if self.selected == Some(s) {
            self.selected = self.also.pop();
        } else {
            self.also.retain(|a| *a != s);
        }
    }

    fn pick_toggle(&mut self, s: Sel) {
        if self.is_picked(s) {
            self.unpick(s);
        } else {
            self.pick_more(s);
        }
    }

    /// NEOPETS_EDITOR_TEST's line in the log after an action (diagnostic).
    pub(crate) fn test_log(&self, play: &crate::play::Play, act: &str) {
        let places: Vec<String> = self.picked().into_iter().map(|s| format!("{s:?} {:?}", self.place_of(play, s).map(|p| (p.at, p.turn, p.size)))).collect();
        info!(
            "NEOPETS_EDITOR_TEST: {act}; picked {:?}; places {}; tool {:?}, local {}, pivot {}, view {:.2}, cursor {:?}, handle under it {:?}",
            self.selected.map(|s| self.describe(s)),
            places.join(", "),
            self.tool,
            self.local,
            self.pivot,
            self.view_dist,
            self.test_cursor,
            self.hover
        );
    }

    /// The others picked with `sel`, and their places.
    fn others(&self, play: &crate::play::Play, sel: Sel) -> Vec<(Sel, Place)> {
        self.picked().into_iter().filter(|s| *s != sel).filter_map(|s| Some((s, self.place_of(play, s)?))).collect()
    }

    /// The picked thing put at `p` as one change, the others picked with it moved, turned and sized the same way
    /// about it.
    fn place_picked(&mut self, play: &mut crate::play::Play, sel: Sel, p: Place) {
        if self.place_of(play, sel).is_none() {
            return;
        }
        self.undo.push(self.edits.clone());
        self.redo.clear();
        self.place_quiet(play, sel, p);
        self.apply(play);
        self.save_now();
    }

    /// As `place_picked`, without an undo step, saving or putting it in the world (a number slid in the Inspector; its
    /// end makes the one undo step).
    fn place_quiet(&mut self, play: &crate::play::Play, sel: Sel, p: Place) {
        let Some(old) = self.place_of(play, sel) else { return };
        let d = Mat4::from_cols_array(&p.matrix()) * Mat4::from_cols_array(&old.matrix()).inverse();
        let others = self.others(play, sel);
        Editor::set_place(&mut self.edits, sel, p);
        for (s, q) in others {
            Editor::set_place(&mut self.edits, s, carried(&q, d));
        }
    }

    fn set_place(edits: &mut Edits, sel: Sel, place: Place) {
        match sel {
            Sel::Object(i) => edits.objects.entry(i).or_default().place = Some(place),
            Sel::Scenery(k) => edits.scenery.entry(k).or_default().place = Some(place),
            Sel::Piece(id) => {
                if let Some(p) = edits.pieces.get_mut(&id) {
                    *p.place_mut() = place;
                }
            }
            // A point only moves (its turn and size are its path's).
            Sel::PathPoint(id, k) => {
                if let Some(Piece::Path(x)) = edits.pieces.get_mut(&id) {
                    let l = x.local_point(place.at);
                    if let Some(q) = x.points.get_mut(k) {
                        *q = l.map(|v| (v * 1000.0).round() / 1000.0);
                    }
                }
            }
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
                Some(Piece::Solid(s)) => match (s.shape, s.invisible) {
                    (Shape::Ramp, false) => format!("Ramp {id}"),
                    (Shape::Ramp, true) => format!("Invisible ramp {id}: met as any solid, not drawn in the game (blue here)"),
                    (Shape::Cylinder, inv) => format!(
                        "{} {id}: stands on its oval (Scale's x and z), Scale's y high; pitch it 90 to lay it down as a log{}",
                        if inv { "Invisible cylinder" } else { "Cylinder" },
                        if inv { ". Met as any solid, not drawn in the game (blue here)" } else { "" }
                    ),
                    (Shape::Steps, inv) => format!(
                        "{} {id}: {} steps up along its Z arrow, rising at {:.0} degrees. The hero walks them as a ramp (as the game's own stairs), so no steeper than {} degrees{}",
                        if inv { "Invisible steps" } else { "Steps" },
                        neopets_sim::level_edit::stair_steps(s.place.size[1]),
                        neopets_sim::level_edit::slope_degrees(s.place.size[1], s.place.size[2]),
                        neopets_sim::level_edit::RAMP_LIMIT_DEGREES,
                        if inv { ". Met as any solid, not drawn in the game (blue here)" } else { "" }
                    ),
                    (_, false) => format!("Box {id}"),
                    (_, true) => format!("Invisible wall {id}: met as any solid, not drawn in the game (blue here)"),
                },
                Some(Piece::Added(a)) => match a.thing {
                    Thing::Model { pack, object } => format!("Added model {id}: object {object} of world {pack}"),
                    Thing::Character { region, ordinal } => format!("Added character {id}: record {ordinal} of region {region}"),
                    Thing::Item { id: item } => match a.sale {
                        Some(s) => format!(
                            "Item for sale {id}: item {item}, {}{}. The hero buys it at the game's Buy prompt; in a shop's box its price is the shop's",
                            if s.price == neopets_sim::level_edit::SALE_NEVER { "never affordable".to_string() } else { format!("{} NP", s.price) },
                            s.stock.map_or(String::new(), |n| format!(", {n} in stock"))
                        ),
                        None => format!("Added item pickup {id}: item {item}"),
                    },
                    Thing::Scenery { pack, tree, leaf, piece } => format!("Added scenery {id}: piece {tree} {leaf} {piece} of world {pack}"),
                    Thing::SceneryNear { pack, at, radius, .. } => format!("Added scenery {id}: world {pack}'s within {radius} of {} {}", at[0], at[1]),
                },
                Some(Piece::Event(e)) => {
                    let what = match e.trigger {
                        ref t if t.has_area() => format!("Event area {id} ({})", if e.shape == Shape::Cylinder { "cylinder" } else { "box" }),
                        _ => format!("Event {id}"),
                    };
                    let when = match &e.trigger {
                        Trigger::Area => "when the hero walks in".to_string(),
                        Trigger::Talk(t) => format!("when the hero talks to {t}"),
                        Trigger::Town(n) => format!("when the hero talks to {n}"),
                        Trigger::Locked(t) => format!("when the hero finds chest {t} locked"),
                        Trigger::Pickup(t) => format!("when the hero picks up {t}"),
                        Trigger::Defeat(t) => format!("when {t} is defeated"),
                        Trigger::Enter => "when the hero comes into the world".to_string(),
                        Trigger::When => "when its tests come true".to_string(),
                        Trigger::Timer(n) => format!("when timer {n} runs out"),
                        Trigger::Out(n) => format!("when value {n} runs out (an action or a lost life takes it from above 0 to 0 or below)"),
                        Trigger::Gone(t) => format!("when a copy of {t} a spawn made goes, its time run out ({t} in its actions means that copy)"),
                        Trigger::Touch { a, b, within_cm } => format!(
                            "when {} and {} come to touch{} (the piece in its actions means the thing that touched)",
                            a.word(),
                            b.word(),
                            within_cm.map_or(String::new(), |cm| format!(", {} apart or nearer", cm as f32 / 100.0))
                        ),
                        Trigger::HitPiece { id, times: 1 } => format!("each time the hero's blows hit {id} ({id} in its actions means the one hit)"),
                        Trigger::HitPiece { id, times } => format!("when the hero's blows have hit {id} {times} times, and at each {times} more ({id} in its actions means the one hit)"),
                        Trigger::Broken(t) => format!("when breakable {t} breaks"),
                        Trigger::Cleared { id: t, wave: None } => format!("when each wave of spawner {t} is cleared (every one, not only the last)"),
                        Trigger::Cleared { id: t, wave: Some(w) } => format!("when wave {w} of spawner {t} is cleared"),
                        Trigger::Bought(None) => "when anything is bought".to_string(),
                        Trigger::Bought(Some(t)) => format!("when {t} is bought (an item, or anything from a shop)"),
                        Trigger::Died { spare: false } => "when the hero dies (while they run he's down; then the game's own death goes on)".to_string(),
                        Trigger::Died { spare: true } => "when the hero dies, sparing him (no game over: its actions should heal him and move him)".to_string(),
                        Trigger::Leave => "when the hero walks out".to_string(),
                        Trigger::Enters(t) => format!("when {t} walks in"),
                        Trigger::Hit => "when the hero's blow, shot or Mote power meets it".to_string(),
                        Trigger::Won(t) => format!("when game {t} is won"),
                        Trigger::Lost(t) => format!("when game {t} is lost"),
                        Trigger::Used { item: None, instead: false } => "when the hero uses an item (after the game's use)".to_string(),
                        Trigger::Used { item: Some(t), instead: false } => format!("when the hero uses item {t} (after the game's use)"),
                        Trigger::Used { item: None, instead: true } => "when the hero uses an item, instead of the game's use (nothing is used up)".to_string(),
                        Trigger::Used { item: Some(t), instead: true } => format!("when the hero uses item {t}, instead of the game's use (nothing is used up)"),
                        Trigger::Dug(t) => format!("when dig site {t} is dug up"),
                        Trigger::Press(w) => format!("when the hero presses Square in it (its prompt says \"{w}\")"),
                        Trigger::Switched { id: t, on: None } => format!("when puzzle piece {t} changes"),
                        Trigger::Switched { id: t, on: Some(true) } => format!("when puzzle piece {t} comes on (a gate: all the way open; a reaction: set off)"),
                        Trigger::Switched { id: t, on: Some(false) } => format!("when puzzle piece {t} goes off (a gate: all the way shut; a reaction: idle again)"),
                        Trigger::Petpet(None) => "when a petpet joins the hero (a wild petpet he fed has eaten)".to_string(),
                        Trigger::Petpet(Some(k)) => format!("when a kind {k} petpet joins the hero (a wild one he fed has eaten)"),
                        Trigger::Button { button, hold_ms, mode } => format!(
                            "when the player {} {} (whatever key or controller button is bound to it){}",
                            match hold_ms {
                                Some(ms) => format!("has held {} for {} s", neopets_sim::level_edit::button_word(*button), *ms as f32 / 1000.0),
                                None => "presses".to_string(),
                            },
                            if hold_ms.is_some() { String::new() } else { neopets_sim::level_edit::button_word(*button).to_string() },
                            mode.map_or(String::new(), |m| format!(", while mode {m} is on"))
                        ),
                    };
                    let once = match e.once {
                        Once::Always => "",
                        Once::Visit => ", once a visit",
                        Once::Ever => ", once in the game",
                    };
                    let tests = if e.tests.is_empty() { String::new() } else { format!(" if {}", e.tests.iter().map(neopets_sim::level_edit::test_text).collect::<Vec<_>>().join(" and ")) };
                    let n = e.actions.len();
                    format!("{what}: {n} action{} {when}{once}{tests}. Not drawn in play.", if n == 1 { " runs" } else { "s run" })
                }
                Some(Piece::Point(_)) => format!("Entry point {id}: a Go action puts the hero here, facing along its blue arrow. Not drawn in play."),
                Some(Piece::Save(_)) => format!("Save point {id}: the game's own. Its glow shows in play; within 5 units \"Save Game\" shows, and Square opens the save screen."),
                Some(Piece::Door(d)) => format!(
                    "Door {id}: standing in it shows \"{}\"; Square fades out and {}. Its arrow is the side the hero comes from. Not drawn in play: put a model on it for its look.",
                    if d.exit { "Exit" } else { "Enter" },
                    match d.to {
                        neopets_sim::level_edit::Action::Go { pack, point } => format!("goes to point {point} of world {pack}"),
                        neopets_sim::level_edit::Action::Warp { pack, entry } => format!("goes to entry {entry} of world {pack}"),
                        _ => "goes nowhere".to_string(),
                    }
                ),
                Some(Piece::Chest(c)) => format!(
                    "Chest {id}: chest {} of world {} on the disc, opened as the game's are (\"Open\", Square), once in the saved game; it gives {}. {}",
                    c.group,
                    c.pack,
                    match c.reward {
                        neopets_sim::level_edit::Reward::Nothing => "nothing".to_string(),
                        neopets_sim::level_edit::Reward::Item { id, count } => format!("{count} of item {id}"),
                        neopets_sim::level_edit::Reward::Money(n) => format!("{n} NP"),
                    },
                    match c.shot {
                        neopets_sim::level_edit::ChestShot::Own => "The view cuts to the disc chest's own camera shots as it opens (moved with it; some chests have none).".to_string(),
                        neopets_sim::level_edit::ChestShot::Off => "The view stays with the hero as it opens.".to_string(),
                        neopets_sim::level_edit::ChestShot::Cameras(a, None) => format!("The view cuts to camera {a} as it opens."),
                        neopets_sim::level_edit::ChestShot::Cameras(a, Some(b)) => format!("The view cuts to camera {a} as it opens, then to camera {b}."),
                    }
                ),
                Some(Piece::Dig(d)) => format!(
                    "Dig site {id}: dig site {} of world {} on the disc, dug up as the game's are: once the hero holds its map ({}), its marker shows, and walking onto it digs it up, once in the saved game; it gives {}.",
                    d.group,
                    d.pack,
                    match d.map {
                        Some(m) => format!("the level's Treasure Map {m}, or a Map action"),
                        None => "a Map action gives it".to_string(),
                    },
                    match d.reward {
                        neopets_sim::level_edit::Reward::Nothing => "nothing".to_string(),
                        neopets_sim::level_edit::Reward::Item { id, count } => format!("{count} of item {id}"),
                        neopets_sim::level_edit::Reward::Money(n) => format!("{n} NP"),
                    }
                ),
                Some(Piece::Breakable(b)) => format!(
                    "Breakable {id}: breakable {} of world {} on the disc, broken as the game's are (a swing, a landing, a shot; its element, pieces and sound); it drops {}{}.",
                    b.index,
                    b.pack,
                    match b.reward {
                        neopets_sim::level_edit::Reward::Nothing => "nothing".to_string(),
                        neopets_sim::level_edit::Reward::Item { id, count } => format!("{count} of item {id}"),
                        neopets_sim::level_edit::Reward::Money(n) => format!("{n} NP"),
                    },
                    if b.once { ", and stays broken in the saved game" } else { "; it is whole again when the world is entered again" }
                ) + &chain_text(&self.edits, id, b.after)
                    + &match b.element {
                        None => String::new(),
                        Some(0) => " Any attack breaks it (whatever the disc's has).".to_string(),
                        Some(k) => format!(
                            " An element gate: only an attack with a {} Mote breaks it; with another, Tor bounces off and Roberta's shot does nothing.",
                            neopets_sim::level_edit::element_name(k)
                        ),
                    },
                Some(Piece::Hill(h)) if h.is_rock() => {
                    use neopets_sim::level_edit::{slope_degrees, stair_steps, ROCK_OPENING_LOW, ROCK_SHAPES};
                    let [w, ht, d] = h.place.size;
                    let (ow, oh, _) = h.opening();
                    let low = if oh < ROCK_OPENING_LOW { "; too low for the hero (he needs 4): make it higher" } else { "" };
                    let what = match h.shape - ROCK_SHAPES {
                        0 => format!("Cliff {id}: a block of ground {w} by {d}, {ht} high (Scale), its top in the world's ground look and its sides sheer rock the hero can't climb. Put steps or a ramp by it to get up"),
                        1 => format!("Cave {id}: a cliff {w} by {d}, {ht} high, with an opening {ow:.1} wide and {oh:.1} high in its front (the side away from its Z arrow) that goes most of the way in{low}"),
                        2 => format!("Tunnel {id}: a cliff {w} by {d}, {ht} high, with an opening {ow:.1} wide and {oh:.1} high right through it along its Z arrow{low}"),
                        _ => format!(
                            "Ground steps {id}: {} steps up {ht} over {d} along its Z arrow, cut into the ground and walked as a ramp ({:.0} degrees; the hero walks up no steeper than 25.8)",
                            stair_steps(ht),
                            slope_degrees(ht, d)
                        ),
                    };
                    format!("{what}. It stands on the ground under its middle{}.", if crate::play::quests::is_user_world(self.pack) { "" } else { ". Only your own worlds' ground has rock" })
                }
                Some(Piece::Hill(h)) => format!(
                    "Hill {id} ({}): {} by {}, {} {} (Scale's y). It stands on the floor, hills add up where they meet, and everyone walks over it{}.",
                    hill_shape_name(h.shape),
                    h.place.size[0],
                    h.place.size[2],
                    h.place.size[1],
                    if h.shape >= 2 { "deep" } else { "high" },
                    if crate::play::quests::is_user_world(self.pack) { "" } else { ". Only your own worlds' ground has hills" }
                ),
                Some(Piece::Water(w)) if !w.deep => format!("Water {id} (wade): drawn, and walked through; where it is over 2.3 deeper than the hero, he drowns and the game is over, as in the game's deep pools. Put it in a dip for a pond."),
                Some(Piece::Water(w)) => format!(
                    "Water {id} (deep): the game's deadly water. Stepping onto it the hero falls in with the splash and {}.",
                    match w.back {
                        Some(0) => "comes back at the world's start with 5 HP less".to_string(),
                        Some(n) => format!("comes back at entry point {n} with 5 HP less"),
                        None => "the game is over".to_string(),
                    }
                ),
                Some(Piece::Cut(k)) => format!(
                    "Cut {id}: inside this box ({} by {}, {} high) the level's own floors and walls are gone; its scenery stays drawn (hide the pieces you don't want) {}. Where nothing is under it, its bottom is the game's pit: the hero {}{}.",
                    k.place.size[0],
                    k.place.size[2],
                    k.place.size[1],
                    match (k.objects, k.boxes) {
                        (false, false) => "and the placed objects keep theirs",
                        (true, false) => "and the placed objects' own floors and walls inside it go too (they stay drawn)",
                        (false, true) => "and so do the level's other collision shapes whose middle is inside it (push boxes, flat walls, posts); the placed objects keep theirs",
                        (true, true) => "and the placed objects' own floors and walls and the level's other collision shapes inside it go too",
                    },
                    match k.back {
                        Some(0) => "comes back at the world's start with 5 HP less".to_string(),
                        Some(n) => format!("comes back at entry point {n} with 5 HP less"),
                        None => "falls and the game is over".to_string(),
                    },
                    if crate::play::quests::is_user_world(self.pack) { ". Your own worlds have no floors or walls of the disc to cut" } else { "" }
                ),
                Some(Piece::Boss(b)) if neopets_sim::level_edit::boss_fought_here(b.fight) => format!(
                    "Boss fight {id}: the Cloud Beast (this build's stand-in body; the disc has none) floats here, still and unhurt, until the hero comes {}; then it fights him here, moving between six points (points 101 to 106 when all six are placed, else a ring of six ahead of it), with his own things. Beaten (its health run out: its own bolts turned back by a guard with the Fog Mote on the shield), it is gone for good in this saved game, the Defeat and Won {id} events run and the hero goes {}. The hero's death loses it with no game over: he is back where he stood when it began, with the health he had then, the Lost {id} events run and it stands again.{}",
                    if b.near > 0.0 { format!("within {} units (or an event's Fight action)", b.near) } else { "and an event's Fight action starts it".to_string() },
                    match b.back {
                        Some(0) => "to the world's start".to_string(),
                        Some(n) => format!("to entry point {n}"),
                        None => "nowhere (he stays)".to_string(),
                    },
                    if b.hidden { " Hidden until an event shows it." } else { "" }
                ),
                Some(Piece::Boss(b)) => format!(
                    "Boss fight {id}: {} stands here, still and unhurt, until the hero comes {}; then the screen goes dark and he fights it in its own arena of the disc, as the game stages it, with {}. Won, he comes back {}, the boss is gone for good in this saved game and the Defeat {id} events run; not won (lost, or left), the Lost {id} events run.{}",
                    crate::play::quests::boss_name(b.fight),
                    if b.near > 0.0 { format!("within {} units (or an event's Fight action)", b.near) } else { "and an event's Fight action starts it".to_string() },
                    if b.kit { "the game's own things for that point of the story (he comes back as he went)" } else { "his own things (he keeps what is left)" },
                    match b.back {
                        Some(0) => "to the world's start".to_string(),
                        Some(n) => format!("to entry point {n}"),
                        None => "where he stood".to_string(),
                    },
                    if b.hidden { " Hidden until an event shows it." } else { "" }
                ),
                Some(Piece::Lamp(l)) => format!(
                    "Lamp {id}: a light of colour {} {} {} and strength {}, whole to {} away and gone at {}{}. It lights the characters as the game's own point lights do (the two nearest point lights light them), and the ground and the models at their corners (this build's own). An event's show and hide turn it on and off.",
                    l.colour[0],
                    l.colour[1],
                    l.colour[2],
                    l.strength,
                    l.radius * 0.5,
                    l.radius * 0.9,
                    if l.off { "; it starts off" } else { "" }
                ),
                Some(Piece::HazeZone(z)) => format!(
                    "Haze zone {id}: while {} is inside this box ({} by {}, {} high) the haze is {}; it comes in over {} around the box. The world's own haze stays everywhere else.",
                    if z.hero { "the hero" } else { "the camera" },
                    z.place.size[0],
                    z.place.size[2],
                    z.place.size[1],
                    match z.haze {
                        neopets_sim::level_edit::Haze::Off => "none".to_string(),
                        neopets_sim::level_edit::Haze::From(p) => format!("world {p}'s"),
                        neopets_sim::level_edit::Haze::Own { .. } => "its own".to_string(),
                    },
                    z.fade
                ),
                Some(Piece::LightZone(z)) => format!(
                    "Light zone {id}: inside this box ({} by {}, {} high) {}; it comes in over {} around the box. A character at least half inside takes its light for his own.",
                    z.place.size[0],
                    z.place.size[2],
                    z.place.size[1],
                    {
                        let mut what = Vec::new();
                        if let Some(s) = z.sun {
                            what.push(format!("the sun shines from yaw {} pitch {}", s.yaw, s.pitch));
                        }
                        if let Some([r, g, b]) = z.ambient {
                            what.push(format!("the ambient light is {r} {g} {b}"));
                        }
                        if let Some(p) = z.sets {
                            what.push(format!("the characters are lit as in world {p}"));
                        }
                        what.join(", ")
                    },
                    z.fade
                ),
                Some(Piece::Fall(f)) => format!(
                    "Falls {id}: water {} wide running down {} from the top of the box's back to the foot of its front, at {} a second, {}{}. It is a look only: put water at its foot and a solid behind it.",
                    f.place.size[0],
                    f.place.size[1],
                    f.speed,
                    match f.look {
                        Some(p) => format!("looking like world {p}'s water"),
                        None => "in this build's own white water".to_string(),
                    },
                    match f.sound {
                        Some(s) => format!(", with sound {} heard within {}", s.cue, s.radius),
                        None => String::new(),
                    }
                ),
                Some(Piece::Mode(m)) => mode_description(id, m),
                // Part 88: a list and its pieces.
                Some(Piece::List(l)) => format!(
                    "List {id} (this build's own, for minigames): {} piece{} ({}). It picks one at random when the hero comes into the world and at each of an event's pick {id}; an action or test that names {id} means the piece it picked (a trigger names a piece itself). Not drawn in play.",
                    l.members.len(),
                    if l.members.len() == 1 { "" } else { "s" },
                    l.members.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(", ")
                ),
                Some(Piece::Camera(k)) => format!(
                    "Camera {id}: a view for cutscenes, {} degrees high. An event's Camera action cuts to it and Glide moves the view to it; the hero waits while a shot is up. Align with view (Ctrl+Shift+F) puts it where the editor's view is.",
                    k.fov
                ),
                Some(Piece::Path(x)) => format!(
                    "Walking path {id}: {} points, {} wide{}. Click one of its white squares to pick a point and move it; Add point makes it longer. A character added can walk it (Walks along).",
                    x.points.len(),
                    x.width,
                    if x.closed { ", a loop" } else { "" }
                ),
                Some(Piece::Paint(p)) => format!(
                    "Paint {id}: the ground under it in {} (one copy every {} units) over {} {} by {} (Scale's x and z), its edge ragged{}. It lies on whatever ground is under it from its height up to {} above (Scale's y); later paint is drawn over earlier. A tile of the Project's Ground textures folder gives it a disc world's ground.",
                    match p.texture {
                        Some(t) => format!("world {}'s ground texture {}", t.pack, t.group),
                        None => format!("the {} look", neopets_sim::level_edit::GROUNDS.get(p.look as usize).copied().unwrap_or("stone")),
                    },
                    ui::number(p.repeat),
                    if p.square { "a rectangle" } else { "an oval" },
                    p.place.size[0],
                    p.place.size[2],
                    if p.soft > 0.0 { format!(" and soft over {:.0}% of the way in", p.soft * 100.0) } else { String::new() },
                    p.place.size[1]
                ),
                Some(Piece::Hazard(h)) => hazard_description(id, h),
                Some(Piece::Effect(x)) => effect_description(id, x),
                Some(Piece::Game(g)) => game_description(id, g),
                Some(Piece::Climb(x)) => climb_description(id, x),
                Some(Piece::Mover(m)) => mover_description(id, m),
                Some(Piece::Book(b)) => format!(
                    "Book station {id}: one of the game's book stations, holding book {}. Standing in its cylinder ({} across, {} high) the game's \"Read Book\" prompt shows, and Square opens the book in the game's reader (the hero's petpet standing in it offers it too).",
                    b.book, b.place.size[0], b.place.size[1]
                ),
                Some(Piece::Sign(s)) => format!(
                    "Sign {id}: \"{}\", {}. Within {} of its foot, facing it, the game's \"Examine\" prompt shows; Square shows the words in the game's text box.",
                    s.text.replace('\n', " / "),
                    match s.on {
                        Some(m) => format!("on the board of {m} (as the Readable signs option puts a sign's words on its board)"),
                        None => "on this build's plain board, both faces".to_string(),
                    },
                    s.reach
                ),
                Some(Piece::MapIcon(m)) => format!(
                    "Map icon {id}: the game's {} icon on this world's map page at its x and z, \"{}\" over it while the page's cursor is on it. The world needs a map picture (the Create menu's Map picture, or mapshot in a script). Not drawn in play.",
                    ["main-quest", "side-quest", "treasure"][m.kind.min(2) as usize],
                    m.label
                ),
                Some(Piece::Puzzle(x)) => puzzle_description(id, x),
                Some(Piece::MusicZone(z)) => format!(
                    "Music zone {id}: while the hero is inside this box ({} by {}, {} high) the music is {}; the level's own music comes back when he leaves. Where zones overlap the smallest wins, and an event's music action wins over them all for the rest of the visit. The music changes as the game changes its music between worlds: the old fades out, the new comes in.",
                    z.place.size[0],
                    z.place.size[2],
                    z.place.size[1],
                    match z.tune {
                        neopets_sim::level_edit::Tune::Key(k) => format!("music {k} (a disc world's, with its area sounds)"),
                        neopets_sim::level_edit::Tune::Off => "off (the music fades out over 3.6 s)".to_string(),
                    }
                ),
                Some(Piece::Plants(x)) => format!(
                    "Plants {id}: {} {} of world {} (foliage key {}){}, {}. They are the game's own plants there: each stands on the ground under it in play. The plant brush (B) paints more; Shift+drag takes them away.",
                    x.spots.len(),
                    neopets_sim::foliage::key_name(x.key),
                    x.world,
                    x.key,
                    if x.fill > 0 { format!(" and {} more spread over its area, {} apart", x.fill, x.apart) } else { String::new() },
                    match neopets_sim::foliage::kind(x.key).map(|k| k.family) {
                        Some(neopets_sim::foliage::Family::Bush) => "cut with a blow and dropping what the game's bushes drop",
                        Some(neopets_sim::foliage::Family::Reed) => "bending from the hero and cut with a blow",
                        Some(neopets_sim::foliage::Family::Tree) if x.key == 4 => "their trunks stopping the hero",
                        Some(neopets_sim::foliage::Family::Grass) => "swaying, their shade their colour",
                        _ => "a look only",
                    }
                ),
                Some(Piece::Shop(x)) => format!(
                    "Shop {id}: the items for sale standing in its box are its stock{}{}{}. The hero buys one at the game's Buy prompt (Square, facing it).",
                    if x.times != 1.0 { format!(", their prices times {}", x.times) } else { String::new() },
                    x.keeper.map_or(String::new(), |k| format!(", while its keeper {k} stands")),
                    if x.off { " (shut: a shop action opens it)" } else { "" }
                ),
                Some(Piece::Spawner(x)) => format!(
                    "Enemy spawner {id}: record {} of region {}, {} wave{} of {}{}, one each {} s{}; {}. Walking into its box starts it{}.",
                    x.ordinal,
                    x.region,
                    x.waves,
                    if x.waves == 1 { "" } else { "s" },
                    x.count,
                    x.alive.map_or(String::new(), |a| format!(" ({a} at once)")),
                    x.every,
                    if x.waves > 1 { format!(", {} s between waves", x.rest) } else { String::new() },
                    if x.fight == neopets_sim::level_edit::Fight::default() { "they drop nothing".to_string() } else { format!("each falls with:{}", neopets_sim::level_edit::fight_text(&x.fight)) },
                    if x.off { " (it's off: a spawn action starts it)" } else { "" }
                ),
                Some(Piece::Quest(q)) => format!(
                    "Quest {id} \"{}\": {} steps{}. An event's step \"{}\" 1 starts it and step \"{}\" next moves it on; the journal (D-pad Right in play) lists it, its step's marker on the map",
                    q.name,
                    q.steps.len(),
                    if q.side { ", a side quest" } else { "" },
                    q.name,
                    q.name
                ),
                Some(Piece::Talk(t)) => format!(
                    "Talk {id}: a conversation with {}, {} lines. Its tests (if TEST and TEST) are typed in the level file.",
                    match &t.who {
                        neopets_sim::level_edit::TalkWho::Added(c) => format!("character {c}"),
                        neopets_sim::level_edit::TalkWho::Town(n) => format!("the townsfolk \"{n}\""),
                    },
                    t.nodes.len()
                ),
                None => "Nothing".into(),
            },
            Sel::PathPoint(id, k) => format!("Point {} of path {id}: the Move tool moves it, G drops it to the floor; Add point puts a new one after it, Delete takes it away (a path keeps 2).", k + 1),
        }
    }

    /// The floor under a point: the level's and the other solids' (not the piece itself).
    fn floor_under(&self, play: &crate::play::Play, x: f32, z: f32, ceiling: f32, except: Option<u32>) -> Option<f32> {
        let hit = play.world.probe_land(x, z, ceiling);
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

    /// The handles on the main thing picked: in its middle (Unity's "Center": a scenery piece's own point is the
    /// bottom of its box, often under the ground) or on its own point (Pivot, Z), along the world's axes or (Local,
    /// and always for the Scale tool) its own, about 100 pixels long on the screen. None while it is behind the
    /// camera, and for the Hand tool.
    fn frame(&self, play: &crate::play::Play, camera: &Camera, cam: &GlobalTransform) -> Option<Frame> {
        let sel = self.selected?;
        if self.tool == Tool::Hand || !self.movable(sel) {
            return None;
        }
        let p = self.place_of(play, sel)?;
        let o = if self.pivot { Vec3::from(p.at) } else { self.bounds(play, sel).map_or(Vec3::from(p.at), |(mid, _)| mid) };
        if (o - cam.translation()).dot(cam.forward().as_vec3()) <= 0.1 {
            return None;
        }
        let axes = if self.local || self.tool == Tool::Scale { p.axes().map(|a| Vec3::from(a).normalize_or(Vec3::X)) } else { [Vec3::X, Vec3::Y, Vec3::Z] };
        let a = camera.world_to_viewport(cam, o).ok()?;
        let b = camera.world_to_viewport(cam, o + cam.right().as_vec3()).ok()?;
        let px = (b - a).length().max(1e-3);
        Some(Frame { o, axes, len: 100.0 / px, px })
    }

    /// The middle of a thing and how far its corners reach from it (for F, which looks at it).
    fn bounds(&self, play: &crate::play::Play, sel: Sel) -> Option<(Vec3, f32)> {
        let corners = |m: Mat4, lo: Vec3, size: Vec3| -> (Vec3, f32) {
            let c: [Vec3; 8] = std::array::from_fn(|k| m.transform_point3(lo + size * Vec3::new((k & 1) as f32, ((k >> 1) & 1) as f32, ((k >> 2) & 1) as f32)));
            let mid = c.iter().copied().sum::<Vec3>() / 8.0;
            (mid, c.iter().map(|p| (*p - mid).length()).fold(0.0, f32::max))
        };
        match sel {
            Sel::Object(i) => {
                let m = Mat4::from_cols_array(&play.object_matrix(self.pack, i as usize)?);
                match play.world.objects.get(i as usize)?.as_ref()?.mesh_box {
                    Some((lo, size)) => Some(corners(m, Vec3::from(lo), Vec3::from(size))),
                    None => Some((m.transform_point3(Vec3::ZERO), 2.0)),
                }
            }
            Sel::Scenery(k) => {
                let q = self.scenery_piece(k)?;
                let m = self.edits.scenery.get(&k).and_then(|e| e.place).map_or(Mat4::IDENTITY, |p| q.delta(&p));
                Some(corners(m, q.lo, q.hi - q.lo))
            }
            Sel::PathPoint(id, k) => match self.edits.pieces.get(&id)? {
                Piece::Path(x) => Some((Vec3::from(x.world_point(k)?), 1.0)),
                _ => None,
            },
            Sel::Piece(id) => {
                if let Some(a) = self.added(id) {
                    let (m, lo, hi) = self.added_box(a);
                    return Some(corners(m, lo, hi - lo));
                }
                // A path's middle is its points' box's.
                if let Some(Piece::Path(x)) = self.edits.pieces.get(&id) {
                    let (lo, hi) = x.world_points().iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), q| (lo.min(Vec3::from(*q)), hi.max(Vec3::from(*q))));
                    return Some(((lo + hi) / 2.0, ((hi - lo).length() / 2.0).max(x.width)));
                }
                let p = self.place_of(play, sel)?;
                let s = Vec3::from(p.size);
                Some((Vec3::from(p.point([0.0, s.y / 2.0, 0.0])), s.length() / 2.0))
            }
        }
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

/// The editor's panels (`ui`, and the Project, `level_add`), taken away when it closes.
#[derive(Component)]
pub struct EditorPanel;

/// The picked things' outlines: Unity's orange.
const PICKED: Color = Color::srgb(1.0, 0.55, 0.1);

/// An invisible solid's outline and see-through fill in the editor (it isn't drawn in the game).
pub(crate) const INVISIBLE_COLOR: Color = Color::srgb(0.40, 0.75, 1.0);

/// The game's own pieces (save points, doors, chests) in the editor's drawing and its Hierarchy.
pub(crate) const GAME_COLOR: Color = Color::srgb(0.85, 0.45, 0.95);
/// A hazard's area (part 34).
const HAZARD_COLOR: Color = Color::srgb(0.95, 0.3, 0.2);
/// Painted plants' areas and posts (part 36).
const PLANT_COLOR: Color = Color::srgb(0.3, 0.8, 0.3);
const EFFECT_COLOR: Color = Color::srgb(1.0, 0.6, 0.15);
/// Movers' ways (part 45).
const MOVER_COLOR: Color = Color::srgb(0.35, 0.85, 0.95);
/// Music zones' boxes (part 41).
const MUSIC_COLOR: Color = Color::srgb(0.8, 0.45, 0.95);
/// Climbing pieces' outlines (part 46).
const CLIMB_COLOR: Color = Color::srgb(0.95, 0.85, 0.3);
/// The puzzle pieces' outlines (part 53).
const PUZZLE_COLOR: Color = Color::srgb(0.95, 0.55, 0.85);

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

/// Opening and closing (Insert, the developer menu's row, Close, Play), and the editor's keys. Runs before the
/// developer menu's input, which it holds off while it is up (`DevMenu::editor_open`).
#[allow(clippy::too_many_arguments)]
pub fn editor_keys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    settings: Res<crate::display::DisplaySettings>,
    menu: Option<Res<crate::menu_view::Menu>>,
    mut dev: ResMut<DevMenu>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    cameras: Query<&Transform, With<Orbit>>,
    panels: Query<Entity, Or<(With<EditorPanel>, With<ui::PlayHint>)>>,
    time: Res<Time>,
    store: Res<SceneStore>,
    movies: Option<Res<crate::movie_view::Movies>>,
    models: Res<crate::added_view::AddedModels>,
) {
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    // A user's world's navigation meshes made again as it is edited (part 42): the game is paused while the editor is
    // open, so the game's own look at them doesn't come.
    if ed.open {
        play.user_nav_step(None);
        // The World's Music, Light and Haze are heard and seen at once (report 381: the music changed only when the
        // editor closed). The game is paused while the editor is open, so the world's looks are stepped here, and the
        // music controller 60 times a second, as in play.
        play.user_looks_step();
        ed.music_clock = (ed.music_clock + time.delta_secs()).min(0.1);
        while ed.music_clock >= 1.0 / 60.0 {
            ed.music_clock -= 1.0 / 60.0;
            play.editor_music();
        }
    }
    // The grid's settings, read once from the user's settings file (not in a test's run).
    if ed.open && !ed.grid_read {
        ed.grid_read = true;
        if !scripted() {
            let text = std::fs::read_to_string(crate::level_add::SETTINGS_FILE).unwrap_or_default();
            ed.grid = GridSet::read(&text);
            ui::read_panels(&text);
            let layers = read_layers(&text);
            if layers != ed.layers_hidden {
                ed.layers_hidden = layers;
                ed.apply(play);
            }
        }
    }
    ed.note_left -= time.delta_secs();
    // The free camera's keys wait while a number or a search is typed.
    dev.editor_typing = ed.open && ed.keys_taken();
    if models.len() != ed.models.len() {
        ed.models = models.boxes().collect();
    }
    if models.scenery_len() != ed.scenery_models.len() {
        ed.scenery_models = models.scenery_boxes().collect();
    }
    // Part 56: the kit pieces among them.
    if models.kits().count() != ed.kit_kinds.len() {
        ed.kit_kinds = models.kits().collect();
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    // Not over the menus or a movie.
    let in_game = menu.as_deref().is_none_or(|m| m.flow.game_on) && !play.menu_open && !movies.as_deref().is_some_and(|m| m.playing());
    let asked = std::mem::take(&mut dev.want_editor);
    if !ed.open {
        // A world still on its way (a warp, a `go`, or the land one of the user's worlds is built on, loading) opens
        // the editor once it is there: opened in the world being left, the editor would shut again as it changes
        // (part 58: `world open` and `--level-shot` of a world on a disc world's land showed play).
        let arriving = dev.warp.is_some() || play.edit_warp.is_some() || play.edit_go.is_some() || play.land_trip.is_some();
        let asked = asked || (!arriving && std::mem::take(&mut ed.reopen));
        let back = ctrl && keys.just_pressed(KeyCode::KeyP) && ed.played.is_some();
        // In the host's game (part 57) its levels are the host's: the editor stays shut.
        if (asked || (settings.dev_mode && (back || keys.just_pressed(KeyCode::Insert)))) && in_game && received().is_some() {
            dev.toast = Some(("The level editor stays shut in the host's game: its levels are the host's.".into(), 300));
        } else if (asked || (settings.dev_mode && (back || keys.just_pressed(KeyCode::Insert)))) && in_game {
            // A user's world built on a disc world's land is edited as that user's world (`Play::edit_pack`).
            let pack = play.edit_pack();
            // The Whinny races mod's racetrack is built in code: it opens as it is with the World settings its file
            // keeps, and only those are saved.
            let racetrack = pack == crate::play::race::RACE_WORLD;
            let (edits, skipped) = if racetrack { (racetrack_edits(), 0) } else { read(pack) };
            // The tools and the view's distance stay as they were, and the camera comes back to where Play left it.
            let (tool, local, pivot, view_dist, played, show_ids) = (ed.tool, ed.local, ed.pivot, ed.view_dist, ed.played.take(), ed.show_ids);
            let layers_hidden = std::mem::take(&mut ed.layers_hidden);
            // Part 86: the Quest map page and a piece its click asked for in this world.
            let quest_map = std::mem::take(&mut ed.quest_map);
            // Part 64: the worlds kept as they were found in this run, and the last save of this world if it was open.
            let mut opened = std::mem::take(&mut ed.opened);
            let before = (ed.pack == pack).then(|| ed.saved.take()).flatten();
            let state = state_of(&edits);
            if !racetrack && opened.insert(pack) && !edits.is_empty() {
                if let Err(e) = keep_version(pack, &state, false) {
                    warn!("A version of world {pack} as it was found couldn't be kept: {e}");
                }
            }
            let saved = versions(pack).first().and_then(version_state).or(before).unwrap_or_else(|| state.clone());
            let unsaved = saved != state;
            // Bug report 406: the world's undo and redo steps from when the editor last closed on it (in this run, or
            // kept in the levels folder from an earlier one).
            let mut kept = std::mem::take(&mut ed.kept);
            let (undo, redo, changed) = history_back(&mut kept, pack, &state);
            *ed = Editor {
                open: true,
                pack,
                edits,
                skipped,
                speed: dev.note_begin(),
                scene: store.0.get(&pack).cloned(),
                tool,
                local,
                pivot,
                view_dist: if view_dist > 0.0 { view_dist } else { 10.0 },
                show_ids,
                layers_hidden,
                quest_map,
                file_time: file_time(pack),
                saved: Some(saved),
                unsaved,
                opened,
                kept,
                ..default()
            };
            let steps = (undo.len(), redo.len());
            (ed.undo, ed.redo) = (undo, redo);
            dev.free = played.filter(|(p, _)| *p == pack).map(|(_, f)| f).or_else(|| cameras.iter().next().map(FreeCam::from_transform));
            dev.editor_open = true;
            ed.apply(play);
            ed.say(if racetrack {
                if racetrack_own(&read(pack).0) {
                    "Your own copy of the Whinny racetrack: changes are saved as you make them (take away private/levels/92000.txt for the mod's racetrack again)".to_string()
                } else {
                    "The Whinny races mod's racetrack: changes are saved as you make them, as your own copy of it".to_string()
                }
            } else if skipped > 0 { format!("{skipped} lines of {} couldn't be read and were left out", path(pack).display()) } else { format!("Editing world {pack}; changes are saved as you make them. F1 shows the controls") });
            // Report 406: the steps brought back said, and a file changed while the editor was shut.
            if changed {
                ed.say(format!("World {pack}'s file changed while the editor was shut: that change is one undo step (Ctrl+Z goes back to how the editor left it; {} undo steps in all)", steps.0));
            } else if steps != (0, 0) {
                let said = std::mem::take(&mut ed.note);
                ed.say(format!("{said} ({} undo and {} redo steps kept from before)", steps.0, steps.1));
            }
            if steps != (0, 0) {
                info!("World {pack}: {} undo and {} redo steps kept from before{}", steps.0, steps.1, if changed { "; its file changed while the editor was shut (one undo step)" } else { "" });
                if crate::envs::var_os("NEOPETS_EDITOR_SCRIPT").is_some() {
                    println!("script: kept steps of {pack}: undo {} redo {}{}", steps.0, steps.1, if changed { " (the file changed while the editor was shut: one of them)" } else { "" });
                }
            }
            for e in &panels {
                commands.entity(e).despawn();
            }
            ui::spawn(&mut commands);
            crate::level_add::spawn_window(&mut commands);
        } else if ed.played.is_some() {
            // The note about the way back goes after a few seconds; the way back itself when the hero leaves the world
            // or dev mode is turned off.
            ed.hint_left -= time.delta_secs();
            let gone = ed.played.is_some_and(|(p, _)| p != play.edit_pack()) || !settings.dev_mode;
            if gone {
                ed.played = None;
            }
            if gone || (ed.hint_left <= 0.0 && ed.hint_left + time.delta_secs() > 0.0) {
                for e in &panels {
                    commands.entity(e).despawn();
                }
            }
        }
        return;
    }
    // Leaving: Insert, Close, Play (Ctrl+P), dev mode turned off, or the world changed under it.
    let play_now = ed.go_play || (ctrl && keys.just_pressed(KeyCode::KeyP) && !ed.keys_taken());
    if keys.just_pressed(KeyCode::Insert) || !settings.dev_mode || play.edit_pack() != ed.pack || ed.leave || play_now {
        ed.leave = false;
        ed.go_play = false;
        // Only a world changing under the editor keeps an ask to open it again (`world open`, File > Open, a new world:
        // it opens in the world arriving). Left in its own world (Play, Close, Insert, dev mode off), an ask still
        // waiting would open it again at once, the game paused under it: the play-test never ran.
        if play.edit_pack() == ed.pack {
            ed.reopen = false;
        }
        // The hidden things shown, and what the view hid (part 43), go back to the game's.
        let again = ed.show_hidden || ed.edits.pieces.keys().any(|id| ed.unseen(*id));
        ed.show_hidden = false;
        ed.open = false;
        if again {
            ed.apply(play);
        }
        ed.drag = None;
        ed.press = None;
        ed.marquee = None;
        ed.search = None;
        ed.typing = None;
        ed.ev_typing = None;
        // Report 406: the world's undo and redo steps kept for its next opening (and in the levels folder).
        keep_history(&mut ed);
        ed.played = if play_now && settings.dev_mode && play.edit_pack() == ed.pack { dev.free.map(|f| (ed.pack, f)) } else { None };
        // A play-test's log begins again, and Play here or Play from this point puts the hero there first (part 37).
        let from = ed.play_from.take();
        if ed.played.is_some() {
            play.test_log.clear();
            match from {
                Some(PlayFrom::At(at, yaw)) => play.test_from(at, yaw),
                Some(PlayFrom::Point(id)) => {
                    if !play.test_from_point(id) {
                        play.test_note(format!("there is no point {id} here: the test begins where the hero stood"));
                    }
                }
                None => play.test_note("play-test from where the hero stood".to_string()),
            }
        }
        dev.editor_typing = false;
        dev.editor_no_look = false;
        dev.free = None;
        dev.note_end(ed.speed);
        dev.editor_open = false;
        dev.swallow = true;
        for e in &panels {
            commands.entity(e).despawn();
        }
        if ed.played.is_some() {
            ed.hint_left = 6.0;
            ui::spawn_play_hint(&mut commands);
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
    // The file changed by another program (a text editor, an AI writing it; docs/LEVEL-AI.md) is read again.
    ed.file_check -= time.delta_secs();
    if ed.file_check <= 0.0 {
        ed.file_check = 0.5;
        reload(&mut ed, play, false);
    }
    // The effects play in the editor's view while the game waits (part 38), at the effect step's 60 a second.
    ed.fx_clock = (ed.fx_clock + time.delta_secs()).min(4.0 / 60.0);
    while ed.fx_clock >= 1.0 / 60.0 {
        ed.fx_clock -= 1.0 / 60.0;
        play.effects_preview();
    }
    // Part 41: the sound names read once; a sound asked for (the Sounds folder, a script) played once its bank is in.
    if !ed.sound_names_read {
        load_sound_names(&mut ed);
    }
    if let Some(said) = play.sound_preview_step() {
        if crate::envs::var_os("NEOPETS_EDITOR_SCRIPT").is_some() {
            println!("script: {said}");
        }
        ed.say(said);
    }
    // A picked piece taken away (an undo of its adding) is let go.
    {
        let Editor { selected, also, edits, .. } = &mut *ed;
        let gone = |s: &Sel| matches!(s, Sel::Piece(id) if !edits.pieces.contains_key(id));
        if selected.as_ref().is_some_and(gone) {
            *selected = None;
        }
        also.retain(|s| !gone(s));
    }
    // A search, a number or an event's value has the keys (`ui`, `level_add`).
    if ed.keys_taken() {
        return;
    }
    if ctrl && keys.just_pressed(KeyCode::KeyZ) {
        ed.undo_step(play);
        return;
    }
    // Part 64: Save (Ctrl+S), Save as a new world (Ctrl+Shift+S) and Open (Ctrl+O), as Unity's File menu.
    if ctrl && keys.just_pressed(KeyCode::KeyS) {
        if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            file_save_as(&mut ed, play);
        } else {
            file_save(&mut ed);
        }
        return;
    }
    if ctrl && keys.just_pressed(KeyCode::KeyO) {
        ed.folder_ask = Some("Your worlds");
        ed.say("Open: the Project panel's Worlds folders list your worlds and the game's; double-click one to go there with the editor open");
        return;
    }
    if ctrl && keys.just_pressed(KeyCode::KeyY) {
        ed.redo_step(play);
        return;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        toggle_hidden(&mut ed, play);
    }
    if keys.just_pressed(KeyCode::KeyM) && !mouse.pressed(MouseButton::Right) {
        measure_toggle(&mut ed);
        ed.sculpt.on = false;
        ed.planting.on = false;
        ed.texturing.on = false;
    }
    if keys.just_pressed(KeyCode::KeyT) && !mouse.pressed(MouseButton::Right) && !ctrl {
        sculpt_toggle(&mut ed);
        if ed.sculpt.on {
            ed.planting.on = false;
            ed.texturing.on = false;
        }
    }
    if keys.just_pressed(KeyCode::KeyB) && !mouse.pressed(MouseButton::Right) && !ctrl {
        plant_toggle(&mut ed);
    }
    if keys.just_pressed(KeyCode::KeyL) && !mouse.pressed(MouseButton::Right) && !ctrl {
        texture_toggle(&mut ed);
    }
    if keys.just_pressed(KeyCode::F1) || (ed.help && keys.just_pressed(KeyCode::Escape)) {
        ed.help = !ed.help;
    }
    // Ctrl+Shift+F: the picked camera to the view (Unity's Align With View).
    if ctrl && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) && keys.just_pressed(KeyCode::KeyF) && !ed.keys_taken() {
        if let Some(view) = cameras.iter().next() {
            camera_align(&mut ed, play, view);
        }
    }
    // Unity's keys for the tools and the view, while the right mouse button isn't flying the camera.
    if !mouse.pressed(MouseButton::Right) && !ctrl {
        for (k, tool) in [(KeyCode::KeyQ, Tool::Hand), (KeyCode::KeyW, Tool::Move), (KeyCode::KeyE, Tool::Rotate), (KeyCode::KeyR, Tool::Scale)] {
            if keys.just_pressed(k) {
                ed.tool = tool;
            }
        }
        if keys.just_pressed(KeyCode::KeyX) {
            space(&mut ed);
        }
        if keys.just_pressed(KeyCode::KeyZ) {
            pivot_toggle(&mut ed);
        }
        if keys.just_pressed(KeyCode::KeyF) {
            focus(&mut ed, play, &mut dev);
        }
        if keys.just_pressed(KeyCode::KeyA) {
            ed.search = Some(ui::Search::Project);
        }
    }
    // The clipboard (part 33): Ctrl+C copies the pieces picked, Ctrl+X cuts them, Ctrl+V pastes.
    if ctrl && keys.just_pressed(KeyCode::KeyV) {
        clip_paste(&mut ed, play, None);
    }
    if ctrl && keys.any_just_pressed([KeyCode::KeyC, KeyCode::KeyX]) {
        clip_copy(&mut ed, play, keys.just_pressed(KeyCode::KeyX));
    }
    // The Hierarchy's groups (part 43): Ctrl+G puts what is picked in a new group; Delete with a group picked takes
    // it away with what is in it.
    if ctrl && keys.just_pressed(KeyCode::KeyG) {
        group_new(&mut ed, play, None);
        return;
    }
    if keys.just_pressed(KeyCode::Delete) && ed.group.is_some() {
        group_delete(&mut ed, play);
        return;
    }
    let Some(sel) = ed.selected else { return };
    if keys.just_pressed(KeyCode::Delete) {
        remove(&mut ed, play);
    }
    if keys.just_pressed(KeyCode::KeyG) && !ctrl {
        to_floor(&mut ed, play, sel);
    }
    if ctrl && keys.just_pressed(KeyCode::KeyD) {
        duplicate(&mut ed, play);
    }
    for (k, deg) in [(KeyCode::BracketLeft, -90.0), (KeyCode::BracketRight, 90.0)] {
        if keys.just_pressed(k) {
            quarter_turn(&mut ed, play, deg);
        }
    }
}

/// The terrain brush (docs/EDITOR-ROADMAP.md part 32, as Unity's Paint Terrain tools): whether dragging in the view
/// sculpts, the brush, how far it reaches from its middle, its strength (for Raise, Lower and Noise the units a second
/// its middle moves) and the spacing a new terrain's points get.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sculpt {
    pub on: bool,
    pub brush: Brush,
    pub size: f32,
    pub strength: f32,
    pub cell: f32,
}

impl Default for Sculpt {
    fn default() -> Self {
        Sculpt { on: false, brush: Brush::Raise, size: 8.0, strength: 4.0, cell: 2.0 }
    }
}

/// The brush's sizes and strengths, in turn (a click on the Inspector's button, Shift+click back).
pub(crate) const SCULPT_SIZES: [f32; 7] = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];
pub(crate) const SCULPT_STRENGTHS: [f32; 7] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0];

/// A stroke being sculpted: the edits before it (one undo step) and the height Flatten draws to (the terrain's where
/// the stroke began).
struct Stroke {
    before: Edits,
    level: f32,
}

impl Editor {
    /// Whether the open world's ground can be sculpted: one of the user's own worlds with a flat floor (not one built
    /// on a disc world's land).
    pub(crate) fn can_sculpt(&self) -> bool {
        crate::play::quests::is_user_world(self.pack) && self.edits.level.as_ref().is_some_and(|l| l.base.is_none())
    }

    /// One touch of the brush at (x, z) over `dt` seconds into the edits (`flip`: Raise lowers and Lower raises); a
    /// world with no terrain gets one first. Returns whether a height changed.
    fn dab(&mut self, x: f32, z: f32, dt: f32, flip: bool, level: f32) -> bool {
        let s = self.sculpt;
        let brush = match (s.brush, flip) {
            (Brush::Raise, true) => Brush::Lower,
            (Brush::Lower, true) => Brush::Raise,
            (b, _) => b,
        };
        let t = self.edits.terrain.get_or_insert_with(|| Terrain::new(s.cell));
        t.sculpt(brush, x, z, s.size, s.strength * dt, level)
    }

    /// A whole stroke held still at (x, z) for `seconds`, 60 touches a second, as one undo step (the level scripts'
    /// `sculpt at`). Returns whether a height changed.
    pub(crate) fn stroke_at(&mut self, play: &mut crate::play::Play, x: f32, z: f32, seconds: f32) -> bool {
        if !self.can_sculpt() {
            self.say("Only a world of your own with a flat floor is sculpted");
            return false;
        }
        let before = self.edits.clone();
        let level = self.edits.terrain.as_ref().map_or(0.0, |t| t.height(x, z));
        let mut changed = false;
        for _ in 0..(seconds * 60.0).round().max(1.0) as usize {
            changed |= self.dab(x, z, 1.0 / 60.0, false, level);
        }
        if self.edits == before {
            self.edits = before;
            return false;
        }
        self.undo.push(before);
        self.redo.clear();
        self.apply(play);
        self.save_now();
        changed
    }

    /// The terrain's points made `cell` apart (the ground kept; one undo step), or the spacing a new terrain gets.
    pub(crate) fn respace(&mut self, play: &mut crate::play::Play, cell: f32) {
        self.sculpt.cell = cell;
        if self.edits.terrain.as_ref().is_some_and(|t| t.cell != cell) {
            self.change(play, |e| e.terrain = e.terrain.as_ref().map(|t| t.respaced(cell)));
        }
        self.say(format!("The terrain's points are {} apart", ui::number(cell)));
    }

    /// The sculpted ground taken away (one undo step): the floor flat again under the hills; its painted layers (part
    /// 40) are kept on it.
    pub(crate) fn flatten_all(&mut self, play: &mut crate::play::Play) {
        if self.edits.terrain.is_none() {
            self.say("The ground isn't sculpted");
            return;
        }
        self.change(play, |e| e.terrain = e.terrain.as_ref().filter(|t| !t.layers.is_empty() || t.has_paint()).map(Terrain::flattened));
        self.say("The sculpted ground is gone: the floor is flat again (Ctrl+Z brings it back)");
    }
}

/// T: sculpting on (dragging in the view sculpts the ground with the Inspector's Terrain brush) or off.
pub(crate) fn sculpt_toggle(ed: &mut Editor) {
    if !ed.sculpt.on && !ed.can_sculpt() {
        ed.say("Only a world of your own with a flat floor is sculpted");
        return;
    }
    ed.sculpt.on = !ed.sculpt.on;
    ed.measuring = false;
    if ed.sculpt.on {
        ed.texturing.on = false;
    }
    ed.say(if ed.sculpt.on { "Sculpting: drag in the view (Shift: Raise lowers, Lower raises; T again stops)" } else { "Sculpting off" });
}

/// The plant brush (docs/EDITOR-ROADMAP.md part 36, as Unity's Paint Trees): whether dragging in the view paints, the
/// disc world and foliage key it paints (a tile of the Project panel's Plants folder picks them), and the brush.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlantPaint {
    pub on: bool,
    pub world: u32,
    pub key: u32,
    pub brush: neopets_sim::level_edit::PlantBrush,
}

impl Default for PlantPaint {
    fn default() -> Self {
        // The Farm Road's pines (the racetrack's wood).
        PlantPaint { on: false, world: crate::play::race::PINE_WORLD, key: 4, brush: neopets_sim::level_edit::PlantBrush { radius: 8.0, density: 2.0, apart: 4.0, scale: [0.85, 1.0] } }
    }
}

/// The plant brush's sizes, densities (plants on each 100 square units), spacings and scale ranges, in turn (a click
/// on the Inspector's button, Shift+click back).
pub(crate) const PLANT_SIZES: [f32; 7] = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];
pub(crate) const PLANT_DENSITIES: [f32; 9] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];
pub(crate) const PLANT_APARTS: [f32; 9] = [0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0];
pub(crate) const PLANT_SCALES: [[f32; 2]; 7] = [[0.5, 0.75], [0.6, 1.0], [0.85, 1.0], [1.0, 1.0], [1.0, 1.5], [1.5, 2.5], [2.5, 4.0]];

/// A stroke of the plant brush: the edits before it (one undo step) and the time since the world last took them.
struct PlantStroke {
    before: Edits,
    since: f32,
}

impl Editor {
    /// The plants piece a dab at `centre` paints into: the picked one if it is the brush's plant, else the nearest of
    /// the brush's plant whose area the brush reaches, else a new one there.
    fn plant_target(&mut self, centre: Vec3) -> u32 {
        let (world, key, r) = (self.planting.world, self.planting.key, self.planting.brush.radius);
        let same = |p: &Piece| matches!(p, Piece::Plants(x) if x.world == world && x.key == key && x.fill == 0);
        if let Some(Sel::Piece(id)) = self.selected {
            if self.edits.pieces.get(&id).is_some_and(same) {
                return id;
            }
        }
        let near = self
            .edits
            .pieces
            .iter()
            .filter(|(_, p)| same(p))
            .map(|(&id, p)| {
                let at = p.place().at;
                let reach = 0.5 * p.place().size[0].max(p.place().size[2]) + r;
                (id, (at[0] - centre.x).hypot(at[2] - centre.z) - reach)
            })
            .filter(|(_, d)| *d <= 0.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((id, _)) = near {
            return id;
        }
        let id = self.edits.next_id();
        let at = [centre.x, centre.y, centre.z].map(|v| (v * 100.0).round() / 100.0);
        self.edits.pieces.insert(id, Piece::Plants(neopets_sim::level_edit::Plants::new(world, key, at, r)));
        id
    }

    /// One dab of the plant brush at `centre` (`erase`: the brush's plants in its circle taken away, and a piece left
    /// with none gone). Returns whether a plant came or went.
    fn plant_dab(&mut self, play: &crate::play::Play, centre: Vec3, erase: bool, seed: u32) -> bool {
        let (world, key, brush) = (self.planting.world, self.planting.key, self.planting.brush);
        if erase {
            let mut gone = 0;
            let mut empty = Vec::new();
            for (&id, p) in self.edits.pieces.iter_mut() {
                if let Piece::Plants(x) = p {
                    if x.world == world && x.key == key {
                        gone += x.erase(centre.x, centre.z, brush.radius);
                        if x.spots.is_empty() && x.fill == 0 {
                            empty.push(id);
                        }
                    }
                }
            }
            for id in empty {
                self.edits.pieces.remove(&id);
                self.selected = self.selected.filter(|s| *s != Sel::Piece(id));
            }
            return gone > 0;
        }
        let id = self.plant_target(centre);
        let Some(Piece::Plants(mut p)) = self.edits.pieces.get(&id).cloned() else { return false };
        let ground = |x: f32, z: f32| self.floor_under(play, x, z, centre.y + 8.0, None).unwrap_or(centre.y);
        let n = p.paint(centre.to_array(), &brush, seed, &ground);
        self.edits.pieces.insert(id, Piece::Plants(p));
        n > 0
    }

    /// A whole stroke held still at (x, z) for `seconds`, 60 dabs a second, as one undo step (the level scripts'
    /// `plants at` and `plants erase`). Returns how many plants the world's plants pieces have after it.
    pub(crate) fn plants_at(&mut self, play: &mut crate::play::Play, x: f32, z: f32, seconds: f32, erase: bool) -> usize {
        let y = self.floor_under(play, x, z, 1.0e6, None).unwrap_or(0.0);
        let before = self.edits.clone();
        for _ in 0..(seconds * 60.0).round().max(1.0) as usize {
            self.plant_seed = self.plant_seed.wrapping_add(1);
            let seed = self.plant_seed;
            self.plant_dab(play, Vec3::new(x, y, z), erase, seed);
        }
        if self.edits != before {
            self.undo.push(before);
            self.redo.clear();
            self.apply(play);
            self.save_now();
        }
        self.edits.pieces.values().map(|p| if let Piece::Plants(x) = p { x.spots.len() } else { 0 }).sum()
    }
}

/// B: painting plants on (dragging in the view paints the brush's plant; Shift+drag takes them away) or off.
pub(crate) fn plant_toggle(ed: &mut Editor) {
    ed.planting.on = !ed.planting.on;
    if ed.planting.on {
        ed.sculpt.on = false;
        ed.measuring = false;
        ed.texturing.on = false;
    }
    let name = neopets_sim::foliage::key_name(ed.planting.key);
    ed.say(if ed.planting.on { format!("Painting {name} of world {}: drag in the view (Shift: take them away; B again stops)", ed.planting.world) } else { "Painting plants off".to_string() });
}

/// A plant of the Project panel's Plants folder picked: the brush paints it (its scales the key's own range), and is on.
pub(crate) fn plant_pick(ed: &mut Editor, world: u32, key: u32, name: &str) {
    ed.planting.world = world;
    ed.planting.key = key;
    if let Some(k) = neopets_sim::foliage::kind(key) {
        ed.planting.brush.scale = [k.s0, neopets_sim::foliage::scale_max(&k)];
    }
    ed.planting.on = false;
    plant_toggle(ed);
    ed.say(format!("{name}: drag in the view to paint them (Shift: take them away; B stops)"));
}

/// The texture brush (docs/EDITOR-ROADMAP.md part 40, as Unity's Paint Texture): whether dragging in the view paints
/// the terrain's layers, the look it paints (a floor look, or with `texture` a disc world's ground texture, which a
/// tile of the Project panel's Ground textures folder picks; with `floor` the floor's own look, which takes the layers
/// away), one copy of its picture every `repeat` units, how far it reaches from its middle and its strength (how much
/// of the way to all of it a second paints at its middle).
#[derive(Clone, Copy, Debug)]
pub(crate) struct TexturePaint {
    pub on: bool,
    pub floor: bool,
    pub look: u32,
    pub texture: Option<GroundTexture>,
    pub repeat: f32,
    pub size: f32,
    pub strength: f32,
}

impl Default for TexturePaint {
    fn default() -> Self {
        TexturePaint { on: false, floor: false, look: 2, texture: None, repeat: neopets_sim::terrain::LOOK_REPEAT, size: 4.0, strength: 2.0 }
    }
}

/// The texture brush's sizes and strengths, in turn (a click on the Inspector's button, Shift+click back).
pub(crate) const TEXTURE_SIZES: [f32; 7] = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];
pub(crate) const TEXTURE_STRENGTHS: [f32; 7] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0];

impl TexturePaint {
    /// What it paints, as the Inspector and the messages say it.
    pub(crate) fn name(&self) -> String {
        if self.floor {
            return "the floor's own look".to_string();
        }
        match self.texture {
            Some(t) => format!("world {}'s ground texture {}", t.pack, t.group),
            None => format!("the {} look", neopets_sim::level_edit::GROUNDS.get(self.look as usize).copied().unwrap_or("stone")),
        }
    }

    fn layer(&self) -> Layer {
        Layer { look: self.look, texture: self.texture, repeat: self.repeat }
    }
}

impl Editor {
    /// The terrain layer the texture brush paints (a world with no terrain gets a flat one first): the one in its look,
    /// else a new one over the others (when all `LAYERS` are taken, one with no paint left gives up its place); 0 for
    /// the floor's own look.
    fn texture_layer(&mut self) -> Result<u32, String> {
        if self.texturing.floor {
            return Ok(0);
        }
        let want = self.texturing.layer();
        let cell = self.sculpt.cell;
        let t = self.edits.terrain.get_or_insert_with(|| Terrain::new(cell));
        if let Some((&k, _)) = t.layers.iter().find(|(_, l)| **l == want) {
            return Ok(k);
        }
        if t.layers.len() >= neopets_sim::terrain::LAYERS as usize {
            if let Some(k) = t.layers.keys().copied().find(|&k| !t.painted().any(|(l, ..)| l == k)) {
                t.layers.remove(&k);
            }
        }
        let k = match t.layers.keys().next_back() {
            None => 1,
            Some(&top) if top < neopets_sim::terrain::LAYERS => top + 1,
            Some(_) => (1..=neopets_sim::terrain::LAYERS).find(|k| !t.layers.contains_key(k)).ok_or_else(|| {
                format!("The ground has {} painted layers, the most: take one away (Shift+drag in its look) or paint in one of their looks", neopets_sim::terrain::LAYERS)
            })?,
        };
        t.layers.insert(k, want);
        Ok(k)
    }

    /// One touch of the texture brush at (x, z) over `dt` seconds (`erase`: its look's layer taken away there; the
    /// floor's own look takes every layer away anyway). Returns whether a weight changed.
    fn texture_dab(&mut self, x: f32, z: f32, dt: f32, erase: bool) -> bool {
        let s = self.texturing;
        let k = if erase && !s.floor {
            let want = s.layer();
            match self.edits.terrain.as_ref().and_then(|t| t.layers.iter().find(|(_, l)| **l == want).map(|(&k, _)| k)) {
                Some(k) => k,
                None => return false,
            }
        } else {
            match self.texture_layer() {
                Ok(k) => k,
                Err(e) => {
                    self.say(e);
                    return false;
                }
            }
        };
        let Some(t) = self.edits.terrain.as_mut() else { return false };
        t.paint(k, x, z, s.size, s.strength * dt, erase && k > 0)
    }

    /// A whole stroke of the texture brush held still at (x, z) for `seconds`, 60 touches a second, as one undo step
    /// (the level scripts' `texture at` and `texture erase`). Returns whether a weight changed.
    pub(crate) fn texture_at(&mut self, play: &mut crate::play::Play, x: f32, z: f32, seconds: f32, erase: bool) -> bool {
        if !self.can_sculpt() {
            self.say("Only a world of your own with a flat floor is painted with textures");
            return false;
        }
        let before = self.edits.clone();
        let mut changed = false;
        for _ in 0..(seconds * 60.0).round().max(1.0) as usize {
            changed |= self.texture_dab(x, z, 1.0 / 60.0, erase);
        }
        if self.edits == before {
            self.edits = before;
            return false;
        }
        self.undo.push(before);
        self.redo.clear();
        self.apply(play);
        self.save_now();
        changed
    }
}

/// L: painting the ground's textures on (dragging in the view paints the texture brush's look; Shift+drag takes it
/// away) or off.
pub(crate) fn texture_toggle(ed: &mut Editor) {
    if !ed.texturing.on && !ed.can_sculpt() {
        ed.say("Only a world of your own with a flat floor is painted with textures");
        return;
    }
    ed.texturing.on = !ed.texturing.on;
    if ed.texturing.on {
        ed.sculpt.on = false;
        ed.planting.on = false;
        ed.measuring = false;
    }
    let name = ed.texturing.name();
    ed.say(if ed.texturing.on { format!("Painting {name}: drag in the view (Shift: take it away; L again stops)") } else { "Painting textures off".to_string() });
}

/// A repeat as the files keep it: to a hundredth of a unit, within `REPEATS`.
pub(crate) fn repeat_of(r: f32) -> f32 {
    let (lo, hi) = neopets_sim::terrain::REPEATS;
    ((r * 100.0).round() / 100.0).clamp(lo, hi)
}

/// The texture brush's look: a floor look, or a disc world's ground texture; it is on after.
pub(crate) fn texture_brush(ed: &mut Editor, look: u32, texture: Option<GroundTexture>, repeat: f32) {
    ed.texturing.floor = false;
    ed.texturing.look = look;
    ed.texturing.texture = texture;
    ed.texturing.repeat = repeat_of(repeat);
    if !ed.texturing.on {
        texture_toggle(ed);
    } else {
        let name = ed.texturing.name();
        ed.say(format!("Painting {name}: drag in the view (Shift: take it away; L stops)"));
    }
}

/// A ground texture of the Project panel's Ground textures folder picked (part 40): the picked ground paint takes it,
/// one copy every `repeat` units as its world lays it; else the texture brush paints it, and is on.
pub(crate) fn texture_pick(ed: &mut Editor, play: &mut crate::play::Play, world: u32, group: u32, repeat: f32, name: &str) {
    let texture = Some(GroundTexture { pack: world, group });
    let repeat = repeat_of(repeat);
    let paint = matches!(ed.selected, Some(Sel::Piece(id)) if matches!(ed.edits.pieces.get(&id), Some(Piece::Paint(_))));
    if paint {
        piece_change(ed, play, |p| {
            if let Piece::Paint(x) = p {
                x.look = 0;
                x.texture = texture;
                x.repeat = repeat;
            }
        });
        ed.say(format!("{name}: the picked paint takes it, one copy every {} units", ui::number(repeat)));
        return;
    }
    texture_brush(ed, 0, texture, repeat);
    if ed.texturing.on {
        ed.say(format!("{name}: drag in the view to paint it on the ground (Shift: take it away; L stops)"));
    }
}

/// Where the mouse's ray meets the ground: a user's flat world's land, else the floor the editor finds (a disc
/// world's ground and the solids), looked for every half unit out to 400.
fn brush_point(ed: &Editor, play: &crate::play::Play, o: Vec3, d: Vec3) -> Option<Vec3> {
    if play.world.flat_land().is_some() {
        return land_point(play, o, d);
    }
    (1..=800).map(|k| o + d * k as f32 * 0.5).find_map(|p| ed.floor_under(play, p.x, p.z, p.y + 0.5, None).filter(|h| p.y <= h + 0.05).map(|h| Vec3::new(p.x, h, p.z)))
}

/// Where the mouse's ray meets a user's flat world's land (its floor, hills and terrain), within 1000 units.
fn land_point(play: &crate::play::Play, o: Vec3, d: Vec3) -> Option<Vec3> {
    let land = play.world.flat_land()?;
    let above = |t: f32| {
        let p = o + d * t;
        p.y - land.height(p.x, p.z)
    };
    if above(0.0) <= 0.0 {
        return None;
    }
    let mut t = 0.0;
    while t < 1000.0 {
        let next = t + 0.5;
        if above(next) <= 0.0 {
            let (mut a, mut b) = (t, next);
            for _ in 0..20 {
                let m = (a + b) * 0.5;
                if above(m) > 0.0 {
                    a = m;
                } else {
                    b = m;
                }
            }
            let p = o + d * b;
            return (p.x.abs() <= neopets_sim::terrain::HALF && p.z.abs() <= neopets_sim::terrain::HALF).then(|| Vec3::new(p.x, land.height(p.x, p.z), p.z));
        }
        t = next;
    }
    None
}

/// M: the measuring tool on (clicks in the view set its ends) or off.
pub(crate) fn measure_toggle(ed: &mut Editor) {
    ed.measuring = !ed.measuring;
    ed.measure = None;
    ed.say(if ed.measuring { "Measuring: click two places in the view (M again stops)" } else { "Measuring off" });
}

/// [ and ]: what is picked turned a quarter round the up axis (`deg` -90 or 90), about the main thing's point.
pub(crate) fn quarter_turn(ed: &mut Editor, play: &mut crate::play::Play, deg: f32) {
    let Some(sel) = ed.selected else { return };
    let Some(mut p) = ed.place_of(play, sel) else { return };
    p.turn[0] = wrap_degrees(p.turn[0] + deg);
    // Part 56: a kit piece turned meets the kit pieces near it again (not those turned with it).
    if let Sel::Piece(id) = sel {
        let except: Vec<u32> = std::iter::once(id).chain(ed.picked().into_iter().filter_map(|s| if let Sel::Piece(i) = s { Some(i) } else { None })).collect();
        p = ed.kit_snapped(id, p, &except).0;
    }
    ed.place_picked(play, sel, p);
}

/// Places for several picked things as one change.
fn places_change(ed: &mut Editor, play: &mut crate::play::Play, places: Vec<(Sel, Place)>) {
    if places.is_empty() {
        return;
    }
    ed.undo.push(ed.edits.clone());
    ed.redo.clear();
    for (s, p) in places {
        Editor::set_place(&mut ed.edits, s, p);
    }
    ed.apply(play);
    ed.save_now();
}

/// The Inspector's Align (part 29): every picked thing's own point put level with the main one's along world axis
/// `k` (0 x, 1 y, 2 z).
pub(crate) fn align_picked(ed: &mut Editor, play: &mut crate::play::Play, k: usize) {
    let Some(main) = ed.selected.and_then(|s| ed.place_of(play, s)) else { return };
    let others = ed.picked().into_iter().skip(1).filter_map(|s| Some((s, ed.place_of(play, s)?))).map(|(s, mut p)| {
        p.at[k] = main.at[k];
        (s, p)
    });
    let places: Vec<(Sel, Place)> = others.collect();
    let n = places.len();
    places_change(ed, play, places);
    ed.say(if n == 0 { "Pick two things or more to line them up".to_string() } else { format!("{n} lined up with the first along {}", ["x", "y", "z"][k]) });
}

/// The Inspector's Spread (part 29): the picked things, in their order along world axis `k`, spaced evenly between
/// the two at the ends (which stay).
pub(crate) fn spread_picked(ed: &mut Editor, play: &mut crate::play::Play, k: usize) {
    let mut all: Vec<(Sel, Place)> = ed.picked().into_iter().filter_map(|s| Some((s, ed.place_of(play, s)?))).collect();
    if all.len() < 3 {
        ed.say("Pick three things or more to space them out");
        return;
    }
    all.sort_by(|a, b| a.1.at[k].total_cmp(&b.1.at[k]));
    let (lo, hi, n) = (all[0].1.at[k], all[all.len() - 1].1.at[k], all.len() - 1);
    for (i, (_, p)) in all.iter_mut().enumerate() {
        p.at[k] = round2(lo + (hi - lo) * i as f32 / n as f32);
    }
    places_change(ed, play, all);
    ed.say(format!("Spaced evenly along {}", ["x", "y", "z"][k]));
}

/// The Inspector's Copies (part 29): `N X Y Z` copies of the picked piece, each X Y Z on from the one before, as one
/// change (the piece stays picked).
pub(crate) fn array_copies(ed: &mut Editor, play: &mut crate::play::Play, text: &str) -> Result<(), String> {
    let w: Vec<f32> = text.split_whitespace().map(|x| x.parse::<f32>().map_err(|_| format!("\"{x}\" isn't a number"))).collect::<Result<_, _>>()?;
    let [n, x, y, z] = w[..] else { return Err("Copies are typed as N X Y Z: how many, and how far each goes on from the one before".into()) };
    if n.fract() != 0.0 || !(1.0..=100.0).contains(&n) {
        return Err("1 to 100 copies".into());
    }
    let Some(Sel::Piece(id)) = ed.selected else { return Err("Copies are made of one of the pieces added (not the level's own)".into()) };
    let Some(piece) = ed.edits.pieces.get(&id).cloned() else { return Ok(()) };
    let name = ed.edits.name(id).map(str::to_string);
    let first = ed.edits.next_id();
    let step = Vec3::new(x, y, z);
    ed.change(play, |e| {
        for i in 1..=n as u32 {
            let mut p = piece.clone();
            let at = Vec3::from(p.place().at) + step * i as f32;
            p.place_mut().at = at.to_array().map(round2);
            e.pieces.insert(first + i - 1, p);
            if let Some(nm) = &name {
                e.names.insert(first + i - 1, format!("{nm} ({i})"));
            }
            let up = e.in_group(id);
            e.set_group(first + i - 1, up);
        }
    });
    ed.say(format!("{} copies made ({first} to {})", n as u32, first + n as u32 - 1));
    Ok(())
}

/// Ctrl+D: the picked piece copied beside itself (a width along its own x) and picked.
fn duplicate(ed: &mut Editor, play: &mut crate::play::Play) {
    let Some(sel) = ed.selected else { return };
    // A path's point copies its path.
    let (Sel::Piece(id) | Sel::PathPoint(id, _)) = sel else {
        // Report 405: the level's own model or scenery piece is copied as one of the user's pieces, beside it.
        let Some(mut a) = ed.copy_of_original(play, sel) else {
            ed.say("Only the level's own models and scenery pieces can be copied (this one has no model)");
            return;
        };
        let (m, lo, hi) = ed.added_box(&a);
        let width = m.transform_vector3(Vec3::X * (hi.x - lo.x)).length().max(1.0);
        let [x, ..] = a.place.axes();
        a.place.at = (Vec3::from(a.place.at) + Vec3::from(x).normalize_or(Vec3::X) * width).to_array();
        let new = ed.edits.next_id();
        ed.change(play, |e| {
            e.pieces.insert(new, Piece::Added(a));
        });
        ed.pick_only(Sel::Piece(new));
        ed.say(format!("Copied to {new}: a copy of the level's own {}, one of your own pieces", if matches!(sel, Sel::Object(_)) { "model" } else { "scenery piece" }));
        return;
    };
    let Some(mut piece) = ed.edits.pieces.get(&id).cloned() else { return };
    let new = ed.edits.next_id();
    let width = match &piece {
        Piece::Added(a) => {
            let (m, lo, hi) = ed.added_box(a);
            (m.transform_vector3(Vec3::X * (hi.x - lo.x))).length().max(1.0)
        }
        Piece::Solid(s) => s.place.size[0],
        Piece::Event(e) => e.place.size[0].max(2.0),
        Piece::Point(_) | Piece::Save(_) => 2.0,
        Piece::Path(x) => x.width * 2.0,
        Piece::Door(d) => d.place.size[0] + 1.0,
        Piece::Chest(_) => 4.0,
        Piece::Dig(_) => 5.0,
        Piece::Breakable(_) => 3.0,
        Piece::Hill(h) => h.place.size[0],
        Piece::Water(w) => w.place.size[0],
        Piece::Cut(k) => k.place.size[0],
        Piece::Camera(_) | Piece::Lamp(_) | Piece::Effect(_) => 2.0,
        Piece::HazeZone(z) => z.place.size[0],
        Piece::LightZone(z) => z.place.size[0],
        Piece::MusicZone(z) => z.place.size[0],
        Piece::Fall(f) => f.place.size[0],
        Piece::Boss(_) => 4.0,
        Piece::Paint(p) => p.place.size[0],
        Piece::Talk(_) | Piece::Quest(_) => 2.0,
        Piece::Spawner(x) => x.place.size[0],
        Piece::Shop(x) => x.place.size[0],
        Piece::Hazard(x) => x.place.size[0],
        Piece::Plants(x) => x.place.size[0],
        Piece::Game(x) => x.place.size[0].max(2.0),
        Piece::Climb(x) => x.place.size[0].max(2.0),
        Piece::Mover(_) => 2.0,
        Piece::Book(b) => b.place.size[0].max(2.0),
        Piece::Sign(_) => 2.0,
        Piece::MapIcon(_) => 2.0,
        Piece::Puzzle(x) => x.place.size[0].max(2.0),
        Piece::Mode(_) => 2.0,
        Piece::List(_) => 2.0,
    };
    {
        let place = piece.place_mut();
        let [x, ..] = place.axes();
        place.at = (Vec3::from(place.at) + Vec3::from(x) * width).to_array();
    }
    // A name is copied as Unity copies one: "Lucy (1)".
    let name = ed.edits.name(id).map(|n| format!("{n} (1)"));
    ed.change(play, |e| {
        e.pieces.insert(new, piece);
        if let Some(n) = name {
            e.names.insert(new, n);
        }
        // In the group the piece is in (part 43), as Unity's copy keeps its parent.
        let up = e.in_group(id);
        e.set_group(new, up);
    });
    ed.pick_only(Sel::Piece(new));
    ed.say(format!("Copied to {new}"));
}

/// The editor's clipboard (docs/EDITOR-ROADMAP.md part 33, as Unity's copy and paste): the pieces Ctrl+C copied, as
/// text (`prefab::Copied`), kept in the levels folder so they paste into any world, in this run or the next; the text
/// can be read and written by hand.
pub fn clip_path() -> PathBuf {
    folder().join("clipboard.txt")
}

/// The prefabs (part 33, as Unity's): each a file of copied pieces about their middle, named as the Project panel's
/// Prefabs folder shows it.
pub fn prefab_folder() -> PathBuf {
    folder().join("prefabs")
}

/// The world files exported, which the Project panel's World files folder lists to bring in (part 33).
pub fn world_folder() -> PathBuf {
    folder().join("worlds")
}

/// A name fit for a file: letters, digits, spaces, '-', '_', '(' and ')' kept, the rest left out; None if nothing is
/// left.
pub(crate) fn file_name(name: &str) -> Option<String> {
    let s: String = name.chars().filter(|c| c.is_alphanumeric() || " -_()".contains(*c)).collect();
    let s = s.trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// The user's pieces picked (a path's point picked counts as its path), each once, the main one first.
fn picked_pieces(ed: &Editor) -> Vec<u32> {
    let mut out = Vec::new();
    for s in ed.picked() {
        if let Sel::Piece(id) | Sel::PathPoint(id, _) = s {
            if !out.contains(&id) && ed.edits.pieces.contains_key(&id) {
                out.push(id);
            }
        }
    }
    out
}

fn pieces_word(n: usize) -> String {
    format!("{n} piece{}", if n == 1 { "" } else { "s" })
}

/// The picked things to keep (report 405): the user's own pieces as they are, and the level's own placed objects and
/// scenery pieces as copies of their looks where they stand (`copy_of_original`). The copied pieces, how many, and
/// how many of them are copies of the level's own.
fn picked_copied(ed: &mut Editor, play: &crate::play::Play) -> (Copied, usize, usize) {
    let own = picked_pieces(ed);
    let originals: Vec<Added> = ed.picked().into_iter().filter_map(|s| ed.copy_of_original(play, s)).collect();
    if originals.is_empty() {
        return (Copied::of(&ed.edits, ed.pack, &own), own.len(), 0);
    }
    let mut edits = ed.edits.clone();
    let mut ids = own;
    let made = originals.len();
    for a in originals {
        let id = edits.next_id();
        edits.pieces.insert(id, Piece::Added(a));
        ids.push(id);
    }
    (Copied::of(&edits, ed.pack, &ids), ids.len(), made)
}

/// "N pieces", and how many were copied from the level's own things.
fn copied_word(n: usize, originals: usize) -> String {
    match originals {
        0 => pieces_word(n),
        k if k == n => format!("{} (copies of the level's own)", pieces_word(n)),
        k => format!("{} ({k} of them copies of the level's own)", pieces_word(n)),
    }
}

/// Ctrl+C: the picked pieces to the clipboard; Ctrl+X (`cut`): and taken away, as one undo step.
pub(crate) fn clip_copy(ed: &mut Editor, play: &mut crate::play::Play, cut: bool) {
    // Report 405: the level's own models and scenery pieces are copied too, as the user's own copies of them.
    let (c, count, originals) = picked_copied(ed, play);
    if count == 0 {
        ed.say("Pick some things to copy: your own pieces, or the level's own models and scenery pieces");
        return;
    }
    let ids = picked_pieces(ed);
    if let Err(e) = std::fs::create_dir_all(folder()).and_then(|_| std::fs::write(clip_path(), c.to_text())) {
        ed.say(format!("The clipboard ({}) couldn't be written: {e}", clip_path().display()));
        return;
    }
    let n = copied_word(count, originals);
    if cut && ids.is_empty() {
        ed.say(format!("Copied {n}: the level's own things stay (Delete hides them); Ctrl+V pastes the copies"));
        return;
    }
    if cut {
        ed.change(play, |e| {
            for id in &ids {
                e.pieces.remove(id);
                e.names.remove(id);
                e.anim_names.retain(|(who, _), _| *who != Some(*id));
            }
        });
        ed.selected = None;
        ed.also.clear();
        ed.say(format!("Cut {n}: Ctrl+V puts them back, here or in another world"));
    } else {
        ed.say(format!("Copied {n}: Ctrl+V pastes them, here or in another world"));
    }
}

/// Copied pieces put into this world moved by `by` (one undo step) and picked. Returns their ids.
fn put_copied(ed: &mut Editor, play: &mut crate::play::Play, c: &Copied, by: [f32; 3], what: &str) -> Vec<u32> {
    if c.pieces.is_empty() {
        ed.say(format!("{what} has no pieces"));
        return Vec::new();
    }
    let pack = ed.pack;
    let mut new = Vec::new();
    ed.change(play, |e| new = c.paste(e, pack, by));
    if let Some((&first, rest)) = new.split_first() {
        ed.pick_only(Sel::Piece(first));
        ed.also = rest.iter().map(|&i| Sel::Piece(i)).collect();
    }
    let last = new.last().copied().unwrap_or(0);
    let ids = if new.len() > 1 { format!("{}-{last}", new[0]) } else { last.to_string() };
    ed.say(format!("{what}: {} put in ({ids})", pieces_word(new.len())));
    new
}

/// Ctrl+V: the clipboard's pieces into this world where they were copied (with `at`, their middle there), picked.
pub(crate) fn clip_paste(ed: &mut Editor, play: &mut crate::play::Play, at: Option<Vec3>) -> Vec<u32> {
    let Ok(text) = std::fs::read_to_string(clip_path()) else {
        ed.say("The clipboard is empty: Ctrl+C copies the pieces picked");
        return Vec::new();
    };
    match Copied::read(&text) {
        Ok(c) => {
            let by = at.map_or([0.0; 3], |a| (a - Vec3::from(c.middle)).to_array());
            put_copied(ed, play, &c, by, "Pasted")
        }
        Err(e) => {
            ed.say(format!("The clipboard ({}) can't be read: {e}", clip_path().display()));
            Vec::new()
        }
    }
}

/// The picked pieces saved as a prefab (about their middle) in the prefabs folder, named `name`, or the main piece's
/// name, or "Prefab N"; one of that name is replaced. Returns its file.
pub(crate) fn prefab_save(ed: &mut Editor, play: &crate::play::Play, name: Option<&str>) -> Option<PathBuf> {
    // Report 405: the level's own models and scenery pieces picked go in too, as copies of their looks.
    let (c, count, originals) = picked_copied(ed, play);
    if count == 0 {
        ed.say("Pick some things to make a prefab of: your own pieces, or the level's own models and scenery pieces");
        return None;
    }
    let ids = picked_pieces(ed);
    let dir = prefab_folder();
    let name = name.and_then(file_name).or_else(|| ids.first().and_then(|&id| ed.edits.name(id)).and_then(file_name));
    let name = name.unwrap_or_else(|| (1..).map(|k| format!("Prefab {k}")).find(|n| !dir.join(format!("{n}.txt")).exists()).unwrap_or_default());
    let file = dir.join(format!("{name}.txt"));
    let c = c.centred();
    if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&file, c.to_text())) {
        ed.say(format!("The prefab couldn't be saved to {}: {e}", file.display()));
        return None;
    }
    ed.prefabs_changed = true;
    ed.say(format!("Prefab \"{name}\" saved ({}): the Project panel's Prefabs folder puts it in any world", copied_word(count, originals)));
    Some(file)
}

/// Prefab file `file` put into this world with its middle at `at` (one undo step), its pieces picked.
pub(crate) fn prefab_place(ed: &mut Editor, play: &mut crate::play::Play, file: &std::path::Path, at: [f32; 3]) -> Vec<u32> {
    let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    // Part 80: a template (the Project panel's Templates folder) is filled in with its blanks' defaults first.
    if crate::templates::is_template_file(file) {
        return match crate::templates::editor_copied(&ed.edits, ed.pack, file) {
            Ok((c, values)) => {
                let new = put_copied(ed, play, &c, at, &format!("Template \"{name}\""));
                if !new.is_empty() && !values.is_empty() {
                    ed.say(format!("Template \"{name}\": {} put in ({values})", pieces_word(new.len())));
                }
                new
            }
            Err(e) => {
                ed.say(format!("Template \"{name}\" can't be put in: {e}"));
                Vec::new()
            }
        };
    }
    match std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|t| Copied::read(&t)) {
        Ok(c) => {
            let by = (Vec3::from(at) - Vec3::from(c.middle)).to_array();
            put_copied(ed, play, &c, by, &format!("Prefab \"{name}\""))
        }
        Err(e) => {
            ed.say(format!("Prefab \"{name}\" can't be read: {e}"));
            Vec::new()
        }
    }
}

/// A prefab from the Project panel: double-clicked, ahead of the camera on the floor; dragged, where it is let go.
pub(crate) fn prefab_drop(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, toward: Option<Vec3>, file: &std::path::Path) {
    let (at, _) = spot_ahead(ed, play, camera, toward);
    prefab_place(ed, play, file, at);
}

/// World `pack` (one of the user's) as a world file's text, from its level file and land file as saved, and the name
/// its file is given (the world's).
pub(crate) fn world_file(pack: u32) -> Result<(String, String), String> {
    if !crate::play::quests::is_user_world(pack) {
        return Err(format!("world {pack} is a world of the disc; only the user's own worlds are exported"));
    }
    // The racetrack as it stands, the code's pieces with it (report 396).
    let level = if pack == crate::play::race::RACE_WORLD {
        racetrack_edits().write()
    } else {
        std::fs::read_to_string(path(pack)).map_err(|e| format!("{}: {e}", path(pack).display()))?
    };
    let land = std::fs::read(land_path(pack)).ok();
    let name = Edits::parse(&level).0.level.and_then(|l| file_name(&l.name)).unwrap_or_else(|| format!("World {pack}"));
    Ok((name, WorldFile { from: pack, level, land }.to_text()))
}

/// A world file's text brought in as a new world of the user's (the first free number): its level file and land file
/// written, its `go`s and `warp`s to itself sent to the new number. Returns the new world and how many of its lines
/// couldn't be read (left out, as a level file's are).
pub(crate) fn world_import_text(text: &str) -> Result<(u32, usize), String> {
    use crate::play::quests::{USER_WORLDS, USER_WORLD_COUNT};
    let w = WorldFile::read(text)?;
    let (mut edits, errors) = Edits::parse(&w.level);
    if edits.level.is_none() {
        return Err("it holds no world of the user's (its level has no name line)".into());
    }
    let pack = (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).find(|p| !path(*p).exists()).ok_or("there are a thousand worlds already")?;
    neopets_sim::prefab::rehome(&mut edits, w.from, pack);
    if let (Some(t), Some(land)) = (edits.terrain.as_mut(), w.land.as_deref()) {
        t.read_bytes(land).map_err(|e| format!("its land: {e}"))?;
    }
    save(pack, &edits)?;
    Ok((pack, errors.len()))
}

/// The World section's Export: this world written to the worlds folder as a world file named after it (one of that
/// name replaced). Returns the file.
pub(crate) fn world_export(ed: &mut Editor) -> Option<PathBuf> {
    match world_file(ed.pack) {
        Ok((name, text)) => {
            let file = world_folder().join(format!("{name}.world"));
            match std::fs::create_dir_all(world_folder()).and_then(|_| std::fs::write(&file, text)) {
                Ok(()) => {
                    ed.prefabs_changed = true;
                    ed.say(format!("World saved as {}: the Project panel's World files folder brings it in as a new world, in this copy of the game or another", file.display()));
                    Some(file)
                }
                Err(e) => {
                    ed.say(format!("{}: {e}", file.display()));
                    None
                }
            }
        }
        Err(e) => {
            ed.say(e);
            None
        }
    }
}

/// Part 64: how many versions of a world are kept (the newest; older ones go as a new one is kept).
pub(crate) const VERSIONS_KEPT: usize = 40;

/// Part 64: a world's versions' folder, `versions/<pack>` in the levels folder. Each version is `<seconds>-saved.txt`
/// (File > Save) or `<seconds>-opened.txt` (the world as the editor first found it in a run), with its land beside it
/// (`.land`) when it has sculpted ground.
pub(crate) fn versions_folder(pack: u32) -> PathBuf {
    folder().join("versions").join(pack.to_string())
}

/// Part 64: a version kept of a world.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Version {
    pub file: PathBuf,
    /// When it was kept, in seconds since 1970.
    pub time: u64,
    /// Kept by File > Save (else as the editor found the world).
    pub saved: bool,
}

/// A version's file name read: its time and whether it was saved.
fn version_name(name: &str) -> Option<(u64, bool)> {
    let (t, kind) = name.strip_suffix(".txt")?.split_once('-')?;
    let saved = match kind {
        "saved" => true,
        "opened" => false,
        _ => return None,
    };
    Some((t.parse().ok()?, saved))
}

/// A world's versions, the newest first.
pub(crate) fn versions(pack: u32) -> Vec<Version> {
    let mut all: Vec<Version> = std::fs::read_dir(versions_folder(pack))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|d| {
            let (time, saved) = version_name(&d.file_name().to_string_lossy())?;
            Some(Version { file: d.path(), time, saved })
        })
        .collect();
    all.sort_by(|a, b| b.time.cmp(&a.time));
    all
}

/// Seconds since 1970.
pub(crate) fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// How long ago a time was, said plainly: "just now", "5 min ago", "3 hours ago", "2 days ago".
pub(crate) fn ago(then: u64, now: u64) -> String {
    let s = now.saturating_sub(then);
    match s {
        0..60 => "just now".to_string(),
        60..7200 => format!("{} min ago", s / 60),
        7200..172_800 => format!("{} hours ago", s / 3600),
        _ => format!("{} days ago", s / 86_400),
    }
}

/// A world's state as a version keeps it: its level text and its land's heights.
fn state_of(edits: &Edits) -> (String, Option<Vec<u8>>) {
    (edits.write(), edits.terrain.as_ref().map(Terrain::to_bytes))
}

/// A version's state read back.
fn version_state(v: &Version) -> Option<(String, Option<Vec<u8>>)> {
    let text = std::fs::read_to_string(&v.file).ok()?;
    Some((text, std::fs::read(v.file.with_extension("land")).ok()))
}

/// Part 64: keeps a version of a world's state, unless the newest version already holds it; the ones past
/// `VERSIONS_KEPT` go. Returns the new version's file.
pub(crate) fn keep_version(pack: u32, state: &(String, Option<Vec<u8>>), saved: bool) -> Result<Option<PathBuf>, String> {
    if received().is_some() {
        return Err("this computer is in the host's game, whose levels are the host's: nothing is saved here".into());
    }
    let all = versions(pack);
    if all.first().and_then(version_state).as_ref() == Some(state) {
        return Ok(None);
    }
    let dir = versions_folder(pack);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Newer than the newest, so that two kept in one second stay in order.
    let time = now_secs().max(all.first().map_or(0, |v| v.time + 1));
    let file = dir.join(format!("{time}-{}.txt", if saved { "saved" } else { "opened" }));
    if let Some(land) = &state.1 {
        std::fs::write(file.with_extension("land"), land).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, &state.0).map_err(|e| e.to_string())?;
    // Past VERSIONS_KEPT the oldest kept as the world was found go first (the editor keeps one each run, and part 67
    // one before each batch of operations, which an AI may send many of), then the oldest saves.
    let over = (all.len() + 1).saturating_sub(VERSIONS_KEPT);
    for old in all.iter().rev().filter(|v| !v.saved).chain(all.iter().rev().filter(|v| v.saved)).take(over) {
        let _ = std::fs::remove_file(&old.file);
        let _ = std::fs::remove_file(old.file.with_extension("land"));
    }
    Ok(Some(file))
}

/// Bug report 406 ("If I close my editor it forgets the undo and redos"): how many of a world's undo steps are kept
/// when the editor closes on it (the newest), and as many redo steps (the nearest).
pub(crate) const HISTORY_KEPT: usize = 100;

/// The first line of a world's kept steps' list (`history_folder`).
const HISTORY_HEADER: &str = "neo-rs editor history 1";

/// Report 406: a world's undo and redo steps as the editor closed on it, and the world as it was then (its level text
/// and land), which tells whether its file was changed while the editor was shut.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Kept {
    pub undo: Vec<Edits>,
    pub redo: Vec<Edits>,
    pub now: (String, Option<Vec<u8>>),
}

/// Report 406: a world's kept steps in the levels folder, `history/<pack>`: `steps.txt` names the world as the editor
/// left it (`now`) and each undo and redo step (the oldest first, in the order the editor holds them), each a state
/// `<name>.txt` with its land beside it (`<name>.land`) when it has sculpted ground; a state's name is made from what
/// it holds, so a state kept again is written once.
pub(crate) fn history_folder(pack: u32) -> PathBuf {
    folder().join("history").join(pack.to_string())
}

/// Whether the steps are kept in the levels folder as well as for the run: not in a host's game (its levels are the
/// host's), and not in a test's run (a script's) unless NEOPETS_EDITOR_HISTORY asks for it.
fn history_on_disc() -> bool {
    edits_on() && received().is_none() && (!scripted() || crate::envs::var_os("NEOPETS_EDITOR_HISTORY").is_some())
}

/// A state's file name: 64-bit FNV-1a of its text and land, in hex.
fn state_name(state: &(String, Option<Vec<u8>>)) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: u8| {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    state.0.bytes().for_each(&mut eat);
    if let Some(land) = &state.1 {
        // 0xFF is never in UTF-8 text: the land can't run into the text.
        eat(0xFF);
        land.iter().copied().for_each(&mut eat);
    }
    format!("{h:016x}")
}

/// A state's edits: its text read, and its land's heights (None when the land doesn't fit its terrain).
fn state_edits(state: &(String, Option<Vec<u8>>)) -> Option<Edits> {
    let (mut edits, _) = Edits::parse(&state.0);
    if let (Some(t), Some(land)) = (edits.terrain.as_mut(), state.1.as_deref()) {
        t.read_bytes(land).ok()?;
    }
    Some(edits)
}

/// Report 406: a world's steps trimmed to the kept ones (`HISTORY_KEPT`): the oldest undo steps and the farthest redo
/// steps go.
fn trim_history(undo: &mut Vec<Edits>, redo: &mut Vec<Edits>) {
    undo.drain(..undo.len().saturating_sub(HISTORY_KEPT));
    redo.drain(..redo.len().saturating_sub(HISTORY_KEPT));
}

/// Report 406: the editor closing: its world's undo and redo steps (the newest `HISTORY_KEPT` of each) kept for its next
/// opening in this run, and written to the levels folder.
fn keep_history(ed: &mut Editor) {
    let (mut undo, mut redo) = (std::mem::take(&mut ed.undo), std::mem::take(&mut ed.redo));
    trim_history(&mut undo, &mut redo);
    let kept = Kept { undo, redo, now: state_of(&ed.edits) };
    if history_on_disc() {
        if let Err(e) = write_history(ed.pack, &kept) {
            warn!("World {}'s undo steps couldn't be kept in {}: {e}", ed.pack, history_folder(ed.pack).display());
        }
    }
    ed.kept.insert(ed.pack, kept);
}

/// Report 406: the game quitting with the editor open: its world's steps written to the levels folder (the editor's own
/// are left as they are).
pub fn keep_history_on_exit(mut exit: MessageReader<AppExit>, ed: Res<Editor>) {
    if exit.read().count() == 0 || !ed.open || !history_on_disc() {
        return;
    }
    let (mut undo, mut redo) = (ed.undo.clone(), ed.redo.clone());
    trim_history(&mut undo, &mut redo);
    if let Err(e) = write_history(ed.pack, &Kept { undo, redo, now: state_of(&ed.edits) }) {
        warn!("World {}'s undo steps couldn't be kept in {}: {e}", ed.pack, history_folder(ed.pack).display());
    }
}

/// Report 406: a world's kept steps written to its folder (`history_folder`): the states not there yet, then the list,
/// then the states no longer named go. A world with no steps has no folder.
pub(crate) fn write_history(pack: u32, kept: &Kept) -> Result<(), String> {
    write_history_in(&history_folder(pack), kept)
}

/// `write_history` into folder `dir`.
fn write_history_in(dir: &std::path::Path, kept: &Kept) -> Result<(), String> {
    if kept.undo.is_empty() && kept.redo.is_empty() {
        return match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut named = std::collections::HashSet::new();
    let mut put = |state: &(String, Option<Vec<u8>>)| -> Result<String, String> {
        let name = state_name(state);
        if named.insert(name.clone()) && !dir.join(format!("{name}.txt")).exists() {
            if let Some(land) = &state.1 {
                std::fs::write(dir.join(format!("{name}.land")), land).map_err(|e| e.to_string())?;
            }
            // The text last, through a file of its own: a state is there only once whole.
            let tmp = dir.join(format!("{name}.tmp"));
            std::fs::write(&tmp, &state.0).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, dir.join(format!("{name}.txt"))).map_err(|e| e.to_string())?;
        }
        Ok(name)
    };
    let mut list = format!("{HISTORY_HEADER}\nnow {}\n", put(&kept.now)?);
    for (word, steps) in [("undo", &kept.undo), ("redo", &kept.redo)] {
        list.push_str(word);
        for e in steps {
            list.push(' ');
            list.push_str(&put(&state_of(e))?);
        }
        list.push('\n');
    }
    let tmp = dir.join("steps.tmp");
    std::fs::write(&tmp, list).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dir.join("steps.txt")).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let stem = file.split('.').next().unwrap_or_default();
        if file != "steps.txt" && !named.contains(stem) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    Ok(())
}

/// Report 406: a world's kept steps read from its folder; None when there are none, or the list or one of its states
/// can't be read (the steps are then dropped, not guessed at).
pub(crate) fn read_history(pack: u32) -> Option<Kept> {
    read_history_in(&history_folder(pack))
}

/// `read_history` from folder `dir`.
fn read_history_in(dir: &std::path::Path) -> Option<Kept> {
    let list = std::fs::read_to_string(dir.join("steps.txt")).ok()?;
    let mut lines = list.lines();
    if lines.next()? != HISTORY_HEADER {
        return None;
    }
    let state = |name: &str| -> Option<(String, Option<Vec<u8>>)> {
        let text = std::fs::read_to_string(dir.join(format!("{name}.txt"))).ok()?;
        let land = std::fs::read(dir.join(format!("{name}.land"))).ok();
        Some((text, land))
    };
    let mut kept = Kept::default();
    for line in lines {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("now") => kept.now = state(words.next()?)?,
            Some("undo") => kept.undo = words.map(|n| state(n).as_ref().and_then(state_edits)).collect::<Option<_>>()?,
            Some("redo") => kept.redo = words.map(|n| state(n).as_ref().and_then(state_edits)).collect::<Option<_>>()?,
            _ => {}
        }
    }
    Some(kept)
}

/// Report 406: the editor opening on world `pack`, whose state is `now`: the undo and redo steps kept from when it last
/// closed on it (this run's, else the levels folder's), and whether the world's file was changed while it was shut. A
/// change made meanwhile (a text editor, an AI's tools, another copy of the game) is one more undo step, as the open
/// editor reads such a change (`reload`): Ctrl+Z goes back to the world as the editor left it, and the redo steps go.
fn history_back(kept: &mut HashMap<u32, Kept>, pack: u32, now: &(String, Option<Vec<u8>>)) -> (Vec<Edits>, Vec<Edits>, bool) {
    let found = kept.remove(&pack).or_else(|| if history_on_disc() { read_history(pack) } else { None });
    let Some(k) = found else { return (Vec::new(), Vec::new(), false) };
    if k.now == *now {
        return (k.undo, k.redo, false);
    }
    let mut undo = k.undo;
    match state_edits(&k.now) {
        Some(left) => undo.push(left),
        None => return (Vec::new(), Vec::new(), false),
    }
    let mut redo = Vec::new();
    trim_history(&mut undo, &mut redo);
    (undo, redo, true)
}

/// Part 64: File > Save (Ctrl+S). The world's file is already written as each change is made; Save keeps a version
/// of it as it is now, which File > Revert to saved comes back to and the Project panel's Saved versions lists.
pub(crate) fn file_save(ed: &mut Editor) {
    ed.save_now();
    let state = state_of(&ed.edits);
    match keep_version(ed.pack, &state, true) {
        Ok(Some(f)) => {
            ed.say(format!("Saved, and a version kept (File > Revert to saved and Saved versions bring it back): {}", f.display()));
            info!("World {} saved: version {}", ed.pack, f.display());
        }
        Ok(None) => ed.say("Saved (nothing has changed since the last version kept)"),
        Err(e) => {
            ed.say(format!("Couldn't keep a version: {e}"));
            return;
        }
    }
    ed.saved = Some(state);
    ed.unsaved = false;
    ed.worlds_changed = true;
}

/// A state put back as the world (one undo step): its text read, and its land's heights.
fn restore(ed: &mut Editor, play: &mut crate::play::Play, state: &(String, Option<Vec<u8>>), what: &str) {
    let (mut edits, errors) = Edits::parse(&state.0);
    if let (Some(t), Some(land)) = (edits.terrain.as_mut(), state.1.as_deref()) {
        if let Err(e) = t.read_bytes(land) {
            ed.say(format!("{what}'s land can't be read ({e}); nothing was changed"));
            return;
        }
    }
    ed.selected = None;
    ed.also.clear();
    ed.change(play, |e| *e = edits);
    let left = if errors.is_empty() { String::new() } else { format!(" ({} of its lines couldn't be read and were left out)", errors.len()) };
    ed.say(format!("Back to {what}{left}: Ctrl+Z undoes it"));
}

/// Part 64: File > Revert to saved: the world as it was last saved (or as the editor found it), as one undo step.
pub(crate) fn file_revert(ed: &mut Editor, play: &mut crate::play::Play) {
    match ed.saved.clone() {
        Some(s) if ed.unsaved => restore(ed, play, &s, "the last save"),
        Some(_) => ed.say("Nothing has changed since the last save"),
        None => ed.say("There is no save to go back to"),
    }
}

/// Part 64: a saved version (the Project panel's Saved versions) put back as the world, as one undo step.
pub(crate) fn version_load(ed: &mut Editor, play: &mut crate::play::Play, file: &std::path::Path) {
    let name = file.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned());
    let Some((time, saved)) = version_name(&name) else {
        ed.say(format!("{} isn't a version of a world", file.display()));
        return;
    };
    match version_state(&Version { file: file.to_path_buf(), time, saved }) {
        Some(state) => restore(ed, play, &state, &format!("the version {} {}", if saved { "saved" } else { "found" }, ago(time, now_secs()))),
        None => ed.say(format!("{} can't be read", file.display())),
    }
}

/// Part 64: File > Save as new world (Ctrl+Shift+S): a copy of this world of the user's as the next free world, named
/// "<name> copy", which the editor opens on (its `go`s and `warp`s to itself sent to the copy, as a world file
/// brought in). The game's own worlds keep one copy of the user's changes, in their own file.
pub(crate) fn file_save_as(ed: &mut Editor, play: &mut crate::play::Play) {
    if !crate::play::quests::is_user_world(ed.pack) {
        ed.say("The game's worlds keep your changes in their own file (File > Save keeps versions of it); New world on this land makes a world of your own from this one");
        return;
    }
    ed.save_now();
    match world_file(ed.pack).and_then(|(_, text)| world_import_text(&text)) {
        Ok((pack, _)) => {
            let mut e = read(pack).0;
            let name = e.level.as_ref().map_or_else(|| format!("World {pack}"), |l| format!("{} copy", l.name));
            if let Some(l) = e.level.as_mut() {
                l.name = name.clone();
            }
            if let Err(err) = save(pack, &e) {
                ed.say(format!("The copy couldn't be named: {err}"));
            }
            ed.worlds_changed = true;
            info!("World {} saved as world {pack}", ed.pack);
            play.enter_user_world(pack, None);
            ed.reopen = true;
            ed.say(format!("Saved as world {pack}, \"{name}\": the editor opens on the copy (the World section renames it)"));
        }
        Err(e) => ed.say(format!("Couldn't save a copy: {e}")),
    }
}

/// Part 64: File > Open (the Project panel's Worlds folders): the hero goes to a world, one of the user's or the
/// game's, as a warp event takes him, and the editor opens there. The world being left is already saved.
pub(crate) fn open_world(ed: &mut Editor, play: &mut crate::play::Play, pack: u32) {
    if pack == ed.pack {
        ed.say(format!("World {pack} is the one open"));
        return;
    }
    ed.save_now();
    if crate::play::quests::is_user_world(pack) {
        if !path(pack).exists() {
            ed.say(format!("There is no world {pack} of yours"));
            return;
        }
        play.enter_user_world(pack, None);
    } else {
        play.edit_warp = Some((pack, 0));
    }
    ed.reopen = true;
    ed.say(format!("Going to world {pack}; the editor opens there"));
    info!("Open world {pack} from the editor");
}

/// A world file brought in as a new world, which the hero goes to and the editor opens on.
pub(crate) fn world_import(ed: &mut Editor, play: &mut crate::play::Play, file: &std::path::Path) -> Option<u32> {
    match std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|t| world_import_text(&t)) {
        Ok((pack, bad)) => {
            play.enter_user_world(pack, None);
            ed.reopen = true;
            let left = if bad > 0 { format!(" ({bad} of its lines couldn't be read and were left out)") } else { String::new() };
            ed.say(format!("{} brought in as world {pack}{left}", file.display()));
            info!("World file {} brought in as world {pack}", file.display());
            Some(pack)
        }
        Err(e) => {
            ed.say(format!("{} can't be brought in: {e}", file.display()));
            None
        }
    }
}

/// Z: the handles on the picked thing's own point (Pivot) or its middle (Center).
fn pivot_toggle(ed: &mut Editor) {
    ed.pivot = !ed.pivot;
    ed.say(if ed.pivot { "Handles on the thing's own point (Pivot)" } else { "Handles in the thing's middle (Center)" });
}

/// The Inspector's box by the name: the things picked shown (on) or hidden, as one change. The user's solids can't be
/// hidden.
fn set_active(ed: &mut Editor, play: &mut crate::play::Play, on: bool) {
    let picked = ed.picked();
    if picked.is_empty() {
        return;
    }
    ed.change(play, |e| {
        for sel in &picked {
            match *sel {
                Sel::Object(i) => {
                    let o = e.objects.entry(i).or_default();
                    o.hidden = !on;
                    if *o == ObjectEdit::default() {
                        e.objects.remove(&i);
                    }
                }
                Sel::Scenery(k) => {
                    let o = e.scenery.entry(k).or_default();
                    o.hidden = !on;
                    if *o == ObjectEdit::default() {
                        e.scenery.remove(&k);
                    }
                }
                Sel::Piece(id) => {
                    if let Some(Piece::Added(a)) = e.pieces.get_mut(&id) {
                        a.hidden = !on;
                    }
                }
                Sel::PathPoint(..) => {}
            }
        }
    });
    ed.say(if on { "Shown" } else { "Hidden (H shows hidden things)" });
}

/// The Transform's Reset: the level's own things picked put back as the level has them.
fn reset_to_level(ed: &mut Editor, play: &mut crate::play::Play) {
    let back: Vec<Sel> = ed
        .picked()
        .into_iter()
        .filter(|s| match s {
            Sel::Object(i) => ed.edits.objects.get(i).is_some_and(|o| o.place.is_some()),
            Sel::Scenery(k) => ed.edits.scenery.get(k).is_some_and(|o| o.place.is_some()),
            Sel::Piece(_) | Sel::PathPoint(..) => false,
        })
        .collect();
    if back.is_empty() {
        ed.say(if ed.selected.is_some_and(|s| matches!(s, Sel::Piece(_) | Sel::PathPoint(..))) { "Things added have no place of the level's to go back to" } else { "Already where the level has it" });
        return;
    }
    ed.change(play, |e| {
        for s in &back {
            match s {
                Sel::Object(i) => {
                    if let Some(o) = e.objects.get_mut(i) {
                        o.place = None;
                    }
                    if e.objects.get(i).is_some_and(|o| *o == ObjectEdit::default()) {
                        e.objects.remove(i);
                    }
                }
                Sel::Scenery(k) => {
                    if let Some(o) = e.scenery.get_mut(k) {
                        o.place = None;
                    }
                    if e.scenery.get(k).is_some_and(|o| *o == ObjectEdit::default()) {
                        e.scenery.remove(k);
                    }
                }
                Sel::Piece(_) | Sel::PathPoint(..) => {}
            }
        }
    });
    ed.say(format!("{} back where the level has it", if back.len() > 1 { format!("{} things are", back.len()) } else { "It is".to_string() }));
}

/// A click in the view: the thing under it picked alone, or (Shift or Ctrl) added or let go; nothing under it lets
/// everything go.
fn click_select(ed: &mut Editor, under: Option<Sel>, toggle: bool) {
    match (under, toggle) {
        (Some(s), true) => {
            ed.pick_toggle(s);
            let n = ed.picked().len();
            if n > 1 {
                ed.say(format!("{n} things picked; they move together"));
            }
        }
        (Some(s), false) => ed.pick_only(s),
        (None, true) => {}
        (None, false) => {
            ed.selected = None;
            ed.also.clear();
        }
    }
}

/// A box dragged out in the view, as Unity's: the level's drawn placed objects, the things added and the solids whose
/// middles are in it picked (Shift adds them to what is picked, Ctrl lets them go). The scenery's pieces are left out
/// (the ground would come with everything).
#[allow(clippy::too_many_arguments)]
fn box_select(ed: &mut Editor, play: &crate::play::Play, camera: &Camera, cam: &GlobalTransform, drawn: Vec<Sel>, a: Vec2, b: Vec2, add: bool, take_away: bool) {
    let (lo, hi) = (a.min(b), a.max(b));
    let shown = |hidden: bool| !hidden || ed.show_hidden;
    let mut all: Vec<Sel> = drawn.into_iter().filter(|s| !matches!(s, Sel::Object(i) if !shown(ed.edits.objects.get(i).is_some_and(|o| o.hidden)))).collect();
    for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| ed.pickable(**id)) {
        match p {
            Piece::Added(x) if shown(x.hidden) => all.push(Sel::Piece(*id)),
            Piece::Solid(_) | Piece::Event(_) | Piece::Path(_) => all.push(Sel::Piece(*id)),
            _ => {}
        }
    }
    let ahead = cam.forward().as_vec3();
    let inside: Vec<Sel> = all
        .into_iter()
        .filter(|s| ed.bounds(play, *s).is_some_and(|(mid, _)| (mid - cam.translation()).dot(ahead) > 0.1 && camera.world_to_viewport(cam, mid).is_ok_and(|p| p.cmpge(lo).all() && p.cmple(hi).all())))
        .collect();
    if !add && !take_away {
        ed.selected = None;
        ed.also.clear();
    }
    for s in inside {
        if take_away {
            ed.unpick(s);
        } else {
            ed.pick_more(s);
        }
    }
    let n = ed.picked().len();
    ed.say(match n {
        0 => "Nothing picked".to_string(),
        1 => "1 thing picked".to_string(),
        _ => format!("{n} things picked; they move together"),
    });
}

/// X: the handles along the world's axes or the picked thing's own.
fn space(ed: &mut Editor) {
    ed.local = !ed.local;
    ed.say(if ed.local { "Handles along the picked thing's own axes (Scale always is)" } else { "Handles along the world's axes" });
}

/// F: the camera looks at what is picked, from far enough off to see all of it.
fn focus(ed: &mut Editor, play: &crate::play::Play, dev: &mut DevMenu) {
    let Some(sel) = ed.selected else {
        ed.say("Pick something first");
        return;
    };
    if let (Some((mid, reach)), Some(fc)) = (ed.bounds(play, sel), dev.free.as_mut()) {
        let dist = (reach * 2.5).max(6.0);
        fc.focus(mid, dist);
        ed.view_dist = dist;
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
    // A path's point picked: that point is taken away.
    if let Sel::PathPoint(id, k) = main {
        path_remove_point(ed, play, id, k);
        return;
    }
    let hidden = match main {
        Sel::Object(i) => ed.edits.objects.get(&i).is_some_and(|o| o.hidden),
        Sel::Scenery(k) => ed.edits.scenery.get(&k).is_some_and(|o| o.hidden),
        Sel::Piece(_) | Sel::PathPoint(..) => false,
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
                    e.names.remove(&id);
                    e.marks.remove(&id);
                }
                Sel::PathPoint(..) => {}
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
            ed.also.retain(|s| !matches!(s, Sel::Piece(_) | Sel::PathPoint(..)));
            if matches!(ed.selected, Some(Sel::Piece(_) | Sel::PathPoint(..))) {
                ed.selected = ed.also.pop();
            }
        }
    }
}

/// The Hierarchy's groups (docs/EDITOR-ROADMAP.md part 43, as Unity's parents): the pieces a pick holds, the picked
/// group whole (none of its pieces on their own).
fn picked_for_group(ed: &Editor) -> Vec<u32> {
    let mut ids: Vec<u32> = Vec::new();
    if let Some(g) = ed.group {
        ids.push(g);
    }
    for s in ed.picked() {
        if let Sel::Piece(id) | Sel::PathPoint(id, _) = s {
            if !ids.contains(&id) && !ed.group.is_some_and(|g| ed.edits.ancestors(id).contains(&g)) {
                ids.push(id);
            }
        }
    }
    ids
}

/// A new group (Ctrl+G, the + menu's Group, a script's `group new`) holding what is picked, in the group the first of
/// it was in; named `name`, or "Group N". It is picked after. Its id, or None when nothing could go in it.
pub(crate) fn group_new(ed: &mut Editor, play: &mut crate::play::Play, name: Option<String>) -> Option<u32> {
    let ids = picked_for_group(ed);
    let up = ids.first().and_then(|id| ed.edits.in_group(*id));
    let g = ed.edits.next_id();
    let name = name.filter(|n| !n.trim().is_empty()).map(|n| n.trim().to_string()).unwrap_or_else(|| {
        let mut k = ed.edits.groups.len() + 1;
        while ed.edits.groups.values().any(|x| x.name == format!("Group {k}")) {
            k += 1;
        }
        format!("Group {k}")
    });
    let said = name.clone();
    ed.change(play, |e| {
        e.groups.insert(g, neopets_sim::level_edit::Group { name, mark: neopets_sim::level_edit::Mark { group: up, ..default() } });
        for id in &ids {
            e.set_group(*id, Some(g));
        }
    });
    pick_group(ed, g);
    ed.say(if ids.is_empty() {
        format!("Group {g} \"{said}\" made, empty: drag rows of the Hierarchy onto it to put things in it")
    } else {
        format!("Group {g} \"{said}\" made with {} {} in it (Ctrl+Z undoes it)", ids.len(), if ids.len() == 1 { "thing" } else { "things" })
    });
    Some(g)
}

/// Group `g` picked: its pieces (and those of the groups in it), so the handles and the Inspector move them together.
pub(crate) fn pick_group(ed: &mut Editor, g: u32) {
    let ids = ed.edits.group_pieces(g);
    ed.selected = ids.first().map(|id| Sel::Piece(*id));
    ed.also = ids.iter().skip(1).map(|id| Sel::Piece(*id)).collect();
    ed.group = Some(g);
}

/// Pieces and groups put in group `to` (None: at the top) by a drag in the Hierarchy or a script, as one change; a
/// group never goes inside itself. How many moved.
pub(crate) fn group_put(ed: &mut Editor, play: &mut crate::play::Play, ids: &[u32], to: Option<u32>) -> usize {
    let mut test = ed.edits.clone();
    let moving: Vec<u32> = ids.iter().copied().filter(|id| test.in_group(*id) != to && test.set_group(*id, to)).collect();
    let name = |ed: &Editor, g: u32| ed.edits.groups.get(&g).map_or(String::new(), |x| x.name.clone());
    if moving.is_empty() {
        ed.say(match to {
            Some(g) if ids.contains(&g) || ids.iter().any(|id| ed.edits.ancestors(g).contains(id)) => format!("A group can't go inside itself (\"{}\")", name(ed, g)),
            _ => "Nothing moved".to_string(),
        });
        return 0;
    }
    ed.change(play, |e| {
        for id in &moving {
            e.set_group(*id, to);
        }
    });
    let n = moving.len();
    let what = if n == 1 { "1 thing".to_string() } else { format!("{n} things") };
    ed.say(match to {
        Some(g) => format!("{what} put in group \"{}\"", name(ed, g)),
        None => format!("{what} taken out of their groups"),
    });
    n
}

/// The picked group taken away with everything in it (Delete with a group's row picked, as Unity's), as one change.
pub(crate) fn group_delete(ed: &mut Editor, play: &mut crate::play::Play) {
    let Some(g) = ed.group.filter(|g| ed.edits.groups.contains_key(g)) else { return };
    let groups: Vec<u32> = std::iter::once(g).chain(ed.edits.groups_inside(g)).collect();
    let pieces = ed.edits.group_pieces(g);
    let name = ed.edits.groups[&g].name.clone();
    ed.change(play, |e| {
        for x in &groups {
            e.groups.remove(x);
        }
        for id in &pieces {
            e.pieces.remove(id);
            e.names.remove(id);
            e.marks.remove(id);
        }
    });
    ed.group = None;
    ed.selected = None;
    ed.also.clear();
    ed.say(format!("Group \"{name}\" removed with the {} {} in it (Ctrl+Z brings them back)", pieces.len(), if pieces.len() == 1 { "piece" } else { "pieces" }));
}

/// Group `g` taken away, what it held put in the group it was in (a script's `ungroup`).
pub(crate) fn ungroup(ed: &mut Editor, play: &mut crate::play::Play, g: u32) -> bool {
    if !ed.edits.groups.contains_key(&g) {
        return false;
    }
    ed.change(play, |e| {
        e.ungroup(g);
    });
    if ed.group == Some(g) {
        ed.group = None;
    }
    true
}

/// A piece or a group renamed (the Hierarchy's row typed in, the Inspector's name, a script's `rename`), as one
/// change. A piece's name emptied goes back to its own; a group keeps one.
pub(crate) fn rename(ed: &mut Editor, play: &mut crate::play::Play, id: u32, name: &str) -> bool {
    let name = name.trim().to_string();
    if let Some(g) = ed.edits.groups.get(&id) {
        if name.is_empty() {
            ed.say("A group needs a name");
            return false;
        }
        if g.name == name {
            return false;
        }
        ed.change(play, |e| {
            if let Some(g) = e.groups.get_mut(&id) {
                g.name = name;
            }
        });
        return true;
    }
    if !ed.edits.pieces.contains_key(&id) || ed.edits.name(id).unwrap_or("") == name {
        return false;
    }
    ed.change(play, |e| {
        if name.is_empty() {
            e.names.remove(&id);
        } else {
            e.names.insert(id, name);
        }
    });
    true
}

/// A piece's or a group's own hide (or lock, with `lock`) in the editor's view set (the Hierarchy's eye and lock
/// boxes, a script's `hide` and `lock`), as one change: it is the file's (`editor` and `group` lines).
pub(crate) fn set_view_mark(ed: &mut Editor, play: &mut crate::play::Play, id: u32, lock: bool, on: bool) -> bool {
    let was = ed.edits.mark(id);
    if (if lock { was.lock } else { was.hide }) == on || !(ed.edits.groups.contains_key(&id) || ed.edits.pieces.contains_key(&id)) {
        return false;
    }
    ed.change(play, |e| {
        e.set_view(id, lock, on);
    });
    let what = match ed.edits.groups.get(&id) {
        Some(g) => format!("Group \"{}\"", g.name),
        None => format!("Piece {id}"),
    };
    ed.say(match (lock, on) {
        (false, true) => format!("{what} hidden in the editor's view (the game still has it)"),
        (false, false) => format!("{what} shown in the editor's view"),
        (true, true) => format!("{what} locked: the Scene view won't pick or move it (the Hierarchy still does)"),
        (true, false) => format!("{what} unlocked"),
    });
    true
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
        // An added model's lowest corner; characters and items stand on their place.
        Sel::Piece(id) if ed.added(id).is_some_and(|a| matches!(a.thing, Thing::Model { .. })) => {
            let (m, lo, hi) = ed.added_box(ed.added(id).expect("checked"));
            (0..8).map(|k| m.transform_point3(lo + (hi - lo) * Vec3::new((k & 1) as f32, ((k >> 1) & 1) as f32, ((k >> 2) & 1) as f32)).y).fold(f32::MAX, f32::min)
        }
        Sel::Scenery(_) | Sel::Piece(_) | Sel::PathPoint(..) => p.at[1],
    };
    let except = if let Sel::Piece(id) | Sel::PathPoint(id, _) = sel { Some(id) } else { None };
    match ed.floor_under(play, p.at[0], p.at[2], bottom + 0.5, except) {
        Some(h) => {
            p.at[1] += h - bottom;
            ed.place_picked(play, sel, p);
            ed.say("Dropped to the floor");
        }
        None => ed.say("No floor under it"),
    }
}

/// Where a new thing goes ahead of the camera: where the view's centre (or the line `toward`, under the mouse) meets
/// the floor within 80 units (else 14 ahead), on the floor there (x and z snapped to 0.25), and the camera's heading
/// in degrees (snapped to 15).
fn spot_ahead(ed: &Editor, play: &crate::play::Play, camera: &Transform, toward: Option<Vec3>) -> ([f32; 3], f32) {
    let f = toward.unwrap_or(camera.forward().as_vec3());
    let flat = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::Z);
    let spot = (1..=160)
        .map(|k| camera.translation + f * k as f32 * 0.5)
        .find(|p| ed.floor_under(play, p.x, p.z, p.y + 0.5, None).is_some_and(|h| p.y <= h + 0.5))
        .unwrap_or(camera.translation + flat * 14.0);
    let heading = camera.forward().as_vec3();
    let (step, angle) = if ed.grid.snap { (ed.grid.step, ed.grid.angle) } else { (0.25, 15.0) };
    let yaw = snap(heading.x.atan2(heading.z).to_degrees(), angle);
    let floor = ed.floor_under(play, spot.x, spot.z, camera.translation.y, None).unwrap_or(spot.y - 6.0);
    ([snap(spot.x, step), floor, snap(spot.z, step)], yaw)
}

/// Where `add_thing` puts a thing of that size (and, for a model, that box in its own frame): ahead of the camera or
/// where the line `toward` meets the floor, facing the camera. The Project's ghost of a thing dragged into the scene
/// stands there too (part 44).
pub(crate) fn drop_place(ed: &Editor, play: &crate::play::Play, camera: &Transform, toward: Option<Vec3>, size: [f32; 3], bounds: Option<(Vec3, Vec3)>) -> Place {
    let (at, yaw) = spot_ahead(ed, play, camera, toward);
    let mut place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size };
    if let Some((lo, hi)) = bounds {
        let base = Mat4::from_cols_array(&place.matrix()).transform_point3(Vec3::new((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0));
        place.at = (Vec3::from(at) * 2.0 - base).to_array().map(|v| (v * 100.0).round() / 100.0);
    }
    place
}

/// A thing from the disc added ahead of the camera (or where the line `toward` from it meets the floor: a tile of the
/// Project dragged into the scene), facing it (`level_add`), and picked. A model's own centre can be far from its mesh
/// (`bounds`, its box in its own frame): the box's middle goes on the spot and its bottom on the floor. A kit piece
/// (part 56: `kit`, its kind and what stops the hero at it: a box round it, or a solid model's own walls and floors)
/// is solid so, and snaps to the kit pieces near it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_thing(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, toward: Option<Vec3>, thing: Thing, size: [f32; 3], bounds: Option<(Vec3, Vec3)>, name: &str, kit: Option<(neopets_sim::kit::KitKind, neopets_sim::level_edit::Collide)>) {
    let mut place = drop_place(ed, play, camera, toward, size, bounds);
    if let (Some((lo, hi)), Thing::Model { pack, object }) = (bounds, &thing) {
        ed.models.insert((*pack, *object), (lo, hi));
    }
    let mut snapped = None;
    if let (Some((kind, _)), Some(look)) = (kit, crate::added_view::Look::of(&thing)) {
        // A kit piece is set square to the world (its turn to the nearest quarter), its box's bottom middle kept.
        if let Some((lo, hi)) = bounds {
            let mid = Vec3::new((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0);
            let spot = Mat4::from_cols_array(&place.matrix()).transform_point3(mid);
            place.turn[0] = wrap_degrees((place.turn[0] / 90.0).round() * 90.0);
            let now = Mat4::from_cols_array(&place.matrix()).transform_point3(mid);
            place.at = (Vec3::from(place.at) + spot - now).to_array().map(|v| (v * 100.0).round() / 100.0);
        }
        ed.kit_kinds.insert(look, kind);
        if let (Some(b), Thing::Scenery { .. }) = (bounds, &thing) {
            ed.scenery_models.insert(look, b);
        }
        let a = Added { thing: thing.clone(), place, hidden: false, walks: None, emerge: None, own: false, stay: None, fight: Default::default(), sale: None, solid: neopets_sim::level_edit::Collide::Own };
        snapped = ed.kit_snap(&a, &[]);
        if let Some(d) = snapped {
            place = shifted(place, d);
        }
    }
    let solid = kit.map_or(neopets_sim::level_edit::Collide::Own, |(_, c)| c);
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Added(Added { thing, place, hidden: false, walks: None, emerge: None, own: false, stay: None, fight: Default::default(), sale: None, solid }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(match (kit, snapped) {
        (Some((kind, _)), Some(_)) => format!("{name} added ({id}): a kit {}, snapped to the kit piece beside it", kind.word()),
        // Report 395: a rock lies where it is put.
        (Some((kind, _)), None) if !kind.snaps() => format!("{name} added ({id}): a {}, solid by its box; rocks don't snap", kind.word()),
        (Some((kind, _)), None) => format!("{name} added ({id}): a kit {}; moved near another kit piece it snaps to it", kind.word()),
        _ => format!("{name} added ({id})"),
    });
}

/// The picked kit piece snapped to the kit pieces near it now (part 56; a script's `kit snap`), as a move of it does;
/// what happened, printed.
fn kit_snap_picked(ed: &mut Editor, play: &mut crate::play::Play) {
    let Some(Sel::Piece(id)) = ed.selected else {
        println!("script: kit: pick a kit piece first");
        return;
    };
    let Some(a) = ed.added(id) else {
        println!("script: kit: {id} isn't an added model or scenery copy");
        return;
    };
    let Some(kind) = ed.kit_kind(a) else {
        println!("script: kit: {id} isn't a kit piece (or its look isn't read yet)");
        return;
    };
    let except: Vec<u32> = ed.picked().into_iter().filter_map(|s| if let Sel::Piece(i) = s { Some(i) } else { None }).collect();
    match ed.kit_snapped(id, a.place, &except) {
        (p, Some(d)) => {
            ed.place_picked(play, Sel::Piece(id), p);
            println!("script: kit: {} {id} snapped by {:.3} {:.3} {:.3}, now at {} {} {} turn {}", kind.word(), d.x, d.y, d.z, p.at[0], p.at[1], p.at[2], p.turn[0]);
        }
        (p, None) if !kind.snaps() => println!("script: kit: {} {id} at {} {} {} turn {}: rocks don't snap", kind.word(), p.at[0], p.at[1], p.at[2], p.turn[0]),
        (p, None) if ed.kit_free => println!("script: kit: {} {id} at {} {} {} turn {}: kit snapping is off", kind.word(), p.at[0], p.at[1], p.at[2], p.turn[0]),
        (p, None) => println!("script: kit: {} {id} at {} {} {} turn {} is near no other kit piece", kind.word(), p.at[0], p.at[1], p.at[2], p.turn[0]),
    }
}

/// A new solid ahead of the camera, standing on the floor there, turned to face away from it.
fn new_solid(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, shape: Shape) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let size = match shape {
        Shape::Ramp => [4.0, 2.0, 8.0],
        Shape::Steps => [4.0, 2.0, 6.0],
        Shape::Cylinder => [2.0, 3.0, 2.0],
        Shape::Box => [4.0, 2.0, 4.0],
    };
    let place = Place { at, turn: [wrap_degrees(yaw), 0.0, 0.0], size };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Solid(Solid { shape, place, invisible: false }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("{} {id} added", solid_name(shape)));
}

/// The solids' shapes in the order the Inspector's Shape button goes through them, and their names.
pub(crate) const SOLID_SHAPES: [Shape; 4] = [Shape::Box, Shape::Ramp, Shape::Cylinder, Shape::Steps];
pub(crate) fn solid_name(shape: Shape) -> &'static str {
    match shape {
        Shape::Box => "Box",
        Shape::Ramp => "Ramp",
        Shape::Cylinder => "Cylinder",
        Shape::Steps => "Steps",
    }
}

/// A new invisible wall ahead of the camera, standing on the floor there across the view: a box 8 wide, 4 high and
/// half a unit thick that stops the hero, the characters and the camera as any solid but isn't drawn in the game.
fn new_wall(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw), 0.0, 0.0], size: [8.0, 4.0, 0.5] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Solid(Solid { shape: Shape::Box, place, invisible: true }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Invisible wall {id} added: it stops everything in the game but isn't drawn there (blue here)"));
}

/// The picked solid drawn in the game, or not (an invisible wall or block).
pub(crate) fn toggle_seen(ed: &mut Editor, play: &mut crate::play::Play) {
    let Some(Sel::Piece(id)) = ed.selected else { return };
    let Some(Piece::Solid(s)) = ed.edits.pieces.get(&id) else { return };
    let invisible = !s.invisible;
    ed.change(play, |e| {
        if let Some(Piece::Solid(s)) = e.pieces.get_mut(&id) {
            s.invisible = invisible;
        }
    });
    ed.say(if invisible { "Invisible in the game: still walked on and pushed against (blue in the editor)" } else { "Drawn in the game" });
}

/// A new event ahead of the camera, standing on the floor there (an area's size 4 by 3 by 4): it does nothing until
/// the Inspector gives it actions. A talk, pickup or defeat event names the picked added thing when one of the
/// right kind is picked (or the first such in the level).
pub(crate) fn new_event(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, shape: Shape, trigger: Trigger) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let size = if trigger.has_area() { [4.0, 3.0, 4.0] } else { [1.0; 3] };
    let place = Place { at, turn: [wrap_degrees(yaw), 0.0, 0.0], size };
    let trigger = match trigger {
        Trigger::Talk(_) => Trigger::Talk(target_for(ed, false)),
        Trigger::Defeat(_) => Trigger::Defeat(target_for(ed, false)),
        Trigger::Pickup(_) => Trigger::Pickup(target_for(ed, true)),
        t => t,
    };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Event(Event { trigger, shape, place, once: Once::Always, tests: Vec::new(), actions: Vec::new() }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Event {id} added: + under its actions gives it something to do"));
}

/// The added character (or, `item`, the added item) a new talk, pickup or defeat event names: the one picked, else
/// the first in the level, else 0.
fn target_for(ed: &Editor, item: bool) -> u32 {
    let fits = |p: &Piece| matches!(p, Piece::Added(a) if matches!(a.thing, Thing::Item { .. }) == item && !matches!(a.thing, Thing::Model { .. }));
    let picked = match ed.selected {
        Some(Sel::Piece(id)) if ed.edits.pieces.get(&id).is_some_and(fits) => Some(id),
        _ => None,
    };
    picked.or_else(|| ed.edits.pieces.iter().find(|(_, p)| fits(p)).map(|(id, _)| *id)).unwrap_or(0)
}

/// A new entry point ahead of the camera, on the floor, facing away from it.
pub(crate) fn new_point(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Point(neopets_sim::level_edit::Point { place, sound: None }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Entry point {id} added: a Go action to world {} point {id} puts the hero here", ed.pack));
}

/// A new save point ahead of the camera, on the floor.
pub(crate) fn new_save(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Save(neopets_sim::level_edit::SavePoint { place: Place { at, ..Place::default() } }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Save point {id} added: the game's own (its glow, \"Save Game\" within 5 units, the save screen)"));
}

/// A new door ahead of the camera, across the view and facing it: 3 wide and 4 high, going to this world's first entry
/// point (the user sets where in the Inspector).
pub(crate) fn new_door(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [3.0, 4.0, 1.0] };
    let point = ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Point(_))).map_or(0, |(id, _)| *id);
    let id = ed.edits.next_id();
    let pack = ed.pack;
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Door(neopets_sim::level_edit::Door { place, to: neopets_sim::level_edit::Action::Go { pack, point }, exit: false, touch: false }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Door {id} added: \"Enter\" while the hero stands in it; set where it goes in the Inspector. Put a model on it for its look"));
}

/// A new area exit ahead of the camera (part 51): a walk-in door 6 wide and 4 high, across the view and facing it, going
/// to another of the user's worlds (the next one made, else this one) at its start; the user sets where in the Inspector.
pub(crate) fn new_exit(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [6.0, 4.0, 1.0] };
    let here = ed.pack;
    let pack = user_worlds().into_iter().map(|(w, _)| w).find(|&w| w != here).unwrap_or(here);
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Door(neopets_sim::level_edit::Door { place, to: neopets_sim::level_edit::Action::Go { pack, point: 0 }, exit: false, touch: true }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Area exit {id} added: walking into it fades out and goes to world {pack}'s start; set where in the Inspector"));
}

/// This world in the user's campaign (part 51; `campaign.txt` in the levels folder, made when there is none): as one of
/// its worlds, or as where its new game starts (at the picked entry point, if one is picked).
pub(crate) fn campaign_here(ed: &mut Editor, start: bool) {
    let pack = ed.pack;
    if !crate::play::quests::is_user_world(pack) {
        ed.say("Only the user's own worlds go in a campaign");
        return;
    }
    let file = crate::play::campaign::path();
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let (mut c, bad) = if text.trim().is_empty() { (neopets_sim::campaign::Campaign::default(), Vec::new()) } else { neopets_sim::campaign::Campaign::parse(&text) };
    if !bad.is_empty() {
        ed.say(format!("{} has lines that can't be read (line {}): mend them first (--campaign-check)", file.display(), bad[0].line));
        return;
    }
    if c.name.is_empty() {
        c.name = ed.edits.level.as_ref().map(|l| l.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| "My campaign".into());
    }
    if !c.worlds.contains(&pack) {
        c.worlds.push(pack);
    }
    let point = match ed.selected {
        Some(Sel::Piece(id)) if matches!(ed.edits.pieces.get(&id), Some(Piece::Point(_))) => Some(id),
        _ => None,
    };
    if start {
        c.start = Some((pack, point));
    }
    match std::fs::write(&file, c.write()) {
        Ok(()) if start => ed.say(format!("The campaign \"{}\" starts in this world{}: the title's New Game offers it ({} has its other lines)", c.name, point.map_or(String::new(), |p| format!(" at point {p}")), file.display())),
        Ok(()) => ed.say(format!("This world is one of the campaign \"{}\"'s {} worlds ({})", c.name, c.worlds.len(), file.display())),
        Err(e) => ed.say(format!("{} couldn't be written: {e}", file.display())),
    }
}

/// This world's map picture (part 51): the editor closes, the game plays here, and the picture is taken from above
/// (map_shot.rs).
pub(crate) fn map_picture(ed: &mut Editor) {
    if !crate::play::quests::is_user_world(ed.pack) {
        ed.say("Only the user's own worlds get map pictures (the game's areas have their own)");
        return;
    }
    crate::map_shot::WANTED.store(true, std::sync::atomic::Ordering::Relaxed);
    ed.go_play = true;
    ed.say("The map picture is taken in play from above this world; Insert comes back");
}

/// A new map icon ahead of the camera, on the floor (part 51): a side-quest icon with no label yet.
pub(crate) fn new_map_icon(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::MapIcon(neopets_sim::level_edit::MapIcon { place: Place { at, ..Place::default() }, kind: 1, label: String::new() }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Map icon {id} added: shown on this world's map page; set its kind and label in the Inspector"));
}

/// A new chest ahead of the camera, facing it (the hero opens it looking along the view): the first chest of the disc
/// (the Inspector's Look picks another), giving nothing until the user sets its reward.
pub(crate) fn new_chest(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, chests: &[(u32, u32, String)]) {
    let Some(&(pack, group, _)) = chests.first() else {
        ed.say("The disc's chests are still being read (the Project panel reads them): try again in a moment");
        return;
    };
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw), 0.0, 0.0], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Chest(neopets_sim::level_edit::Chest { pack, group, place, reward: neopets_sim::level_edit::Reward::Nothing, key: 0, shot: neopets_sim::level_edit::ChestShot::Own }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Chest {id} added: opened as the game's chests are; set what it gives in the Inspector"));
}

/// A new dig site ahead of the camera, facing it (the hero digs looking along the view; part 48): the first dig site of
/// the disc (the Inspector's Look picks another), giving nothing and with no map until the user sets them.
pub(crate) fn new_dig(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, digs: &[(u32, u32, String)]) {
    let Some(&(pack, group, _)) = digs.first() else {
        ed.say("The disc's dig sites are still being read (the Project panel reads them): try again in a moment");
        return;
    };
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw), 0.0, 0.0], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Dig(neopets_sim::level_edit::Dig { pack, group, place, reward: neopets_sim::level_edit::Reward::Nothing, map: None }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Dig site {id} added: dug up once the hero holds its map; set what it gives, and its map (Look settings: map ITEM), in the Inspector"));
}

/// A new breakable ahead of the camera, facing it: the first of the disc's (the Inspector's Look picks another),
/// dropping nothing until the user sets its reward.
pub(crate) fn new_breakable(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, breakables: &[(u32, u32, String)]) {
    let Some(&(pack, index, _)) = breakables.first() else {
        ed.say("The disc's breakables are still being read (the Project panel reads them): try again in a moment");
        return;
    };
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Breakable(neopets_sim::level_edit::Breakable { pack, index, place, reward: neopets_sim::level_edit::Reward::Nothing, once: false, after: None, element: None }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Breakable {id} added: broken as the game's are; pick its look and what it drops in the Inspector"));
}

/// A new hill ahead of the camera: round, 16 across and 4 high (Scale changes it; the Inspector its shape).
pub(crate) fn new_hill(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at: [at[0], 0.0, at[2]], turn: [0.0; 3], size: [16.0, 4.0, 16.0] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Hill(neopets_sim::level_edit::Hill { place, shape: 0 }));
    });
    ed.pick_only(Sel::Piece(id));
    if crate::play::quests::is_user_world(ed.pack) {
        ed.say(format!("Hill {id} added: Scale makes it wider and higher; the Inspector gives it a flat top or makes it a dip or a pit"));
    } else {
        ed.say(format!("Hill {id} added, but only your own worlds' ground has hills (this is a world of the disc)"));
    }
}

/// A new boss fight ahead of the camera, facing it: the Black Knight's, started as the hero comes within 8 units.
pub(crate) fn new_boss(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let f = camera.forward();
    let yaw = (-f.x).atan2(-f.z).to_degrees();
    let fight = neopets_sim::level_edit::BOSS_FIGHTS.iter().position(|k| *k == "knight").unwrap_or(0) as u32;
    let place = Place { at, turn: [yaw, 0.0, 0.0], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Boss(neopets_sim::level_edit::Boss { fight, place, near: neopets_sim::level_edit::BOSS_NEAR, back: None, kit: true, hidden: false }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Boss fight {id} added: the Inspector picks the boss; the hero coming near starts the game's fight in its own arena"));
}

/// A new cut ahead of the camera, 8 by 8 and 6 high, from a little under the floor.
pub(crate) fn new_cut(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at: [at[0], at[1] - 1.0, at[2]], turn: [0.0; 3], size: [8.0, 6.0, 8.0] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Cut(neopets_sim::level_edit::Cut { place, back: Some(0), objects: false, boxes: false }));
    });
    ed.pick_only(Sel::Piece(id));
    if crate::play::quests::is_user_world(ed.pack) {
        ed.say(format!("Cut {id} added, but your own worlds have no floors or walls of the disc to cut"));
    } else {
        ed.say(format!("Cut {id} added: the level's own floors and walls are gone inside it (Scale sizes it; hide the scenery pieces you don't want)"));
    }
}

/// A new cliff ahead of the camera, 16 wide, 6 high and 12 deep, its front to the camera, on the ground there (the
/// Inspector's Shape makes it a cave, a tunnel or steps).
pub(crate) fn new_rock(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at: [at[0], 0.0, at[2]], turn: [wrap_degrees(yaw), 0.0, 0.0], size: [16.0, 6.0, 12.0] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Hill(neopets_sim::level_edit::Hill { place, shape: neopets_sim::level_edit::ROCK_SHAPES }));
    });
    ed.pick_only(Sel::Piece(id));
    if crate::play::quests::is_user_world(ed.pack) {
        ed.say(format!("Cliff {id} added: Scale sizes it; the Inspector's Shape makes it a cave, a tunnel or ground steps"));
    } else {
        ed.say(format!("Cliff {id} added, but only your own worlds' ground has rock (this is a world of the disc)"));
    }
}

/// A new patch of ground paint ahead of the camera, 10 across, in a look other than the world's ground (sand; grass on
/// sand), lying on the ground from a unit under the spot up to 7 over it.
pub(crate) fn new_paint(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let look = if ed.edits.level.as_ref().map_or(1, |l| l.ground) == 2 { 1 } else { 2 };
    let place = Place { at: [at[0], at[1] - 1.0, at[2]], turn: [0.0; 3], size: [10.0, 8.0, 10.0] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Paint(neopets_sim::level_edit::Paint::of_look(place, look)));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Paint {id} added: the ground under it in another look (the Inspector picks it); Scale sizes it"));
}

/// A rock's blocks as boxes in the world, on the current world's ground (its hills and terrain, in one of the user's
/// worlds).
fn rock_boxes_of(h: &neopets_sim::level_edit::Hill, play: &crate::play::Play) -> Vec<neopets_sim::contact::BoxShape> {
    let land = play.world.land();
    let p = h.rock_place(land);
    let [x, y, z] = p.axes();
    h.rock_blocks(h.rock_foot(land))
        .into_iter()
        .map(|(lo, hi)| neopets_sim::contact::BoxShape { origin: p.point(lo), axes: [y, x, z], extents: [hi[1] - lo[1], hi[0] - lo[0], hi[2] - lo[2]] })
        .collect()
}

/// A push box's twelve edges.
fn box_edges(b: &neopets_sim::contact::BoxShape) -> Vec<(Vec3, Vec3)> {
    let o = Vec3::from(b.origin);
    let [v, a, c] = b.axes.map(Vec3::from);
    let [ev, ea, ec] = b.extents;
    let k: [Vec3; 8] = std::array::from_fn(|i| o + a * if i & 1 != 0 { ea } else { 0.0 } + v * if i & 2 != 0 { ev } else { 0.0 } + c * if i & 4 != 0 { ec } else { 0.0 });
    [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)].map(|(i, j)| (k[i], k[j])).to_vec()
}

/// What the editor draws for a solid: a box's edges; a ramp's wedge; a cylinder's rings at its ends and four lines
/// along its side; steps' profile at each side, joined across at each corner.
fn solid_edges(s: &Solid) -> Vec<(Vec3, Vec3)> {
    let c = |x: f32, y: f32, z: f32| Vec3::from(s.place.point([x, y, z]));
    match s.shape {
        Shape::Ramp => {
            // The wedge's nine edges: the floor's four, the top back edge and the four that rise to it.
            let [w, h, d] = s.place.size;
            let (fl, fr, bl, br, tl, tr) = (c(-w / 2.0, 0.0, -d / 2.0), c(w / 2.0, 0.0, -d / 2.0), c(-w / 2.0, 0.0, d / 2.0), c(w / 2.0, 0.0, d / 2.0), c(-w / 2.0, h, d / 2.0), c(w / 2.0, h, d / 2.0));
            vec![(fl, fr), (bl, br), (fl, bl), (fr, br), (tl, tr), (fl, tl), (fr, tr), (bl, tl), (br, tr)]
        }
        Shape::Cylinder => {
            let [w, h, d] = s.place.size;
            const N: usize = 32;
            let ring = |y: f32| -> Vec<Vec3> {
                (0..N)
                    .map(|k| {
                        let t = k as f32 / N as f32 * std::f32::consts::TAU;
                        c(t.cos() * w / 2.0, y, t.sin() * d / 2.0)
                    })
                    .collect()
            };
            let (lo, hi) = (ring(0.0), ring(h));
            let mut v: Vec<(Vec3, Vec3)> = (0..N).flat_map(|k| [(lo[k], lo[(k + 1) % N]), (hi[k], hi[(k + 1) % N])]).collect();
            v.extend([0, N / 4, N / 2, 3 * N / 4].map(|k| (lo[k], hi[k])));
            v
        }
        Shape::Steps => {
            let [w, h, d] = s.place.size.map(f32::abs);
            let treads = neopets_sim::level_edit::stair_treads(h, d);
            let profile = |x: f32| -> Vec<Vec3> {
                let mut p = vec![c(x, 0.0, -d / 2.0)];
                let mut y = 0.0;
                for &(z0, z1, top) in &treads {
                    p.extend([c(x, y, z0), c(x, top, z0), c(x, top, z1)]);
                    y = top;
                }
                p.push(c(x, 0.0, d / 2.0));
                p
            };
            let (l, r) = (profile(-w / 2.0), profile(w / 2.0));
            let n = l.len();
            let mut v: Vec<(Vec3, Vec3)> = (0..n).flat_map(|k| [(l[k], l[(k + 1) % n]), (r[k], r[(k + 1) % n])]).collect();
            v.extend((0..n).map(|k| (l[k], r[k])));
            v
        }
        Shape::Box => s.boxes().iter().flat_map(box_edges).collect(),
    }
}

/// A new sheet of wading water ahead of the camera, 10 by 10, a little over the floor.
pub(crate) fn new_water(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at: [at[0], at[1] + 0.25, at[2]], turn: [0.0; 3], size: [10.0, 1.0, 10.0] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Water(neopets_sim::level_edit::Water { look: None, place, deep: false, back: Some(0), flow: None }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Water {id} added: wading water (put it in a dip for a pond); the Inspector makes it the game's deep water"));
}

/// A new lamp ahead of the camera, 3 over the floor: a warm light of strength 1 reaching 20 (the Inspector's Settings
/// change it).
pub(crate) fn new_lamp(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at: [at[0], at[1] + 3.0, at[2]], turn: [0.0; 3], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(
            id,
            Piece::Lamp(neopets_sim::level_edit::Lamp { place, colour: [255, 214, 160], strength: neopets_sim::level_edit::LAMP_STRENGTH, radius: neopets_sim::level_edit::LAMP_RADIUS, off: false }),
        );
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Lamp {id} added: it lights the characters, the ground and the models within its radius (the Inspector's Settings: colour, strength, radius, off)"));
}

/// A new haze zone ahead of the camera, 20 by 20 and 10 high on the floor: a pale grey haze (the Inspector's Settings
/// change it).
pub(crate) fn new_haze_zone(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [0.0; 3], size: [20.0, 10.0, 20.0] };
    let haze = neopets_sim::level_edit::Haze::Own { colour: [200, 205, 210], strength: 0.7, depth: 20000.0, tint: [0; 3], tint_strength: 0.0 };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::HazeZone(neopets_sim::level_edit::HazeZone { place, haze, fade: neopets_sim::level_edit::HAZE_FADE, hero: false }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Haze zone {id} added: while the camera is inside it the haze is its own, coming in over 50 around it (Scale sizes it; the Inspector's Settings give its haze)"));
}

/// A new light zone (part 52) ahead of the camera, 20 by 20 and 10 high on the floor: a dim blue shade with no sun (the
/// Inspector's Settings give its sun, ambient, light sets and fade).
pub(crate) fn new_light_zone(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [0.0; 3], size: [20.0, 10.0, 20.0] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::LightZone(neopets_sim::level_edit::LightZone { place, sun: None, ambient: Some([70, 80, 110]), sets: None, fade: neopets_sim::level_edit::LIGHT_FADE }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Light zone {id} added: inside it the ground, the models and the characters take its light, coming in over 5 around it (Scale sizes it; the Inspector's Settings give its sun, ambient and light sets)"));
}

/// A new music zone (part 41) ahead of the camera, 20 by 20 and 10 high on the floor: the first music of the disc's
/// worlds that isn't this world's own (off when none is known yet; the Inspector's Settings change it).
pub(crate) fn new_music_zone(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, win: &crate::level_add::AddWindow) {
    use neopets_sim::level_edit::Tune;
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [0.0; 3], size: [20.0, 10.0, 20.0] };
    let own = play.world.music.map(|m| m.0);
    let tune = win.musics.iter().find(|(k, _)| Some(*k) != own).map_or(Tune::Off, |(k, _)| Tune::Key(*k));
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::MusicZone(neopets_sim::level_edit::MusicZone { place, tune }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Music zone {id} added: while the hero is inside it the music is {} (Scale sizes it; the Inspector's Settings give its music: a key, or off)", neopets_sim::level_edit::tune_text(tune)));
}

/// The file of the user's own names for the game's sounds (part 41): beside the levels, as theirs.
pub(crate) fn sound_names_path() -> PathBuf {
    folder().join("sounds.txt")
}

/// The sound names read from their file (none when it isn't there).
pub(crate) fn load_sound_names(ed: &mut Editor) {
    ed.sound_names_read = true;
    ed.sound_names = neopets_sim::level_edit::read_sound_names(&std::fs::read_to_string(sound_names_path()).unwrap_or_default());
    ed.sound_names_changed = true;
}

/// A sound named (part 41; an empty name takes its name away) and the names file written again; what was done.
pub(crate) fn name_sound(ed: &mut Editor, bank: u32, cue: u32, name: &str) -> String {
    if !ed.sound_names_read {
        load_sound_names(ed);
    }
    let name = name.trim().replace('"', "'");
    ed.sound_names_changed = true;
    if name.is_empty() {
        ed.sound_names.remove(&(bank, cue));
    } else {
        ed.sound_names.insert((bank, cue), name.clone());
    }
    let file = sound_names_path();
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(&file, neopets_sim::level_edit::sound_names_text(&ed.sound_names)) {
        Err(e) => format!("{}: {e}", file.display()),
        Ok(()) if name.is_empty() => format!("Sound {cue} of bank {bank} has no name now"),
        Ok(()) => format!("Sound {cue} of bank {bank} is \"{name}\" now (kept in {})", file.display()),
    }
}

/// A new point whose looping sound is sound `cue` of bank `bank` (part 41: a Sounds folder tile dropped in the
/// scene), on the floor where it is dropped or ahead of the camera: heard within 20, fully within 5.
pub(crate) fn new_sound_point(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, toward: Option<Vec3>, bank: u32, cue: u32) {
    let (at, yaw) = spot_ahead(ed, play, camera, toward);
    let place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [1.0; 3] };
    let sound = neopets_sim::level_edit::PointSound { cue, bank: Some(bank), radius: 20.0, inner: 5.0, volume: 1.0 };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Point(neopets_sim::level_edit::Point { place, sound: Some(sound) }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Point {id} added with {} looping, heard within 20 (the Inspector's Sound changes it)", sound_label(ed, Some(bank), cue)));
}

/// A sound as the editor says it: its cue, its bank when it names one, and the user's name for it.
pub(crate) fn sound_label(ed: &Editor, bank: Option<u32>, cue: u32) -> String {
    let b = bank.unwrap_or(neopets_sim::level_edit::MAIN_BANK);
    format!(
        "sound {cue}{}{}",
        bank.map_or(String::new(), |b| format!(" of bank {b}")),
        ed.sound_names.get(&(b, cue)).map_or(String::new(), |n| format!("  \"{n}\""))
    )
}

/// A new fall ahead of the camera, facing it: 6 wide, 8 high, running 1 forward.
pub(crate) fn new_fall(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [6.0, 8.0, 1.0] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Fall(neopets_sim::level_edit::Fall { place, look: None, speed: neopets_sim::level_edit::FALL_SPEED, sound: None }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Falls {id} added: water running down from the top of its box's back to the foot of its front (Scale: width, height, how far forward; the Inspector gives it a disc world's water and a sound)"));
}

/// The editor's view as a camera's place: where it is, turned and pitched the way it looks (no roll).
fn view_place(view: &Transform) -> Place {
    let f = view.forward().as_vec3();
    let r = |v: f32| (v * 100.0).round() / 100.0;
    let at = view.translation;
    Place { at: [r(at.x), r(at.y), r(at.z)], turn: [r(f.x.atan2(f.z).to_degrees()), r(-f.y.clamp(-1.0, 1.0).asin().to_degrees()), 0.0], size: [1.0; 3] }
}

/// A new camera where the editor's view is, looking the same way (as Unity's GameObject > Align With View).
pub(crate) fn new_camera(ed: &mut Editor, play: &mut crate::play::Play, view: &Transform) {
    let place = view_place(view);
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Camera(neopets_sim::level_edit::Camera { place, fov: neopets_sim::level_edit::CAMERA_FOV }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Camera {id} added where the view is: an event's Camera action shows what it sees"));
}

/// The picked camera put where the editor's view is (Unity's Align With View, Ctrl+Shift+F).
pub(crate) fn camera_align(ed: &mut Editor, play: &mut crate::play::Play, view: &Transform) {
    if !matches!(ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.edits.pieces.get(&id) } else { None }), Some(Piece::Camera(_) | Piece::Mode(_))) {
        ed.say("Pick a camera or a mode first");
        return;
    }
    let place = view_place(view);
    piece_change(ed, play, |p| match p {
        Piece::Camera(k) => k.place = place,
        // Part 87: a mode's fixed camera (its place and turn).
        Piece::Mode(m) => m.place = place,
        _ => {}
    });
    ed.say("The camera is where the view is");
}

/// A mode's words in the Inspector (part 87).
pub(crate) fn mode_description(id: u32, m: &neopets_sim::level_edit::Mode) -> String {
    use neopets_sim::level_edit::{ModeCamera, ModeControls};
    let camera = match m.camera {
        None => "the hero's own camera stays".to_string(),
        Some(ModeCamera::Fixed) => format!("the camera stands where it is (its gizmo), looking its way, {} degrees high (Align with view, Ctrl+Shift+F, puts it where the editor's view is)", m.fov),
        Some(ModeCamera::Above) => format!("the camera looks straight down on the hero from {} above, its turn up the screen", m.distance),
        Some(ModeCamera::Side) => format!("the camera looks at the hero from {} away, the way its turn faces", m.distance),
        Some(ModeCamera::Follow) => format!("the camera follows {} behind the way the hero faces, its pitch above him", m.distance),
    };
    let controls = match m.controls {
        None => "the controls do as ever",
        Some(ModeControls::Move) => "the stick walks the hero and no button does the game's own thing",
        Some(ModeControls::Aim) => "the stick turns the hero where he stands and only the attack attacks",
        Some(ModeControls::Still) => "nothing moves the hero",
    };
    let hero = match (m.hide, m.hold) {
        (false, false) => "",
        (true, false) => "; the hero is hidden",
        (false, true) => "; the hero is held where he stands",
        (true, true) => "; the hero is hidden and held",
    };
    format!(
        "Mode {id} (this build's own, for minigames): while an event's mode {id} on has it on, {camera}; {controls}{hero}. Every button still reaches the button triggers (an event's Button pressed). It ends with mode {id} off, the hero's death or his leaving the world, and everything is as it was."
    )
}

/// A new mode (part 87; this build's own, for minigames) where the editor's view is, looking its way: a fixed camera
/// there and the controls taken (none), till its settings say otherwise; an event's `mode ID on` turns it on.
pub(crate) fn new_mode(ed: &mut Editor, play: &mut crate::play::Play, view: &Transform) {
    let mut place = view_place(view);
    // (No "-0" in the file: a view looking straight along +z has a yaw of minus nothing.)
    place.turn = place.turn.map(|v| v + 0.0);
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        let mut m = neopets_sim::level_edit::Mode::new(place);
        (m.camera, m.controls) = (Some(neopets_sim::level_edit::ModeCamera::Fixed), Some(neopets_sim::level_edit::ModeControls::Still));
        e.pieces.insert(id, Piece::Mode(m));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Mode {id} added where the view is: while an event's mode {id} on has it on, its camera and controls are the game's (Settings: camera fixed, above, side or follow; controls move, aim or none; hide; hold)"));
}

/// A mode's settings for the Hierarchy (part 87): whole words up to 32 letters, "..." after when some are left out,
/// or "nothing taken".
pub(crate) fn mode_label(m: &neopets_sim::level_edit::Mode) -> String {
    let t = m.settings();
    if t.is_empty() {
        return "nothing taken".to_string();
    }
    let mut out = String::new();
    for w in t.split(' ') {
        if out.len() + 1 + w.len() > 32 {
            return out + "...";
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    out
}

/// The editor's view put where the picked camera is, looking its way (Unity's Align View to Selected).
pub(crate) fn camera_view(ed: &mut Editor, dev: &mut DevMenu) {
    let Some(Sel::Piece(id)) = ed.selected else { return };
    // Part 87: a mode's fixed camera too.
    let k = match ed.edits.pieces.get(&id) {
        Some(Piece::Camera(k)) => *k,
        Some(Piece::Mode(m)) => neopets_sim::level_edit::Camera { place: m.place, fov: m.fov },
        _ => return,
    };
    let at = Vec3::from(k.place.at);
    dev.free = Some(FreeCam::looking(at, at + Vec3::from(k.place.axes()[2])));
    ed.say(format!("Looking through camera {id} (the editor's view keeps its own width; the shot is {} degrees high)", k.fov));
}

/// The names of the hill shapes.
pub(crate) fn hill_shape_name(shape: u32) -> &'static str {
    ["round hill", "flat-topped hill", "round dip", "flat-bottomed pit", "cliff", "cave", "tunnel", "ground steps"].get(shape as usize).copied().unwrap_or("round hill")
}

/// The picked breakable, by id.
pub(crate) fn picked_breakable(ed: &Editor) -> Option<(u32, neopets_sim::level_edit::Breakable)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    match ed.edits.pieces.get(&id)? {
        Piece::Breakable(b) => Some((id, *b)),
        _ => None,
    }
}

/// The picked breakable's look: the next (or the one before) of the disc's.
pub(crate) fn breakable_look(ed: &mut Editor, play: &mut crate::play::Play, breakables: &[(u32, u32, String)], back: bool) {
    let Some((_, b)) = picked_breakable(ed) else { return };
    if breakables.is_empty() {
        ed.say("The disc's breakables are still being read");
        return;
    }
    let n = breakables.len();
    let at = breakables.iter().position(|&(p, i, _)| (p, i) == (b.pack, b.index));
    let k = match (at, back) {
        (Some(k), false) => (k + 1) % n,
        (Some(k), true) => (k + n - 1) % n,
        (None, _) => 0,
    };
    let (pack, index, _) = breakables[k];
    piece_change(ed, play, |p| {
        if let Piece::Breakable(b) = p {
            b.pack = pack;
            b.index = index;
        }
    });
}

/// The picked door or chest, by id.
pub(crate) fn picked_door(ed: &Editor) -> Option<(u32, &neopets_sim::level_edit::Door)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    match ed.edits.pieces.get(&id)? {
        Piece::Door(d) => Some((id, d)),
        _ => None,
    }
}

pub(crate) fn picked_chest(ed: &Editor) -> Option<(u32, neopets_sim::level_edit::Chest)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    match ed.edits.pieces.get(&id)? {
        Piece::Chest(c) => Some((id, *c)),
        _ => None,
    }
}

/// A change to the picked piece (whatever it is: the closure matches).
pub(crate) fn piece_change(ed: &mut Editor, play: &mut crate::play::Play, f: impl FnOnce(&mut Piece)) {
    let Some(Sel::Piece(id)) = ed.selected else { return };
    ed.change(play, |e| {
        if let Some(p) = e.pieces.get_mut(&id) {
            f(p);
        }
    });
}

/// The picked chest's look: the next (or the one before) of the disc's chests.
pub(crate) fn chest_look(ed: &mut Editor, play: &mut crate::play::Play, chests: &[(u32, u32, String)], back: bool) {
    let Some((_, c)) = picked_chest(ed) else { return };
    if chests.is_empty() {
        ed.say("The disc's chests are still being read");
        return;
    }
    let n = chests.len();
    let at = chests.iter().position(|&(p, g, _)| (p, g) == (c.pack, c.group));
    let k = match (at, back) {
        (Some(k), false) => (k + 1) % n,
        (Some(k), true) => (k + n - 1) % n,
        (None, _) => 0,
    };
    let (pack, group, _) = chests[k];
    piece_change(ed, play, |p| {
        if let Piece::Chest(c) = p {
            c.pack = pack;
            c.group = group;
        }
    });
}

/// The picked dig site, by id (part 48).
pub(crate) fn picked_dig(ed: &Editor) -> Option<(u32, neopets_sim::level_edit::Dig)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    match ed.edits.pieces.get(&id)? {
        Piece::Dig(d) => Some((id, *d)),
        _ => None,
    }
}

/// The picked dig site's look: the next (or the one before) of the disc's dig sites.
pub(crate) fn dig_look(ed: &mut Editor, play: &mut crate::play::Play, digs: &[(u32, u32, String)], back: bool) {
    let Some((_, d)) = picked_dig(ed) else { return };
    if digs.is_empty() {
        ed.say("The disc's dig sites are still being read");
        return;
    }
    let n = digs.len();
    let at = digs.iter().position(|&(p, g, _)| (p, g) == (d.pack, d.group));
    let k = match (at, back) {
        (Some(k), false) => (k + 1) % n,
        (Some(k), true) => (k + n - 1) % n,
        (None, _) => 0,
    };
    let (pack, group, _) = digs[k];
    piece_change(ed, play, |p| {
        if let Piece::Dig(d) = p {
            d.pack = pack;
            d.group = group;
        }
    });
}

/// The level's first dig site (0 with none).
pub(crate) fn first_dig(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Dig(_))).map_or(0, |(id, _)| *id)
}

/// A new walking path ahead of the camera: three points 6 units apart running away from it on the floor, 3 wide, of
/// dirt (stone in a world of dirt). It is picked, so the handles move it; its points' squares pick each point.
pub(crate) fn new_path(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [wrap_degrees(yaw), 0.0, 0.0], size: [1.0; 3] };
    let look = if ed.edits.level.as_ref().is_some_and(|l| l.ground == 4) { 3 } else { 0 };
    let path = WalkPath { place, points: vec![[0.0, 0.0, -6.0], [0.0; 3], [0.0, 0.0, 6.0]], look, width: 3.0, closed: false };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Path(path));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Path {id} added: click a white square to move that point; Add point (the Inspector) makes it longer"));
}

/// The picked walking path (or the path of the picked point), its id and the point picked.
pub(crate) fn picked_path(ed: &Editor) -> Option<(u32, Option<usize>, &WalkPath)> {
    let (id, k) = match ed.selected? {
        Sel::Piece(id) => (id, None),
        Sel::PathPoint(id, k) => (id, Some(k)),
        _ => return None,
    };
    match ed.edits.pieces.get(&id)? {
        Piece::Path(x) => Some((id, k, x)),
        _ => None,
    }
}

/// The picked path changed by `f`, as one change.
pub(crate) fn path_change(ed: &mut Editor, play: &mut crate::play::Play, f: impl FnOnce(&mut WalkPath)) {
    let Some((id, _, _)) = picked_path(ed) else { return };
    ed.change(play, |e| {
        if let Some(Piece::Path(x)) = e.pieces.get_mut(&id) {
            f(x);
        }
    });
}

/// Add point: a new point after the picked one, halfway to the next (after the last, on along the last two as far as
/// they are apart, at least 2 units; on a loop, halfway back to the first); with the whole path picked, after its last.
/// The new point is picked, so the handles move it at once.
pub(crate) fn path_add_point(ed: &mut Editor, play: &mut crate::play::Play) {
    let Some((id, k, x)) = picked_path(ed) else { return };
    let n = x.points.len();
    if n >= PATH_POINTS {
        ed.say(format!("A path has at most {PATH_POINTS} points; another path can go on from its end"));
        return;
    }
    let k = k.unwrap_or(n - 1).min(n - 1);
    let a = Vec3::from(x.points[k]);
    let new = if k + 1 < n {
        (a + Vec3::from(x.points[k + 1])) / 2.0
    } else if x.closed {
        (a + Vec3::from(x.points[0])) / 2.0
    } else {
        let d = a - Vec3::from(x.points[k.saturating_sub(1)]);
        a + if d.length() < 0.01 { Vec3::Z * 6.0 } else { d.normalize() * d.length().max(2.0) }
    };
    ed.change(play, |e| {
        if let Some(Piece::Path(x)) = e.pieces.get_mut(&id) {
            x.points.insert(k + 1, new.to_array().map(|v| (v * 1000.0).round() / 1000.0));
        }
    });
    ed.pick_only(Sel::PathPoint(id, k + 1));
    ed.say(format!("Point {} added to path {id}: drag its arrows to put it where you want", k + 2));
}

/// A point taken away from a path (a path keeps two); the one before it is picked.
pub(crate) fn path_remove_point(ed: &mut Editor, play: &mut crate::play::Play, id: u32, k: usize) {
    let n = match ed.edits.pieces.get(&id) {
        Some(Piece::Path(x)) => x.points.len(),
        _ => return,
    };
    if n <= 2 {
        ed.say("A path keeps at least 2 points (pick the whole path to delete it)");
        return;
    }
    ed.change(play, |e| {
        if let Some(Piece::Path(x)) = e.pieces.get_mut(&id) {
            if k < x.points.len() {
                x.points.remove(k);
            }
        }
    });
    ed.pick_only(Sel::PathPoint(id, k.saturating_sub(1).min(n - 2)));
    ed.say(format!("Point {} of path {id} taken away", k + 1));
}

/// The level's first breakable (a new Break action names it), or 0.
fn first_breakable(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Breakable(_))).map_or(0, |(id, _)| *id)
}

/// The level's last breakable that no other comes after (a chain's end, where a broken event fits), else its last
/// breakable, or 0.
fn last_breakable(ed: &Editor) -> u32 {
    let breakables: Vec<(u32, Option<u32>)> = ed.edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Breakable(b) = p { Some((id, b.after)) } else { None }).collect();
    let end = breakables.iter().rev().find(|(id, after)| after.is_some() && !breakables.iter().any(|(_, a)| *a == Some(*id)));
    end.or(breakables.last()).map_or(0, |(id, _)| *id)
}

/// A breakable's place in its chain, for the status line: what it comes after and what comes after it.
fn chain_text(edits: &neopets_sim::level_edit::Edits, id: u32, after: Option<u32>) -> String {
    let next: Vec<String> = edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Breakable(b) if b.after == Some(id))).map(|(k, _)| k.to_string()).collect();
    let mut s = String::new();
    if let Some(a) = after {
        s += &format!(" It is a stage of a chain: hidden until breakable {a} breaks, then shown and breakable 0.4 s later.");
    }
    if !next.is_empty() {
        s += &format!(" Its break shows breakable {} (it breaks without its sound, as the game's chains do).", next.join(" and "));
    }
    s
}

/// Part 89: the first piece a spawn of the level copies, else its first added thing (0: none).
fn first_spawned(ed: &Editor) -> u32 {
    let spawns = ed.edits.pieces.values().filter_map(|p| if let Piece::Event(e) = p { Some(e) } else { None }).flat_map(|e| &e.actions);
    spawns.filter_map(|a| if let EvAction::SpawnCopy(x) = a { Some(x.id) } else { None }).next().or_else(|| ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Added(_))).map(|(id, _)| *id)).unwrap_or(0)
}

/// What sets an event off, in the order the Inspector's button steps through them.
pub(crate) const TRIGGERS: [&str; 32] = [
    "Walk in (box)",
    "Walk in (cylinder)",
    "Talk to",
    "Talk to townsfolk",
    "Pick up",
    "Defeat",
    "Chest locked",
    "Enter world",
    "Tests come true",
    "Timer runs out",
    "Breakable broken",
    "Each wave cleared",
    "Something bought",
    "Hero died",
    "Hero died (spared)",
    "Hero leaves area",
    "Character enters area",
    "Area hit",
    "Game won",
    "Game lost",
    "Item used",
    "Item used instead",
    "Dig dug",
    "Square pressed in area",
    "Puzzle piece switched",
    "Petpet joins",
    "One wave cleared",
    "Button pressed",
    "Value runs out",
    "Spawned thing gone",
    "Touch",
    "Piece hit",
];

/// The trigger button's position for an event.
pub(crate) fn trigger_index(e: &Event) -> usize {
    match e.trigger {
        Trigger::Area if e.shape == Shape::Cylinder => 1,
        Trigger::Area => 0,
        Trigger::Talk(_) => 2,
        Trigger::Town(_) => 3,
        Trigger::Pickup(_) => 4,
        Trigger::Defeat(_) => 5,
        Trigger::Locked(_) => 6,
        Trigger::Enter => 7,
        Trigger::When => 8,
        Trigger::Timer(_) => 9,
        Trigger::Broken(_) => 10,
        Trigger::Cleared { wave: None, .. } => 11,
        Trigger::Cleared { wave: Some(_), .. } => 26,
        Trigger::Bought(_) => 12,
        Trigger::Died { spare: false } => 13,
        Trigger::Died { spare: true } => 14,
        Trigger::Leave => 15,
        Trigger::Enters(_) => 16,
        Trigger::Hit => 17,
        Trigger::Won(_) => 18,
        Trigger::Lost(_) => 19,
        Trigger::Used { instead: false, .. } => 20,
        Trigger::Used { instead: true, .. } => 21,
        Trigger::Dug(_) => 22,
        Trigger::Press(_) => 23,
        Trigger::Switched { .. } => 24,
        Trigger::Petpet(_) => 25,
        Trigger::Button { .. } => 27,
        Trigger::Out(_) => 28,
        Trigger::Gone(_) => 29,
        Trigger::Touch { .. } => 30,
        Trigger::HitPiece { .. } => 31,
    }
}

/// An event set off by the trigger at position `k` of `TRIGGERS` (an area keeps its size; a new area is 4 by 3 by 4).
pub(crate) fn set_trigger(ed: &Editor, e: &mut Event, k: usize) {
    let target = match e.trigger {
        Trigger::Talk(t) | Trigger::Pickup(t) | Trigger::Defeat(t) | Trigger::Locked(t) | Trigger::Broken(t) | Trigger::Enters(t) | Trigger::Dug(t) | Trigger::Gone(t) | Trigger::HitPiece { id: t, .. } => Some(t),
        Trigger::Touch { a, b, .. } => b.piece().or(a.piece()),
        _ => None,
    };
    let town = if let Trigger::Town(n) = &e.trigger { n.clone() } else { String::new() };
    // A locked event names the first chest with a key (or the first chest).
    let chest = || {
        let chests = || ed.edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Chest(c) = p { Some((id, c.key)) } else { None });
        chests().find(|c| c.1 > 0).or_else(|| chests().next()).map_or(0, |c| c.0)
    };
    let was_area = e.trigger.has_area();
    e.trigger = match k % TRIGGERS.len() {
        0 | 1 => Trigger::Area,
        2 => Trigger::Talk(target.unwrap_or_else(|| target_for(ed, false))),
        3 => Trigger::Town(town),
        4 => Trigger::Pickup(target_for(ed, true)),
        5 => Trigger::Defeat(target.unwrap_or_else(|| target_for(ed, false))),
        6 => Trigger::Locked(chest()),
        7 => Trigger::Enter,
        8 => Trigger::When,
        // A broken event names the breakable it named, else the level's last (the end of a chain, if any).
        10 => Trigger::Broken(target.filter(|t| matches!(ed.edits.pieces.get(t), Some(Piece::Breakable(_)))).unwrap_or_else(|| last_breakable(ed))),
        // Part 63: each wave of the spawner it named (else the level's first), or one wave, at first its last.
        11 | 26 => {
            let id = if let Trigger::Cleared { id, .. } = e.trigger { id } else { first_spawner(ed) };
            let last = match ed.edits.pieces.get(&id) {
                Some(Piece::Spawner(x)) => x.waves.max(1),
                _ => 1,
            };
            Trigger::Cleared { id, wave: (k % TRIGGERS.len() == 26).then_some(last) }
        }
        // Something bought: anything, until a target is typed.
        12 => Trigger::Bought(None),
        13 => Trigger::Died { spare: false },
        14 => Trigger::Died { spare: true },
        // Part 35: areas of their own, in the event's shape.
        15 => Trigger::Leave,
        16 => Trigger::Enters(target.unwrap_or_else(|| target_for(ed, false))),
        17 => Trigger::Hit,
        // Part 39: the game it named, else the level's first.
        18 | 19 => {
            let game = match e.trigger {
                Trigger::Won(t) | Trigger::Lost(t) => t,
                _ => first_game(ed),
            };
            if k % TRIGGERS.len() == 18 { Trigger::Won(game) } else { Trigger::Lost(game) }
        }
        // Part 47: any item, or the item it named.
        20 | 21 => {
            let item = if let Trigger::Used { item, .. } = e.trigger { item } else { None };
            Trigger::Used { item, instead: k % TRIGGERS.len() == 21 }
        }
        // Part 48: the dig site it named, else the level's first.
        22 => Trigger::Dug(target.filter(|t| matches!(ed.edits.pieces.get(t), Some(Piece::Dig(_)))).unwrap_or_else(|| first_dig(ed))),
        // Part 50: Square in its area, its prompt "Use" until other words are typed.
        23 => Trigger::Press(if let Trigger::Press(w) = &e.trigger { w.clone() } else { "Use".into() }),
        // Part 53: the piece it named, else the level's first plate, hit switch or statue (else its first gate).
        24 => Trigger::Switched {
            id: match e.trigger {
                Trigger::Switched { id, .. } => id,
                _ => match first_puzzle(ed, &["plate", "hitswitch", "statue"]) {
                    0 => first_puzzle(ed, &["gate", "reaction"]),
                    n => n,
                },
            },
            on: None,
        },
        // Part 54: any petpet, or the kind it named.
        25 => Trigger::Petpet(if let Trigger::Petpet(k) = e.trigger { k } else { None }),
        // Part 87: the button it named (else jump), held as it was, only while the level's first mode is on (none
        // there: any time).
        27 => match e.trigger {
            Trigger::Button { .. } => e.trigger.clone(),
            _ => Trigger::Button { button: 0, hold_ms: None, mode: ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Mode(_))).map(|(id, _)| *id) },
        },
        // Part 88: the value it named, else the level's first mode's lives, else "lives".
        28 => Trigger::Out(match &e.trigger {
            Trigger::Out(n) => n.clone(),
            _ => ed.edits.pieces.values().find_map(|p| if let Piece::Mode(m) = p { m.lives.clone() } else { None }).unwrap_or_else(|| "lives".into()),
        }),
        // Part 89: the piece it named, else the first a spawn copies.
        29 => Trigger::Gone(target.unwrap_or_else(|| first_spawned(ed))),
        // Part 90: the hero touching the piece it named (else the first a spawn copies), kept as it was; the piece's
        // hits, one each.
        30 => match e.trigger {
            Trigger::Touch { .. } => e.trigger.clone(),
            _ => Trigger::Touch { a: neopets_sim::level_edit::Toucher::Hero, b: neopets_sim::level_edit::Toucher::Piece(target.unwrap_or_else(|| first_spawned(ed))), within_cm: None },
        },
        31 => match e.trigger {
            Trigger::HitPiece { .. } => e.trigger.clone(),
            _ => Trigger::HitPiece { id: target.unwrap_or_else(|| first_spawned(ed)), times: 1 },
        },
        // The first timer the file starts, else "clock".
        _ => Trigger::Timer(
            ed.edits
                .pieces
                .values()
                .filter_map(|p| if let Piece::Event(e) = p { Some(e) } else { None })
                .flat_map(|e| &e.actions)
                .find_map(|a| if let EvAction::Timer { name, .. } = a { Some(name.clone()) } else { None })
                .unwrap_or_else(|| "clock".into()),
        ),
    };
    if k % TRIGGERS.len() == 1 {
        e.shape = Shape::Cylinder;
    } else if k % TRIGGERS.len() == 0 {
        e.shape = Shape::Box;
    }
    if e.trigger.has_area() && !was_area {
        e.place.size = [4.0, 3.0, 4.0];
    } else if !e.trigger.has_area() {
        e.place.size = [1.0; 3];
    }
}

/// A brand-new world of the user's (docs/LEVEL-EDITOR.md, part 5): the next free pack from 91000, named "World N",
/// on grass under the first sky, its start in the middle; the hero goes there and the editor opens on it.
pub(crate) fn new_world(ed: &mut Editor, play: &mut crate::play::Play) {
    use crate::play::quests::{USER_WORLDS, USER_WORLD_COUNT};
    let Some(pack) = (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).find(|p| !path(*p).exists()) else {
        ed.say("There are a thousand worlds already");
        return;
    };
    let edits = Edits { level: Some(NewLevel { name: format!("World {}", pack - USER_WORLDS + 1), ..NewLevel::default() }), start: Some(Place::default()), ..Edits::default() };
    if let Err(e) = save(pack, &edits) {
        ed.say(format!("The new world couldn't be saved: {e}"));
        return;
    }
    play.enter_user_world(pack, None);
    ed.reopen = true;
    let all: Vec<String> = user_worlds().into_iter().map(|(p, n)| format!("{p} {n}")).collect();
    info!("New world {pack}; the user's worlds: {}", all.join(", "));
}

/// A new world of the user's built on the current world's land (docs/EDITOR-ROADMAP.md part 26): `base PACK`, its
/// start where the hero stands, and, from a world of the disc, the characters and placed items the game has put there
/// brought in as pieces (`Play::import_pieces`); from one of the user's worlds built on a land, a new one on the same
/// land with none of them. The hero goes there and the editor opens on it. Returns the new world.
pub(crate) fn new_land_world(ed: &mut Editor, play: &mut crate::play::Play) -> Option<u32> {
    use crate::play::quests::{is_user_world, USER_WORLDS, USER_WORLD_COUNT};
    let base = play.world.pack;
    if is_user_world(base) {
        ed.say("Only a world of the game has land to build on: open the editor in one of them");
        return None;
    }
    let Some(pack) = (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).find(|p| !path(*p).exists()) else {
        ed.say("There are a thousand worlds already");
        return None;
    };
    let pieces = if play.world.land_of.is_some() { Vec::new() } else { play.import_pieces() };
    let edits = land_world_edits(play, pack, base, pieces);
    if let Err(e) = save(pack, &edits) {
        ed.say(format!("The new world couldn't be saved: {e}"));
        return None;
    }
    let n = edits.pieces.len();
    play.enter_user_world(pack, None);
    ed.reopen = true;
    ed.say(format!("World {pack} is built on world {base}'s land, with {n} of its characters, items, doors and entries"));
    info!("New world {pack} on the land of world {base}, {n} pieces brought in");
    Some(pack)
}

/// The file of a new world of the user's on world `base`'s land: named after the land's area, its start where the hero
/// stands, its music the land's, holding `pieces` (numbered from 1) with the names given.
pub(crate) fn land_world_edits(play: &crate::play::Play, pack: u32, base: u32, pieces: Vec<(Piece, Option<String>)>) -> Edits {
    use crate::play::quests::USER_WORLDS;
    let area = play.world.map_area.and_then(|m| play.area_name(m)).unwrap_or_else(|| format!("world {base}"));
    let f = play.player.loco.facing;
    let yaw = f[0].atan2(f[2]).to_degrees();
    let start = Place { at: play.player.loco.position(), turn: [(yaw * 10.0).round() / 10.0, 0.0, 0.0], size: [1.0; 3] };
    let level = NewLevel { name: format!("World {} ({area})", pack - USER_WORLDS + 1), base: Some(base), music: play.world.music.map(|m| m.0), ..NewLevel::default() };
    let names = (1u32..).zip(&pieces).filter_map(|(id, (_, n))| Some((id, n.clone()?))).collect();
    Edits { level: Some(level), start: Some(start), pieces: (1u32..).zip(pieces.into_iter().map(|(p, _)| p)).collect(), names, ..Edits::default() }
}

/// Part 102: a land world's file (`land_world_edits`) made a copy of the land: named "Copy of AREA", the land's script
/// kept (`base PACK script`), its music the land's own (none written: the land's record's plays, as in the game).
pub(crate) fn make_copy(edits: &mut Edits, play: &crate::play::Play, base: u32) {
    let area = play.world.map_area.and_then(|m| play.area_name(m)).unwrap_or_else(|| format!("world {base}"));
    if let Some(level) = edits.level.as_mut() {
        level.name = format!("Copy of {area}");
        level.keep_script = true;
        level.music = None;
    }
}

/// Part 102: a new world of the user's that is an editable copy of the current world of the disc: its land with the
/// land's own level script kept (`base PACK script`; its characters, their talk, its doors, events and story flags
/// run as in the game), named "Copy of AREA", its start where the hero stands. With `import`, the land's own
/// characters standing here come in as pieces that stand in for them (`Play::copy_pieces`: moved, renamed or taken
/// out by the user, the script still drives them by their entity) and its entries as points. `pack`: the number to
/// give it (None: the first free). The hero goes there and the editor opens on it. Returns the new world.
pub(crate) fn new_copy_world(ed: &mut Editor, play: &mut crate::play::Play, pack: Option<u32>, import: bool) -> Option<u32> {
    use crate::play::quests::{is_user_world, USER_WORLDS, USER_WORLD_COUNT};
    let base = play.world.pack;
    if is_user_world(base) || play.world.land_of.is_some() {
        ed.say("Only a world of the game can be copied: open the editor in one of them");
        return None;
    }
    let pack = match pack {
        Some(p) if !is_user_world(p) => {
            ed.say(format!("{p} isn't one of the user's worlds ({USER_WORLDS} to {})", USER_WORLDS + USER_WORLD_COUNT - 1));
            return None;
        }
        Some(p) if path(p).exists() => {
            ed.say(format!("World {p} is made already"));
            return None;
        }
        Some(p) => p,
        None => match (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).find(|p| !path(*p).exists()) {
            Some(p) => p,
            None => {
                ed.say("There are a thousand worlds already");
                return None;
            }
        },
    };
    let pieces = if import { play.copy_pieces() } else { Vec::new() };
    let mut edits = land_world_edits(play, pack, base, pieces);
    make_copy(&mut edits, play, base);
    if let Err(e) = save(pack, &edits) {
        ed.say(format!("The copy couldn't be saved: {e}"));
        return None;
    }
    let n = edits.pieces.len();
    play.enter_user_world(pack, None);
    ed.reopen = true;
    ed.say(format!("World {pack} is an editable copy of world {base}, its script kept, with {n} of its characters and entries as pieces"));
    info!("New world {pack}, a copy of world {base} with its script, {n} pieces brought in");
    Some(pack)
}

/// The user's worlds that have files, with their names.
pub(crate) fn user_worlds() -> Vec<(u32, String)> {
    use crate::play::quests::{USER_WORLDS, USER_WORLD_COUNT};
    (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).filter(|p| path(*p).exists()).map(|p| (p, stored(p).level.map_or_else(|| format!("World {p}"), |l| l.name))).collect()
}

/// The current user's world's settings changed by `f` (one undo step, applied and saved).
pub(crate) fn world_change(ed: &mut Editor, play: &mut crate::play::Play, f: impl FnOnce(&mut NewLevel, &mut Option<Place>)) {
    if !crate::play::quests::is_user_world(ed.pack) {
        ed.say("Only your own worlds have these settings (+, New world)");
        return;
    }
    let mut level = ed.edits.level.clone().unwrap_or_default();
    let mut start = ed.edits.start;
    f(&mut level, &mut start);
    ed.change(play, |e| {
        e.level = Some(level);
        e.start = start;
    });
}

/// The story flag a new flag test or flag action starts on: the last one a save keeps, which none of the levels this
/// build has reads or sets.
pub(crate) const USER_FLAG: u32 = 742;

/// What an event's action does, in the order the Inspector's button steps through them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DoKind {
    Text,
    Say,
    Show,
    Hide,
    Flag,
    Set,
    Add,
    Give,
    Take,
    Money,
    Heal,
    Quest,
    Done,
    Step,
    Wait,
    Warp,
    Go,
    Exit,
    Save,
    Credits,
    LandDoor,
    Line,
    Camera,
    Glide,
    CamOff,
    Movie,
    Walk,
    Place,
    Home,
    Face,
    Sound,
    Loop,
    Music,
    Sting,
    Haze,
    Move,
    Ride,
    Timer,
    Counter,
    Anim,
    Fight,
    Break,
    Spawn,
    Shop,
    Fade,
    Letterbox,
    Shake,
    Track,
    Hurt,
    HealBy,
    Status,
    Switch,
    Swap,
    Equip,
    Charge,
    Kill,
    Control,
    Checkpoint,
    Drop,
    Hazard,
    Effect,
    Clock,
    Game,
    Mode,
    Mover,
    Animate,
    Map,
    Bar,
    Message,
    Prompt,
    Block,
    Gate,
    Flip,
    Turn,
    React,
    If,
    Else,
    End,
    Repeat,
    Meanwhile,
    Random,
    Best,
    Pick,
    Choose,
    Or,
    Finish,
    SpawnCopy,
    Despawn,
}

impl DoKind {
    const ALL: &[DoKind] = &[
        DoKind::Text,
        DoKind::Say,
        DoKind::Show,
        DoKind::Hide,
        DoKind::Flag,
        DoKind::Set,
        DoKind::Add,
        DoKind::Give,
        DoKind::Take,
        DoKind::Money,
        DoKind::Heal,
        DoKind::Quest,
        DoKind::Done,
        DoKind::Step,
        DoKind::Wait,
        DoKind::Warp,
        DoKind::Go,
        DoKind::Exit,
        DoKind::Save,
        DoKind::Credits,
        DoKind::LandDoor,
        DoKind::Line,
        DoKind::Camera,
        DoKind::Glide,
        DoKind::CamOff,
        DoKind::Movie,
        DoKind::Walk,
        DoKind::Place,
        DoKind::Home,
        DoKind::Face,
        DoKind::Sound,
        DoKind::Loop,
        DoKind::Music,
        DoKind::Sting,
        DoKind::Haze,
        DoKind::Move,
        DoKind::Ride,
        DoKind::Timer,
        DoKind::Counter,
        DoKind::Anim,
        DoKind::Fight,
        DoKind::Break,
        DoKind::Spawn,
        DoKind::Shop,
        DoKind::Fade,
        DoKind::Letterbox,
        DoKind::Shake,
        DoKind::Track,
        DoKind::Hurt,
        DoKind::HealBy,
        DoKind::Status,
        DoKind::Switch,
        DoKind::Swap,
        DoKind::Equip,
        DoKind::Charge,
        DoKind::Kill,
        DoKind::Control,
        DoKind::Checkpoint,
        DoKind::Drop,
        DoKind::Hazard,
        DoKind::Effect,
        DoKind::Clock,
        DoKind::Game,
        DoKind::Mode,
        DoKind::Mover,
        DoKind::Animate,
        DoKind::Map,
        DoKind::Bar,
        DoKind::Message,
        DoKind::Prompt,
        DoKind::Block,
        DoKind::Gate,
        DoKind::Flip,
        DoKind::Turn,
        DoKind::React,
        DoKind::If,
        DoKind::Else,
        DoKind::End,
        DoKind::Repeat,
        DoKind::Meanwhile,
        DoKind::Random,
        DoKind::Best,
        DoKind::Pick,
        DoKind::Choose,
        DoKind::Or,
        DoKind::Finish,
        DoKind::SpawnCopy,
        DoKind::Despawn,
    ];

    pub(crate) fn of(a: &EvAction) -> DoKind {
        match a {
            EvAction::Text(_) => DoKind::Text,
            EvAction::Say { .. } => DoKind::Say,
            EvAction::Show(_) => DoKind::Show,
            EvAction::Hide(_) => DoKind::Hide,
            EvAction::Flag { .. } => DoKind::Flag,
            EvAction::Set { .. } => DoKind::Set,
            EvAction::Add { .. } => DoKind::Add,
            EvAction::Give { .. } => DoKind::Give,
            EvAction::Take { .. } => DoKind::Take,
            EvAction::Money(_) => DoKind::Money,
            EvAction::Heal => DoKind::Heal,
            EvAction::Quest { .. } => DoKind::Quest,
            EvAction::Done(_) => DoKind::Done,
            EvAction::Step { .. } => DoKind::Step,
            EvAction::Wait(_) => DoKind::Wait,
            EvAction::Warp { .. } => DoKind::Warp,
            EvAction::Go { .. } => DoKind::Go,
            EvAction::Exit { .. } => DoKind::Exit,
            EvAction::Credits => DoKind::Credits,
            EvAction::LandDoor { .. } => DoKind::LandDoor,
            EvAction::Save => DoKind::Save,
            EvAction::Line { .. } => DoKind::Line,
            EvAction::Camera { .. } => DoKind::Camera,
            EvAction::Glide { .. } => DoKind::Glide,
            EvAction::CameraOff => DoKind::CamOff,
            EvAction::Movie(_) => DoKind::Movie,
            EvAction::Walk { .. } => DoKind::Walk,
            EvAction::Place { .. } => DoKind::Place,
            EvAction::Home { .. } => DoKind::Home,
            EvAction::Face { .. } => DoKind::Face,
            EvAction::Sound { .. } => DoKind::Sound,
            EvAction::Loop { .. } => DoKind::Loop,
            EvAction::Music(_) => DoKind::Music,
            EvAction::Sting(_) => DoKind::Sting,
            EvAction::Haze(_) => DoKind::Haze,
            EvAction::Move { .. } => DoKind::Move,
            EvAction::Ride { .. } => DoKind::Ride,
            EvAction::Timer { .. } => DoKind::Timer,
            EvAction::Counter { .. } => DoKind::Counter,
            EvAction::Anim { .. } => DoKind::Anim,
            EvAction::Fight(_) => DoKind::Fight,
            EvAction::Break(_) => DoKind::Break,
            EvAction::Spawn { .. } => DoKind::Spawn,
            EvAction::Shop { .. } => DoKind::Shop,
            EvAction::Fade { .. } => DoKind::Fade,
            EvAction::Letterbox { .. } => DoKind::Letterbox,
            EvAction::Shake { .. } => DoKind::Shake,
            EvAction::Track { .. } => DoKind::Track,
            EvAction::Hurt { .. } => DoKind::Hurt,
            EvAction::HealBy(_) => DoKind::HealBy,
            EvAction::Status { .. } => DoKind::Status,
            EvAction::Switch { .. } => DoKind::Switch,
            EvAction::Swap(_) => DoKind::Swap,
            EvAction::Equip { .. } => DoKind::Equip,
            EvAction::Charge { .. } => DoKind::Charge,
            EvAction::Kill => DoKind::Kill,
            EvAction::Control(_) => DoKind::Control,
            EvAction::Checkpoint(_) => DoKind::Checkpoint,
            EvAction::Drop(_) => DoKind::Drop,
            EvAction::Hazard { .. } => DoKind::Hazard,
            EvAction::Effect { .. } => DoKind::Effect,
            EvAction::Clock(_) => DoKind::Clock,
            EvAction::Game { .. } => DoKind::Game,
            EvAction::Mode { .. } => DoKind::Mode,
            EvAction::Mover { .. } => DoKind::Mover,
            EvAction::Animate { .. } => DoKind::Animate,
            EvAction::Map { .. } => DoKind::Map,
            EvAction::Bar { .. } => DoKind::Bar,
            EvAction::Message { .. } => DoKind::Message,
            EvAction::Prompt { .. } => DoKind::Prompt,
            EvAction::Block { .. } => DoKind::Block,
            EvAction::Gate { .. } => DoKind::Gate,
            EvAction::Flip { .. } => DoKind::Flip,
            EvAction::Turn { .. } => DoKind::Turn,
            EvAction::React { .. } => DoKind::React,
            EvAction::If(_) => DoKind::If,
            EvAction::Else => DoKind::Else,
            EvAction::End => DoKind::End,
            EvAction::Repeat(_) => DoKind::Repeat,
            EvAction::Meanwhile => DoKind::Meanwhile,
            // Part 88.
            EvAction::Random { .. } => DoKind::Random,
            EvAction::Best(_) => DoKind::Best,
            EvAction::Pick(_) => DoKind::Pick,
            EvAction::Choose => DoKind::Choose,
            EvAction::Or => DoKind::Or,
            // The runner's own mark, never in a level (never listed).
            EvAction::Player(_) => DoKind::Or,
            // Part 91.
            EvAction::Finish { .. } => DoKind::Finish,
            EvAction::SpawnCopy(_) => DoKind::SpawnCopy,
            EvAction::Despawn(_) => DoKind::Despawn,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            DoKind::Text => "Text",
            DoKind::Say => "Say",
            DoKind::Show => "Show",
            DoKind::Hide => "Hide",
            DoKind::Flag => "Flag",
            DoKind::Set => "Set",
            DoKind::Add => "Add",
            DoKind::Give => "Give",
            DoKind::Take => "Take",
            DoKind::Money => "NP",
            DoKind::Heal => "Heal",
            DoKind::Quest => "Quest",
            DoKind::Done => "Done",
            DoKind::Step => "Step",
            DoKind::Wait => "Wait",
            DoKind::Warp => "Warp",
            DoKind::Go => "Go",
            DoKind::Exit => "Exit",
            DoKind::Credits => "Credits",
            DoKind::LandDoor => "Land door",
            DoKind::Save => "Save",
            DoKind::Line => "Line",
            DoKind::Camera => "Camera",
            DoKind::Glide => "Glide",
            DoKind::CamOff => "Cam off",
            DoKind::Movie => "Movie",
            DoKind::Walk => "Walk",
            DoKind::Place => "Place",
            DoKind::Home => "Home",
            DoKind::Face => "Face",
            DoKind::Sound => "Sound",
            DoKind::Loop => "Loop",
            DoKind::Music => "Music",
            DoKind::Sting => "Sting",
            DoKind::Haze => "Haze",
            DoKind::Move => "Move",
            DoKind::Ride => "Ride",
            DoKind::Timer => "Timer",
            DoKind::Counter => "Counter",
            DoKind::Anim => "Animation",
            DoKind::Fight => "Fight",
            DoKind::Break => "Break",
            DoKind::Spawn => "Spawn",
            DoKind::Shop => "Shop",
            DoKind::Fade => "Fade",
            DoKind::Letterbox => "Letterbox",
            DoKind::Shake => "Shake",
            DoKind::Track => "Track",
            DoKind::Hurt => "Hurt",
            DoKind::HealBy => "Heal+",
            DoKind::Status => "Status",
            DoKind::Switch => "Switch",
            DoKind::Swap => "Swap",
            DoKind::Equip => "Equip",
            DoKind::Charge => "Charge",
            DoKind::Kill => "Kill",
            DoKind::Control => "Control",
            DoKind::Checkpoint => "Checkpoint",
            DoKind::Drop => "Drop",
            DoKind::Hazard => "Hazard",
            DoKind::Effect => "Effect",
            DoKind::Clock => "Clock",
            DoKind::Game => "Game",
            DoKind::Mode => "Mode",
            DoKind::Mover => "Mover",
            DoKind::Animate => "Animate",
            DoKind::Map => "Map",
            DoKind::Bar => "Bar",
            DoKind::Message => "Message",
            DoKind::Prompt => "Prompt",
            DoKind::Block => "Block",
            DoKind::Gate => "Gate",
            DoKind::Flip => "Flip",
            DoKind::Turn => "Turn",
            DoKind::React => "React",
            DoKind::If => "If",
            DoKind::Else => "Else",
            DoKind::End => "End",
            DoKind::Repeat => "Repeat",
            DoKind::Meanwhile => "Meanwhile",
            DoKind::Random => "Random",
            DoKind::Best => "Best",
            DoKind::Pick => "Pick",
            DoKind::Choose => "Choose",
            DoKind::Or => "Or",
            DoKind::Finish => "Mode ends",
            DoKind::SpawnCopy => "Spawn a copy",
            DoKind::Despawn => "Despawn",
        }
    }

    fn next(self) -> DoKind {
        let i = DoKind::ALL.iter().position(|k| *k == self).unwrap_or(0);
        DoKind::ALL[(i + 1) % DoKind::ALL.len()]
    }

    /// The kind before (report 383: the kind button's right click).
    fn prev(self) -> DoKind {
        let n = DoKind::ALL.len();
        let i = DoKind::ALL.iter().position(|k| *k == self).unwrap_or(0);
        DoKind::ALL[(i + n - 1) % n]
    }

    pub(crate) fn named(word: &str) -> Option<DoKind> {
        DoKind::ALL.iter().copied().find(|k| k.name().replace(' ', "").eq_ignore_ascii_case(word) || (word.eq_ignore_ascii_case("money") && *k == DoKind::Money))
    }
}

/// A picked quest's new settings naming it as another quest of the level is named (part 49): what to say, if so (a
/// level's quests are told apart by their names).
pub(crate) fn quest_name_taken(ed: &Editor, p: &Piece) -> Option<String> {
    let (Piece::Quest(q), Some(Sel::Piece(me))) = (p, ed.selected) else { return None };
    ed.edits
        .pieces
        .iter()
        .find(|(id, x)| **id != me && matches!(x, Piece::Quest(o) if o.name == q.name))
        .map(|(id, _)| format!("Quest {id} is called \"{}\" already: each quest of a level has a name of its own", q.name))
}

/// The quest a new Quest, Step or Done action (or test) names: the last one any event of the level starts, else the
/// level's last quest made of steps (part 49), else "Quest".
fn last_quest(ed: &Editor) -> String {
    ed.edits
        .pieces
        .values()
        .filter_map(|p| if let Piece::Event(e) = p { Some(e) } else { None })
        .flat_map(|e| e.actions.iter())
        .filter_map(|a| if let EvAction::Quest { name, .. } | EvAction::Step { name, .. } = a { Some(name.clone()) } else { None })
        .last()
        .or_else(|| ed.edits.pieces.values().filter_map(|p| if let Piece::Quest(q) = p { Some(q.name.clone()) } else { None }).last())
        .unwrap_or_else(|| "Quest".into())
}

/// A new action of a kind with its first values: no words yet, the first thing added to the level, the editor's
/// flag set, a value named "count", one item 1, 10 Neopoints, the level's last quest, a second, or this world's
/// first entry record or point.
fn new_action(ed: &Editor, kind: DoKind) -> EvAction {
    let first = ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Added(_))).map_or(0, |(id, _)| *id);
    let point = ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Point(_))).map_or(0, |(id, _)| *id);
    let cameras: Vec<u32> = ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Camera(_))).map(|(id, _)| *id).collect();
    let path = ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Path(_))).map_or(0, |(id, _)| *id);
    let character = ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Added(a) if matches!(a.thing, neopets_sim::level_edit::Thing::Character { .. }))).map(|(id, _)| *id);
    let model = ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Added(a) if matches!(a.thing, neopets_sim::level_edit::Thing::Model { .. }))).map_or(0, |(id, _)| *id);
    let (camera, last_camera) = (cameras.first().copied().unwrap_or(0), cameras.last().copied().unwrap_or(0));
    match kind {
        DoKind::Text => EvAction::Text(String::new()),
        // On a talk event, the name the user gave the character talked to.
        DoKind::Say => {
            let who = match picked_event(ed).map(|(_, e)| e.trigger.clone()) {
                Some(Trigger::Talk(t)) => ed.edits.name(t).unwrap_or("Someone").to_string(),
                _ => "Someone".to_string(),
            };
            EvAction::Say { who, text: String::new() }
        }
        DoKind::Show => EvAction::Show(first),
        DoKind::Hide => EvAction::Hide(first),
        DoKind::Flag => EvAction::Flag { flag: USER_FLAG, on: true },
        DoKind::Set => EvAction::Set { name: "count".into(), n: 0 },
        DoKind::Add => EvAction::Add { name: "count".into(), n: 1 },
        DoKind::Give => EvAction::Give { item: 1, n: 1 },
        DoKind::Take => EvAction::Take { item: 1, n: 1 },
        DoKind::Money => EvAction::Money(10),
        DoKind::Heal => EvAction::Heal,
        DoKind::Save => EvAction::Save,
        DoKind::Quest => EvAction::Quest { name: last_quest(ed), text: String::new() },
        DoKind::Done => EvAction::Done(last_quest(ed)),
        DoKind::Step => EvAction::Step { name: last_quest(ed), to: None },
        DoKind::Wait => EvAction::Wait(1.0),
        DoKind::Warp => EvAction::Warp { pack: ed.pack, entry: 0 },
        DoKind::Go => EvAction::Go { pack: ed.pack, point },
        // Part 51: the trip with a door's fades; the credits.
        DoKind::Exit => EvAction::Exit { pack: ed.pack, point },
        DoKind::Credits => EvAction::Credits,
        // Part 59: the land's door 0 (a world on a disc world's land).
        DoKind::LandDoor => EvAction::LandDoor { door: 0 },
        // The world the level's last line came from, else this one (a disc world) or the first with text.
        DoKind::Line => {
            let last = ed.edits.pieces.values().filter_map(|p| if let Piece::Event(e) = p { Some(e) } else { None }).flat_map(|e| &e.actions).filter_map(|a| if let EvAction::Line { pack, .. } = a { Some(*pack) } else { None }).last();
            let here = (!crate::play::quests::is_user_world(ed.pack)).then_some(ed.pack);
            EvAction::Line { pack: last.or(here).or(ed.line_world).unwrap_or(ed.pack), n: 0 }
        }
        DoKind::Camera => EvAction::Camera { id: camera, look: false, at: None },
        DoKind::Glide => EvAction::Glide { id: last_camera, seconds: 2.0 },
        DoKind::CamOff => EvAction::CameraOff,
        DoKind::Movie => EvAction::Movie(0),
        DoKind::Walk => EvAction::Walk { who: character, point, wait: true },
        DoKind::Place => EvAction::Place { id: character.unwrap_or(0), point },
        DoKind::Home => EvAction::Home { who: character.unwrap_or(0), wait: false },
        DoKind::Face => EvAction::Face { who: None, at: character },
        DoKind::Sound => EvAction::Sound { cue: 0, at: None, bank: None },
        // Part 41: the main bank's first sound looping, heard everywhere; the music off; the first stinger.
        DoKind::Loop => EvAction::Loop { cue: 0, at: None, bank: None, on: true },
        DoKind::Music => EvAction::Music(Some(neopets_sim::level_edit::Tune::Off)),
        DoKind::Sting => EvAction::Sting(0),
        DoKind::Haze => EvAction::Haze(neopets_sim::level_edit::Haze::Own { colour: [170, 180, 200], strength: 0.5, depth: 0.0, tint: [0; 3], tint_strength: 0.0 }),
        DoKind::Move => EvAction::Move { id: model, point, seconds: 1.0, wait: false },
        DoKind::Timer => EvAction::Timer { name: "clock".into(), seconds: Some(30.0), repeat: false },
        DoKind::Counter => EvAction::Counter { name: "count".into(), label: Some("Count".into()), of: None, shown: neopets_sim::level_edit::Shown::List },
        DoKind::Anim => EvAction::Anim { who: character, anim: neopets_sim::level_edit::Clip::Number(0), looped: false, wait: false },
        DoKind::Ride => EvAction::Ride { path, seconds: 4.0, up: neopets_sim::level_edit::RIDE_UP, look: false, at: None },
        DoKind::Fight => EvAction::Fight(ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Boss(_))).map_or(0, |(id, _)| *id)),
        DoKind::Break => EvAction::Break(first_breakable(ed)),
        DoKind::Spawn => EvAction::Spawn { id: first_spawner(ed), on: true },
        DoKind::Shop => EvAction::Shop { id: first_shop(ed), on: true },
        DoKind::Fade => EvAction::Fade { out: true, seconds: neopets_sim::level_edit::FADE_DEFAULT, colour: [0; 3], wait: true },
        DoKind::Letterbox => EvAction::Letterbox { on: true, seconds: neopets_sim::level_edit::FADE_DEFAULT, wait: false },
        DoKind::Shake => EvAction::Shake { seconds: 1.0, strength: 1.0 },
        // The level's first two cameras (or the one twice), two seconds apart.
        DoKind::Track => EvAction::Track { keys: vec![(0.0, camera), (2.0, cameras.get(1).copied().unwrap_or(camera))], look: false, at: None },
        // Part 34: 2 HP, 10 HP back, poison for its own length, control taken, the first point, the first hazard off.
        DoKind::Hurt => EvAction::Hurt { n: 2, knock: 0.0, from: None },
        DoKind::HealBy => EvAction::HealBy(10),
        DoKind::Status => EvAction::Status { code: 2, seconds: -1 },
        // Part 47: a switch to Roberta with its effects; switching opened both ways; the Fire Mote in the weapon word;
        // 100 charge for the weapon word's Mote.
        DoKind::Switch => EvAction::Switch { hero: 1, effects: true, fade: false },
        DoKind::Swap => EvAction::Swap(2),
        DoKind::Equip => EvAction::Equip { mote: Some(neopets_sim::level_edit::MOTES.0), word: 2, hero: None },
        DoKind::Charge => EvAction::Charge { mote: None, word: 2, n: 100 },
        DoKind::Kill => EvAction::Kill,
        DoKind::Control => EvAction::Control(false),
        DoKind::Checkpoint => EvAction::Checkpoint(point),
        DoKind::Drop => EvAction::Drop(point),
        DoKind::Hazard => EvAction::Hazard { id: first_hazard(ed), on: false },
        // Part 38: the first effect started.
        DoKind::Effect => EvAction::Effect { id: first_effect(ed), on: true },
        // Part 39: the HUD clock counting up; the first game started.
        DoKind::Clock => EvAction::Clock(neopets_sim::level_edit::ClockDo::Up(None)),
        DoKind::Game => EvAction::Game { id: first_game(ed), on: true },
        // Part 87: the level's first mode on.
        DoKind::Mode => EvAction::Mode { id: ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Mode(_))).map_or(0, |(id, _)| *id), on: true },
        // Part 45: the first mover started; the first added model's clip played once.
        DoKind::Mover => EvAction::Mover { id: first_mover(ed), go: neopets_sim::level_edit::MoverDo::Start, wait: false },
        DoKind::Animate => EvAction::Animate { id: first_model(ed), object: false, how: neopets_sim::level_edit::AnimDo::Play(1.0), wait: false },
        // Part 48: the map of the level's first dig site.
        DoKind::Map => EvAction::Map { world: None, dig: first_dig(ed) },
        // Part 50: the bar on the first added thing, an empty message, the L1 prompt with no words yet.
        DoKind::Bar => EvAction::Bar { id: Some(first), name: None },
        DoKind::Message => EvAction::Message { text: Some(String::new()), seconds: neopets_sim::level_edit::MESSAGE_SECONDS },
        DoKind::Prompt => EvAction::Prompt { button: 0, text: Some(String::new()), seconds: None },
        // Part 53: the level's first block put back, gate opened, plate or switch flipped, statue turned, reaction set off.
        DoKind::Block => EvAction::Block { id: first_puzzle(ed, &["block"]), go: neopets_sim::level_edit::BlockDo::Home },
        DoKind::Gate => EvAction::Gate { id: first_puzzle(ed, &["gate"]), go: neopets_sim::level_edit::GateDo::Open, wait: false },
        DoKind::Flip => EvAction::Flip { id: first_puzzle(ed, &["plate", "hitswitch"]), on: None },
        DoKind::Turn => EvAction::Turn { id: first_puzzle(ed, &["statue"]), to: false, degrees: None, wait: false },
        DoKind::React => EvAction::React { id: first_puzzle(ed, &["reaction"]), wait: false },
        // Part 35: an if on the editor's flag, a block run twice.
        DoKind::If => EvAction::If(vec![Test::Flag { flag: USER_FLAG, on: true }]),
        DoKind::Else => EvAction::Else,
        DoKind::End => EvAction::End,
        DoKind::Repeat => EvAction::Repeat(2),
        DoKind::Meanwhile => EvAction::Meanwhile,
        // Part 88: a die's roll; the score's best kept; the level's first list picking; a choose's block and its or.
        DoKind::Random => EvAction::Random { name: "roll".into(), lo: 1, hi: 6 },
        DoKind::Best => EvAction::Best("score".into()),
        DoKind::Pick => EvAction::Pick(ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::List(_))).map_or(0, |(id, _)| *id)),
        DoKind::Choose => EvAction::Choose,
        DoKind::Or => EvAction::Or,
        // Part 91: the level's first mode, won.
        DoKind::Finish => EvAction::Finish { id: ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Mode(_))).map_or(0, |(id, _)| *id), won: true },
        // Part 89: a copy of the first piece a spawn copies (else the first added thing) for 10 seconds; every copy gone.
        DoKind::SpawnCopy => EvAction::SpawnCopy(neopets_sim::level_edit::SpawnCopy { id: first_spawned(ed), at: None, seconds: Some(10.0), list: None, moves: None }),
        DoKind::Despawn => EvAction::Despawn(None),
    }
}

/// An action's words after its keyword (`fade out 1 white` gives `out 1 white`).
fn rest_words(a: &EvAction) -> String {
    let t = neopets_sim::level_edit::action_text(a);
    t.split_once(' ').map_or(String::new(), |(_, r)| r.to_string())
}

/// A camera's look words: none, `look` (the hero) or `look ID`.
fn look_words(look: bool, at: Option<u32>) -> String {
    match (look, at) {
        (false, _) => String::new(),
        (true, None) => "look".into(),
        (true, Some(t)) => format!("look {t}"),
    }
}

/// `look` (the hero) or `look ID` read from typed words, else no look.
fn read_look_words(w: &[&str]) -> Result<(bool, Option<u32>), &'static str> {
    match w.iter().position(|t| *t == "look") {
        None => Ok((false, None)),
        Some(k) => match w.get(k + 1) {
            None => Ok((true, None)),
            Some(t) => Ok((true, Some(t.parse::<u32>().map_err(|_| "look, or look and an added model's or character's id")?))),
        },
    }
}

/// The level's first shop's id (0 when it has none).
pub(crate) fn first_shop(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Shop(_))).map_or(0, |(id, _)| *id)
}

/// The + menu's Shop (part 30): a shop's box ahead of the camera, open, its prices as set. Items added in it with
/// a price are its stock.
pub(crate) fn new_shop(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [0.0; 3], size: neopets_sim::level_edit::SHOP_SIZE };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Shop(neopets_sim::level_edit::Shop { place, times: 1.0, keeper: None, off: false }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say("A shop: add items in its box and give each a price (the Inspector's For sale)");
}

/// A new book station (part 50): the game's station volume, `BOOK_SIZE`, holding book 1, ahead of the camera.
pub(crate) fn new_book(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [0.0; 3], size: neopets_sim::level_edit::BOOK_SIZE };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Book(neopets_sim::level_edit::BookStation { place, book: 1 }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say("A book station: standing in it shows Read Book; the Inspector's Settings choose the book (1 to 88)");
}

/// A new sign (part 50): this build's plain board ahead of the camera, facing it, saying "Sign" until other words are
/// typed in the Inspector's Settings.
pub(crate) fn new_sign(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let f = camera.forward();
    let yaw = (-f.x).atan2(-f.z).to_degrees().round();
    let place = Place { at, turn: [yaw, 0.0, 0.0], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Sign(neopets_sim::level_edit::Sign { place, text: "Sign".into(), on: None, reach: neopets_sim::level_edit::SIGN_REACH }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say("A sign: type its words in the Inspector's Settings (\"Words\" on ID puts them on a signpost model of the disc)");
}

/// The level's first hazard's id (0 when it has none).
pub(crate) fn first_hazard(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Hazard(_))).map_or(0, |(id, _)| *id)
}

/// The level's first effect's id (0 when it has none).
pub(crate) fn first_effect(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Effect(_))).map_or(0, |(id, _)| *id)
}

/// A new effect (part 38): the one asked for (the Effects folder's tile), else the last picked, else the first the
/// disc's worlds place that draws sprites, on the floor where it is dropped or ahead of the camera, running.
pub(crate) fn new_effect(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, toward: Option<Vec3>, fx: Option<i32>) {
    let table = play.effect_table.clone();
    let fx = fx.or(ed.effect_pick).filter(|f| table.find(*f).is_some()).or_else(|| {
        let placed: std::collections::BTreeSet<i32> = play.world.placed_effects.iter().map(|p| p.id).collect();
        let sprites = |d: &neopets_sim::effect::Definition| d.nodes.iter().any(|&k| table.nodes.get(k).is_some_and(|n| n.material.is_some()));
        table.definitions.iter().find(|d| placed.contains(&d.id) && sprites(d)).or_else(|| table.definitions.iter().find(|d| sprites(d))).map(|d| d.id)
    });
    let Some(fx) = fx else {
        ed.say("The game's effect table has no effects to place".to_string());
        return;
    };
    ed.effect_pick = Some(fx);
    let (at, _) = spot_ahead(ed, play, camera, toward);
    let place = Place { at, turn: [0.0; 3], size: [1.0; 3] };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Effect(neopets_sim::level_edit::Effect { place, fx, scale: 1.0, once: false, off: false }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Effect {id} added: the game's effect {fx}, running (the Inspector's Settings: the effect, scale, once, off; the Project's Effects folder has them all)"));
}

/// What an effect does, said for the Inspector.
fn effect_description(id: u32, x: &neopets_sim::level_edit::Effect) -> String {
    format!(
        "Effect {id}: the game's effect {}{}, {}{}. It plays as the game plays the effects its worlds place: turned with the piece (most send their particles up its up), the near or far emitters by the camera's distance, none when the camera is far. It plays here in the editor too. An event's effect action starts and stops it; move takes it to a point.",
        x.fx,
        if x.scale != 1.0 { format!(" at scale {}", x.scale) } else { String::new() },
        if x.once { "played through once when the hero comes in and at each start" } else { "started again each time its emitters run out" },
        if x.off { "; it starts off" } else { "" }
    )
}

/// The Inspector's words for a minigame (part 39).
fn game_description(id: u32, g: &neopets_sim::level_edit::Game) -> String {
    use neopets_sim::level_edit::GameKind;
    let off = if g.off { " It starts off: an event's game ID start opens it." } else { "" };
    match &g.kind {
        GameKind::Wheel { copy, model } => format!(
            "Prize wheel {id}: the game's {copy} wheel (its fee, lines, pay-outs and rules). Standing in its box shows the game's Square prompt; Square checks the fee, asks, takes the fee, lights the cells and spins: Square stops it, a lit cell wins and goes on or cashes out. {}{off} Its end runs the won or lost events; score is the wins.",
            model.map_or("Give it model ID (an added model, the 1023 wheel's object 0) to turn and light.".to_string(), |m| format!("It turns and lights model {m}."))
        ),
        GameKind::Trial { limit, down, finish } => format!(
            "Time trial {id}: walking through this gate starts the HUD clock ({}); {} stops it and shows the time.{off} Won at the finish (score: the seconds taken), lost when the clock runs out.",
            if *down { format!("down from {limit} s") } else { format!("up, to {limit} s") },
            finish.map_or("walking through this gate again".to_string(), |p| format!("walking through the same gate on point {p}"))
        ),
        GameKind::Find { things, spots, limit } => format!(
            "Find game {id}: walking into its box sets out {} things ({}){}; picking up an item or talking to a character finds it.{}{off} Won when all are found, lost when the clock runs out; score is how many were found.",
            things.len(),
            things.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" "),
            if spots.is_empty() { String::new() } else { format!(", each at its own random point of {}", spots.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" ")) },
            limit.map_or(String::new(), |l| format!(" The clock counts down from {l} s, blinking red under 10."))
        ),
        GameKind::Targets { things, hits, limit } => format!(
            "Targets {id}: walking into its box puts up {} targets; each falls after {hits} of the hero's blows, shots or Mote powers.{}{off} Won when all are down, lost when the clock runs out; score is how many are down.",
            things.len(),
            limit.map_or(String::new(), |l| format!(" The clock counts down from {l} s."))
        ),
        GameKind::Delivery { item, count, from, to } => format!(
            "Delivery {id}: {} gives the hero {count} of item {item}; talking to {to} while he carries it takes every one, done for good in the saved game (score 2), and runs the won events.{off}",
            from.map_or("an event's game ID start".to_string(), |f| format!("talking to {f}"))
        ),
        GameKind::Shrine { need, hold } => format!(
            "Petpet shrine {id}: the world's Mortogs (the Project's Mortog, character 539 0) chased into its zone, a disc {:.1} across, hold there {} to {} s; each odd-numbered rise of the count adds 5 s to both.{off} Won when {need} hold at once, and then they hold for good; score is how many hold.",
            g.place.size[0],
            hold.0,
            hold.1
        ),
    }
}

/// The + menu's climbing pieces (part 46), in its order.
pub(crate) const CLIMB_KINDS: [neopets_sim::level_edit::ClimbKind; 6] = {
    use neopets_sim::level_edit::ClimbKind::*;
    [Ladder, Wall, Ceiling, Ledge, Line, Anchor]
};

/// A climbing piece's name in the editor.
pub(crate) fn climb_name(k: neopets_sim::level_edit::ClimbKind) -> &'static str {
    use neopets_sim::level_edit::ClimbKind::*;
    match k {
        Ladder => "Ladder",
        Wall => "Climb wall",
        Ceiling => "Climb ceiling",
        Ledge => "Ledge",
        Line => "Grab line",
        Anchor => "Rope Gun anchor",
    }
}

/// A climbing piece's word in a level script's `climb WHICH`.
fn climb_script_word(k: neopets_sim::level_edit::ClimbKind) -> &'static str {
    use neopets_sim::level_edit::ClimbKind::*;
    match k {
        Ladder => "ladder",
        Wall => "wall",
        Ceiling => "ceiling",
        Ledge => "ledge",
        Line => "line",
        Anchor => "anchor",
    }
}

/// The Inspector's words for a climbing piece (part 46).
fn climb_description(id: u32, x: &neopets_sim::level_edit::Climb) -> String {
    use neopets_sim::level_edit::ClimbKind::*;
    let [w, h, d] = x.place.size;
    let look = match x.model {
        Some(m) => format!(" Its look is added model {m}."),
        None => " It is drawn plain (this build's own look; give it model ID for an added model's).".to_string(),
    };
    let solid = if x.solid { " Its box is solid: the hero is stopped by it and stands on it." } else { "" };
    match x.kind {
        Ladder => format!(
            "Ladder {id}, {w} wide and {h} high: the game's ladder (state 41). Walking or jumping into its front takes hold of it; up and down climb it rung by rung (every 1.25 from 0.45), at the top he climbs off onto what is behind it (stand it about 1.2 above that floor), Cross jumps off.{solid}{look}"
        ),
        Wall => format!(
            "Climb wall {id}, {w} wide and {h} high: the game's climbing panel (state 21). Walking or jumping into its front takes hold of it; the stick climbs it any way, at the top he hangs from its edge and climbs over onto its top. Walls side by side or one on another in the same plane are climbed from one to the next, and round corners where their sides meet.{solid}{look}"
        ),
        Ceiling => format!("Climb ceiling {id}, {w} by {d}: the game's ceiling panel (state 21). Jumping under it takes hold of it; the stick moves him along it hand over hand, and Square lets go within 2 seconds of a move.{solid}{look}"),
        Ledge => format!(
            "Ledge {id}: the top edge of its front, {w} long and {h} above its bottom, is the game's ledge (states 30, 35, 37 and 47). Jumping at it hangs from it (or, when it is low, climbs straight up); the stick shimmies him along it and onto the ledges joined at its ends, up climbs onto it and Square lets go; walking slowly off its top drops him into the hang.{solid}{look}"
        ),
        Line => format!(
            "Grab line {id}, {d} long: the game's grab line (state 28). Jumping at its first half takes hold of it; he slides down it to its end and lets go, Square lets go sooner, and Cross with the stick to a side leaps to a line beside it.{look}"
        ),
        Anchor => format!("Rope Gun anchor {id}: a target for the Rope Gun (item 36; state 27). With it in sight, R2 fires the rope at it and reels the hero up to it, where he hangs until he lets go.{look}"),
    }
}

/// A new climbing piece of kind `k` (part 46) ahead of the camera, its front toward the camera: a ladder, a solid
/// climb wall, a solid climb ceiling 5 up, a solid ledge block, a grab line 5 up running away from the camera, or an
/// anchor 12 up.
pub(crate) fn new_climb(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, k: neopets_sim::level_edit::ClimbKind) {
    use neopets_sim::level_edit::{Climb, ClimbKind::*};
    let (mut at, yaw) = spot_ahead(ed, play, camera, None);
    let turn = match k {
        Line => [yaw, 0.0, 0.0],
        _ => [wrap_degrees(yaw + 180.0), 0.0, 0.0],
    };
    at[1] += match k {
        Ceiling | Line => 5.0,
        Anchor => 12.0,
        _ => 0.0,
    };
    let place = Place { at, turn: if k == Anchor { [0.0; 3] } else { turn }, size: k.size() };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Climb(Climb { place, kind: k, solid: matches!(k, Wall | Ceiling | Ledge), model: None }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!(
        "{} {id} added: {}",
        climb_name(k),
        match k {
            Ladder => "lean it against something to climb onto (Scale sizes it; the Inspector's Settings: solid, model ID)",
            Wall | Ledge => "its front faces the camera (Scale sizes it; the Inspector's Settings: solid, model ID)",
            Ceiling => "hung from underneath, 5 up (Scale sizes it; the Inspector's Settings: solid, model ID)",
            Line => "it runs away from the camera, 5 up (Scale's z is its length)",
            Anchor => "the Rope Gun fires at it (Move puts it where the rope should take the hero)",
        }
    ));
}

/// A climbing piece's outline (part 46).
fn climb_edges(x: &neopets_sim::level_edit::Climb) -> Vec<(Vec3, Vec3)> {
    use neopets_sim::level_edit::ClimbKind::*;
    let p = &x.place;
    let pt = |a: f32, b: f32, c: f32| Vec3::from(p.point([a, b, c]));
    let [w, h, d] = p.size;
    let arrow = |from: Vec3, dir: Vec3, side: Vec3| {
        let tip = from + dir * 1.2;
        vec![(from, tip), (tip, tip - dir * 0.35 + side * 0.25), (tip, tip - dir * 0.35 - side * 0.25)]
    };
    let [ax, ay, az] = p.axes().map(Vec3::from);
    match x.kind {
        Ladder | Wall | Ledge => {
            let mut v = area_edges(p, false);
            let from = if x.kind == Ledge { pt(0.0, h, d * 0.5) } else { pt(0.0, h * 0.5, d * 0.5) };
            v.extend(arrow(from, az, ay));
            v
        }
        Ceiling => {
            let mut v = area_edges(p, false);
            v.extend(arrow(pt(0.0, 0.0, 0.0), -ay, ax));
            v
        }
        Line => {
            let (a, b) = (pt(0.0, 0.0, 0.0), pt(0.0, 0.0, d));
            let half = pt(0.0, 0.0, d * 0.5);
            let r = (w * 0.5).max(0.3);
            vec![(a, b), (a - ax * r, a + ax * r), (a - ay * r, a + ay * r), (half - ay * r * 2.0, half + ay * r * 2.0), (b - ax * r, b + ax * r)]
        }
        Anchor => {
            let c = Vec3::from(p.at);
            let r = 0.6;
            let side = [c + Vec3::X * r, c + Vec3::Z * r, c - Vec3::X * r, c - Vec3::Z * r];
            let (top, bottom) = (c + Vec3::Y * r * 1.4, c - Vec3::Y * r * 1.4);
            let mut v: Vec<(Vec3, Vec3)> = side.iter().flat_map(|&q| [(q, top), (q, bottom)]).collect();
            v.extend((0..4).map(|k| (side[k], side[(k + 1) % 4])));
            v
        }
    }
}

/// A puzzle piece's name in the editor (part 53).
pub(crate) fn puzzle_name(k: &neopets_sim::level_edit::PuzzleKind) -> &'static str {
    use neopets_sim::level_edit::PuzzleKind::*;
    match k {
        Block { .. } => "Push block",
        Plate { .. } => "Pressure plate",
        Switch { .. } => "Hit switch",
        Statue { .. } => "Turning statue",
        Gate { .. } => "Gate",
        Reaction { .. } => "Reaction object",
    }
}

/// What a puzzle piece's settings can say (the Inspector's Settings line, part 53).
pub(crate) fn puzzle_help(k: &neopets_sim::level_edit::PuzzleKind) -> String {
    use neopets_sim::level_edit::PuzzleKind::*;
    match k {
        Block { .. } => "model ID (an added model carried with it instead of its plain crate), room W D (pushes keep it inside W by D round where it was put). Scale's x is its size, y its height.",
        Plate { .. } => "model ID (shown while it is off), on ID (shown while it is on), hero or blocks (only that presses it; left out: both), stays (on for good once pressed).",
        Switch { .. } => "model ID (shown while it is off), on ID (shown while it is on), stays (on for good once struck).",
        Statue { .. } => "model ID (turned with it), start DEGREES (turned that far as the world starts), step DEGREES (each Square press; 45 left out). On while it faces as placed.",
        Gate { .. } => "model ID (carried with it), slide X Y Z or swing DEGREES (left out: it sinks its own height), seconds S (1.5 left out), open (it starts open), by ID ID ... (the plates, hit switches and statues that open it when all are on).",
        Reaction { .. } => "idle ID (an added model, its clip looped), react ID (an added model, shown and played once when set off), speed S (the reaction clip's pace).",
    }
    .into()
}

/// The Inspector's words for a puzzle piece (part 53).
fn puzzle_description(id: u32, x: &neopets_sim::level_edit::Puzzle) -> String {
    use neopets_sim::level_edit::{GateWay, Press, PuzzleKind::*};
    let [w, h, d] = x.place.size;
    let look = |what: &str| match x.model {
        Some(m) => format!(" Its look is added model {m}{what}."),
        None => " It is drawn plain (this build's own look; give it model ID for an added model's).".to_string(),
    };
    let on_look = match (x.model, x.other) {
        (_, Some(o)) => format!(" Added model {o} is shown while it is on{}.", x.model.map_or(String::new(), |m| format!(", {m} while it is off"))),
        (Some(m), None) => format!(" Its look is added model {m}."),
        (None, None) => " It is drawn plain (this build's own look: give it model ID and on ID for added models).".to_string(),
    };
    match &x.kind {
        Block { room } => format!(
            "Push block {id}, {w} on a side and {h} high: one of the game's push blocks (SPEC-0048). The hero walks up to a side and Square takes hold; the stick pushes or pulls it {} a time; another block stops it, and it stays at its height (blocks don't fall). {}{}",
            w * 0.5,
            match room {
                Some([rw, rd]) => format!("Its pushes keep it inside its room, {rw} by {rd} round where it is put (the outline on the ground), as the game's floor patches keep its blocks."),
                None => "It may be pushed anywhere (give it room W D to keep it in).".to_string(),
            },
            look(", carried with it")
        ),
        Plate { by, stays } => format!(
            "Pressure plate {id}, {w} by {d}: on while {} on it (the game's moving-rectangle contacts), {}.{on_look} An event's switched {id} runs as it changes; switch {id} on tests it.",
            match by {
                Press::Both => "the hero or a block stands",
                Press::Hero => "the hero stands",
                Press::Blocks => "a block stands",
            },
            if *stays { "and for good once pressed" } else { "off when they leave" }
        ),
        Switch { stays } => format!(
            "Hit switch {id}: the hero's blow (a swing, a shot, a Mote power) flips it {}; not again within 0.4 s. It is solid.{on_look} An event's switched {id} runs as it changes.",
            if *stays { "on, and it stays on" } else { "on, and off at the next" }
        ),
        Statue { start, step } => format!(
            "Turning statue {id}: Square beside it turns it {step} degrees (the hero held for the turn and half a second, as the game's 1353 statues turn), starting {start} degrees round. It is on while it faces as placed (its arrow). It is solid.{}",
            look(", turned with it")
        ),
        Gate { way, seconds, open, by } => format!(
            "Gate {id}, {w} by {h}: it opens {} over {seconds} s{}{}. It is solid, and the hero standing on it rides it.{}",
            match way {
                None => "by sinking its own height into the floor".to_string(),
                Some(GateWay::Slide([a, b, c])) => format!("by sliding {a} {b} {c} along its own axes"),
                Some(GateWay::Swing(g)) => format!("by swinging {g} degrees about its left edge"),
            },
            if *open { ", starting open" } else { "" },
            if by.is_empty() { ". An event's gate ID open or shut works it (give it by ID ... to open it from switches)".to_string() } else { format!(", while {} all are on", by.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", ")) },
            look(", carried with it")
        ),
        Reaction { speed } => format!(
            "Reaction object {id}: added model {} is shown, its clip looped; a blow on its box (or a react {id} action) shows {} and plays its clip once{}, then the idle one again (SPEC-0048's reaction object). A blow while it reacts does nothing.",
            x.model.map_or("?".to_string(), |m| m.to_string()),
            x.other.map_or("?".to_string(), |m| m.to_string()),
            if *speed != 1.0 { format!(" at {speed} times") } else { String::new() }
        ),
    }
}

/// A new puzzle piece of kind `word` (part 53) ahead of the camera, its front toward the camera: a block (its sides
/// along the world's axes), a plate, a hit switch, a statue, a gate opened by the level's plates, hit switches and
/// statues, or a reaction of the picked added model (or the first) and the next one, where the first stands.
pub(crate) fn new_puzzle(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, word: &str) {
    use neopets_sim::level_edit::{Puzzle, PuzzleKind};
    let Some(mut kind) = PuzzleKind::of_word(word) else { return };
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let mut place = Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: kind.size() };
    let (mut model, mut other) = (None, None);
    match &mut kind {
        PuzzleKind::Block { .. } => place.turn = [0.0; 3],
        PuzzleKind::Gate { by, .. } => *by = ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Puzzle(x) if x.kind.is_switch())).map(|(id, _)| *id).collect(),
        PuzzleKind::Reaction { .. } => {
            let models: Vec<u32> = ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Added(a) if matches!(a.thing, Thing::Model { .. }))).map(|(id, _)| *id).collect();
            let first = match ed.selected {
                Some(Sel::Piece(id)) if models.contains(&id) => id,
                _ => match models.first() {
                    Some(m) => *m,
                    None => {
                        ed.say("A reaction plays two added disc models' clips: add them first (--level-catalog model says clip S for those with one)".to_string());
                        return;
                    }
                },
            };
            let second = models.iter().copied().find(|m| *m > first).or_else(|| models.iter().copied().find(|m| *m != first)).unwrap_or(first);
            (model, other) = (Some(first), Some(second));
            if let Some(p) = ed.edits.pieces.get(&first) {
                place.at = p.place().at;
            }
        }
        _ => {}
    }
    let id = ed.edits.next_id();
    let name = puzzle_name(&kind);
    let hint = match &kind {
        PuzzleKind::Block { .. } => "Square by a side takes hold of it in play (the Inspector's Settings: model, room)".to_string(),
        PuzzleKind::Plate { .. } => "the hero or a block standing on it turns it on (Settings: model, on, hero or blocks, stays)".to_string(),
        PuzzleKind::Switch { .. } => "the hero's blow flips it (Settings: model, on, stays)".to_string(),
        PuzzleKind::Statue { .. } => "Square beside it turns it 45 degrees (Settings: model, start, step)".to_string(),
        PuzzleKind::Gate { by, .. } if by.is_empty() => "an event's gate ID open opens it, or give it by ID ... in its Settings".to_string(),
        PuzzleKind::Gate { by, .. } => format!("it opens while {} are all on (Settings: slide or swing, seconds, open, by)", by.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", ")),
        PuzzleKind::Reaction { .. } => format!("a blow sets it off: {} hidden, {} played once (Settings: idle, react, speed)", model.unwrap_or(0), other.unwrap_or(0)),
    };
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Puzzle(Puzzle { place, kind, model, other }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("{name} {id} added: {hint}"));
}

/// A puzzle piece's outline (part 53): its box, with an arrow out of a statue's front (the way it faces when it is on)
/// and the way a gate opens; a block's room on the ground round it.
fn puzzle_edges(x: &neopets_sim::level_edit::Puzzle) -> Vec<(Vec3, Vec3)> {
    use neopets_sim::level_edit::{GateWay, PuzzleKind::*};
    let p = &x.place;
    let mut v = area_edges(p, false);
    let [w, h, d] = p.size;
    let pt = |a: f32, b: f32, c: f32| Vec3::from(p.point([a, b, c]));
    let [ax, ay, az] = p.axes().map(Vec3::from);
    let arrow = |from: Vec3, dir: Vec3, side: Vec3| {
        let tip = from + dir * 1.2;
        vec![(from, tip), (tip, tip - dir * 0.35 + side * 0.25), (tip, tip - dir * 0.35 - side * 0.25)]
    };
    match &x.kind {
        Block { room: Some([rw, rd]) } => {
            let c = Vec3::from(p.at);
            let q = [c + Vec3::new(-rw * 0.5, 0.0, -rd * 0.5), c + Vec3::new(rw * 0.5, 0.0, -rd * 0.5), c + Vec3::new(rw * 0.5, 0.0, rd * 0.5), c + Vec3::new(-rw * 0.5, 0.0, rd * 0.5)];
            v.extend((0..4).map(|k| (q[k], q[(k + 1) % 4])));
        }
        Statue { .. } => v.extend(arrow(pt(0.0, h * 0.7, d * 0.5), az, ay)),
        Gate { way, .. } => {
            let from = pt(0.0, h * 0.5, 0.0);
            match way {
                None => v.extend(arrow(from, -ay, ax)),
                Some(GateWay::Slide([a, b, c])) => {
                    let dir = (ax * *a + ay * *b + az * *c).normalize_or_zero();
                    v.extend(arrow(from, dir, if dir.dot(ay).abs() > 0.9 { ax } else { ay }));
                }
                Some(GateWay::Swing(g)) => {
                    let hinge = pt(-w * 0.5, 0.0, 0.0);
                    v.push((hinge, hinge + ay * h));
                    v.extend(arrow(from, az * g.signum(), ax));
                }
            }
        }
        _ => {}
    }
    v
}

/// The level's first puzzle piece of these words' kinds (0 when it has none).
pub(crate) fn first_puzzle(ed: &Editor, words: &[&str]) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Puzzle(x) if words.contains(&x.kind.word()))).map_or(0, |(id, _)| *id)
}

/// The level's first mover's id (0 when it has none).
pub(crate) fn first_mover(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Mover(_))).map_or(0, |(id, _)| *id)
}

/// The level's first added disc model's id (0 when it has none): an animate action's first thing.
pub(crate) fn first_model(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Added(a) if matches!(a.thing, Thing::Model { .. }))).map_or(0, |(id, _)| *id)
}

/// The + menu's Mover (part 45): the picked thing (an added model or scenery, a solid, an effect) made to go up 4
/// and down again over 3 s each way, a second's pause at each end, as a lift; with none of those picked, a new 4 by
/// 0.5 by 4 platform ahead of the camera made to slide 8 along its own x and back over 4 s.
pub(crate) fn new_mover(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    use neopets_sim::level_edit::{Mover, MoverCycle, MoverMotion};
    let picked = match ed.selected {
        Some(Sel::Piece(id)) if matches!(ed.edits.pieces.get(&id), Some(Piece::Added(_) | Piece::Solid(_) | Piece::Effect(_))) => Some(id),
        _ => None,
    };
    let id = ed.edits.next_id();
    let (mover, platform, say) = match picked {
        Some(t) => {
            let at = ed.edits.pieces.get(&t).map_or([0.0; 3], |p| p.place().at);
            let place = Place { at, turn: [0.0; 3], size: [1.0; 3] };
            (Mover { place, motion: MoverMotion::Slide([0.0, 4.0, 0.0]), seconds: 3.0, cycle: MoverCycle::Back, pause: 1.0, smooth: true, things: vec![t], off: false }, None, format!("Mover {id}: {t} goes up 4 and back, a lift (the Inspector's Settings: slide, turn or swing, seconds, loop, once, pause, smooth, things, off)"))
        }
        None => {
            let (at, yaw) = spot_ahead(ed, play, camera, None);
            let at = [at[0], at[1] + 1.0, at[2]];
            let turn = [wrap_degrees(yaw), 0.0, 0.0];
            let solid = Solid { shape: Shape::Box, place: Place { at, turn, size: [4.0, 0.5, 4.0] }, invisible: false };
            let place = Place { at, turn, size: [1.0; 3] };
            (
                Mover { place, motion: MoverMotion::Slide([8.0, 0.0, 0.0]), seconds: 4.0, cycle: MoverCycle::Back, pause: 1.0, smooth: false, things: vec![id + 1], off: false },
                Some(solid),
                format!("Mover {id}: platform {} slides 8 along its x and back; the hero standing on it rides it (the Inspector's Settings: slide, turn or swing, seconds, loop, once, pause, smooth, things, off)", id + 1),
            )
        }
    };
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Mover(mover));
        if let Some(s) = platform {
            e.pieces.insert(id + 1, Piece::Solid(s));
        }
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(say);
}

/// What a mover does, said for the Inspector (part 45; the motions are this build's own).
fn mover_description(id: u32, m: &neopets_sim::level_edit::Mover) -> String {
    use neopets_sim::level_edit::{MoverCycle, MoverMotion};
    let things = if m.things.is_empty() { "nothing yet".to_string() } else { m.things.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ") };
    let motion = match m.motion {
        MoverMotion::Slide([x, y, z]) => format!("slides {x} {y} {z} along its own axes over {} s", m.seconds),
        MoverMotion::Turn(d) => format!("turns {d} degrees about its own up, through its middle, over {} s", m.seconds),
        MoverMotion::Swing(d) => format!("swings {d} degrees each way about its own x, through its middle, there and back in {} s, over and over", m.seconds),
    };
    let cycle = match (m.motion, m.cycle) {
        (MoverMotion::Swing(_), _) => String::new(),
        (_, MoverCycle::Loop) => ", on and on the same way".to_string(),
        (_, MoverCycle::Once) => ", once (a door: a mover ID start opens it, back shuts it)".to_string(),
        (_, MoverCycle::Back) => format!(", then back{}", if m.pause > 0.0 { format!(", resting {} s at each end", m.pause) } else { String::new() }),
    };
    format!(
        "Mover {id}: {things} {motion}{cycle}{}{}. Their floors and walls go with them and the hero standing on one rides it, sideways and round too. An event's mover ID start, stop or back works it; wait waits for it to get to its end.",
        if m.smooth { ", easing in and out" } else { "" },
        if m.off { "; it starts still" } else { "" }
    )
}

/// The level's first minigame's id (0 when it has none).
pub(crate) fn first_game(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Game(_))).map_or(0, |(id, _)| *id)
}

/// A new minigame of kind `word` (part 39) ahead of the camera: a wheel of the 1023 copy, a trial gate (600 s up), a
/// find or targets field naming the nearest added things (items and characters, or models), or a delivery of item 33
/// to the first added character.
pub(crate) fn new_game(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, word: &str) {
    use neopets_sim::level_edit::{Game, GameKind, FIELD_SIZE, TRIAL_SIZE, TRIAL_LIMIT, WHEEL_SIZE};
    let (at, yaw) = spot_ahead(ed, play, camera, None);
    let near = |want: &[&str]| -> Vec<u32> {
        let mut v: Vec<(f32, u32)> = ed
            .edits
            .pieces
            .iter()
            .filter(|(_, p)| want.contains(&neopets_sim::level_edit::piece_word(p)))
            .map(|(&id, p)| ((Vec3::from(p.place().at) - Vec3::from(at)).length(), id))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().take(3).map(|x| x.1).collect()
    };
    let character = ed.edits.pieces.iter().find(|(_, p)| neopets_sim::level_edit::piece_word(p) == "character").map_or(0, |(id, _)| *id);
    let (kind, size, say) = match word {
        "trial" => (GameKind::Trial { limit: TRIAL_LIMIT, down: false, finish: None }, TRIAL_SIZE, "A time trial's gate: walking through it starts the clock, walking through it again stops it (finish POINT: another gate)"),
        "find" => (GameKind::Find { things: near(&["item", "character"]), spots: Vec::new(), limit: None }, FIELD_SIZE, "A find game: its things are the items and characters to find (the Inspector's Settings: things, spots, limit)"),
        "targets" => (GameKind::Targets { things: near(&["model"]), hits: 1, limit: None }, FIELD_SIZE, "Targets: the added models it names fall to the hero's blows (the Inspector's Settings: things, hits, limit)"),
        "delivery" => (GameKind::Delivery { item: 33, count: 1, from: None, to: character }, [1.0; 3], "A delivery: give it from and to characters and the item (the Inspector's Settings)"),
        "shrine" => (
            GameKind::Shrine { need: neopets_sim::level_edit::SHRINE_NEED, hold: neopets_sim::level_edit::SHRINE_HOLD },
            neopets_sim::level_edit::SHRINE_SIZE,
            "The Petpet shrine's Mortog yard: chase the world's Mortogs (the Project's Mortog, character 539 0) into its zone; when 4 hold at once it is won (the Inspector's Settings: need, hold)",
        ),
        _ => (GameKind::Wheel { copy: 1023, model: None }, WHEEL_SIZE, "A prize wheel (the 1023 copy): add the 1023 wheel's model and give the wheel model ID to turn it"),
    };
    let place = Place { at, turn: [yaw, 0.0, 0.0], size };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Game(Game { place, kind, off: false }));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("{} {id}: {say}", word));
}

/// The + menu's Hazard (part 34): a 4 by 3 by 4 area ahead of the camera that takes 2 HP every half second from the
/// hero standing in it (the Inspector's Settings make it poison, burn, kill, drop, cycle or swing).
pub(crate) fn new_hazard(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let place = Place { at, turn: [0.0; 3], size: neopets_sim::level_edit::HAZARD_SIZE };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(
            id,
            Piece::Hazard(neopets_sim::level_edit::Hazard { place, cylinder: false, hurt: 2, knock: 0.0, status: None, end: None, wait: None, cycle: None, swing: None, model: None, off: false }),
        );
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Hazard {id}: 2 HP every half second while the hero stands in it (the Inspector's Settings: hurt, status, kill, deadly, drop, cycle, swing)"));
}

/// What a hazard does, said for the Inspector.
fn hazard_description(id: u32, h: &neopets_sim::level_edit::Hazard) -> String {
    use neopets_sim::level_edit::HazardEnd;
    let mut does = Vec::new();
    if h.hurt > 0 {
        does.push(format!("takes {} HP{}", h.hurt, if h.knock > 0.0 { format!(" and pushes him {}", h.knock) } else { String::new() }));
    }
    if let Some((code, seconds)) = h.status {
        does.push(match seconds {
            0 => format!("ends his {}", neopets_sim::level_edit::status_name(code)),
            -1 => format!("gives him {}", neopets_sim::level_edit::status_name(code)),
            s => format!("gives him {} for {s} s", neopets_sim::level_edit::status_name(code)),
        });
    }
    match h.end {
        Some(HazardEnd::Kill(None)) => does.push("kills him (the game's death)".into()),
        Some(HazardEnd::Kill(Some(p))) => does.push(format!("knocks him down and stands him on point {p} a second later")),
        Some(HazardEnd::Deadly { surface, to }) => does.push(format!(
            "is the game's {} deadly ground: he dies and comes back {} a second and a half later, 5 HP down",
            neopets_sim::level_edit::surface_name(surface),
            to.map_or("at the checkpoint".to_string(), |p| format!("on point {p}"))
        )),
        Some(HazardEnd::Drop(p)) => does.push(format!("drops him from point {p}")),
        None => {}
    }
    let does = if does.is_empty() { "does nothing".to_string() } else { does.join(", ") };
    let when = match (h.end, h.wait) {
        (Some(HazardEnd::Deadly { .. }), _) => String::new(),
        (_, None) => ", once each time he comes in".to_string(),
        (_, Some(w)) if w <= 0.0 => ", every tick he's in it".to_string(),
        (_, Some(w)) => format!(", every {w} s he's in it"),
    };
    let cycle = h.cycle.map_or(String::new(), |[on, off, start]| format!(" It works {on} s of every {}{}.", on + off, if start > 0.0 { format!(", from {start} s in") } else { String::new() }));
    let swing = h.swing.map_or(String::new(), |[deg, s]| format!(" It swings {deg} degrees each way from the middle of its top, there and back in {s} s."));
    let model = h.model.map_or(String::new(), |m| format!(" It carries model {m}, shown while it works."));
    format!(
        "Hazard {id} ({}): where the hero's feet are in it, it {does}{when}.{cycle}{swing}{model}{} Not drawn in play.",
        if h.cylinder { "cylinder" } else { "box" },
        if h.off { " Off until a hazard action." } else { "" }
    )
}

/// The level's first enemy spawner's id (0 when it has none).
pub(crate) fn first_spawner(ed: &Editor) -> u32 {
    ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Spawner(_))).map_or(0, |(id, _)| *id)
}

/// A new enemy spawner ahead of the camera, 10 by 4 by 10 on the floor: one wave of three of the first enemy the
/// Add window lists (the Inspector's Settings change it).
pub(crate) fn new_spawner(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, win: &crate::level_add::AddWindow) {
    let (at, _) = spot_ahead(ed, play, camera, None);
    let Some((region, ordinal)) = win.first_enemy() else {
        ed.say("No enemy to bring: open the Add window's Characters once so its list is read");
        return;
    };
    let place = Place { at, turn: [0.0; 3], size: neopets_sim::level_edit::SPAWN_SIZE };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(
            id,
            Piece::Spawner(neopets_sim::level_edit::Spawner {
                region,
                ordinal,
                place,
                count: neopets_sim::level_edit::SPAWN_COUNT,
                alive: None,
                every: neopets_sim::level_edit::SPAWN_EVERY,
                waves: 1,
                rest: neopets_sim::level_edit::SPAWN_REST,
                off: false,
                fight: Default::default(),
            }),
        );
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Enemy spawner {id} added: walking into its box brings 3 of record {ordinal} of region {region} (the Inspector's Settings: character, count, waves, drops)"));
}

/// How a value of an action or a test is typed: words (anything, kept as typed), a name (a quest value's), a whole
/// number (0 up), a number that may be below 0, or seconds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Typed {
    Words,
    Name,
    Count,
    Signed,
    Seconds,
}

/// An action's first (`second` false) or second value to type, as text and how it's typed; None when it has no such
/// value or it's switched by a click (a flag's set or clear).
pub(crate) fn action_field(a: &EvAction, second: bool) -> Option<(String, Typed)> {
    use Typed::*;
    Some(match (a, second) {
        (EvAction::Text(t), false) => (t.clone(), Words),
        (EvAction::Say { text, .. }, false) => (text.clone(), Words),
        (EvAction::Say { who, .. }, true) => (who.clone(), Words),
        (EvAction::Show(id) | EvAction::Hide(id), false) => (id.to_string(), Count),
        (EvAction::Flag { flag, .. }, false) => (flag.to_string(), Count),
        (EvAction::Set { name, .. } | EvAction::Add { name, .. } | EvAction::Timer { name, .. } | EvAction::Counter { name, .. } | EvAction::Random { name, .. } | EvAction::Best(name), false) => (name.clone(), Name),
        // Part 88: a random value's least and most; a pick's list.
        (EvAction::Random { lo, hi, .. }, true) => (format!("{lo} {hi}"), Words),
        (EvAction::Pick(id), false) => (id.to_string(), Count),
        (EvAction::Timer { seconds, repeat, .. }, true) => (seconds.map_or("off".to_string(), |s| format!("{s}{}", if *repeat { " repeat" } else { "" })), Words),
        (EvAction::Counter { label, of, shown, .. }, true) => (
            label.as_ref().map_or("off".to_string(), |l| format!("{l}{}{}", of.map_or(String::new(), |n| format!(" of {n}")), if *shown == neopets_sim::level_edit::Shown::List { String::new() } else { format!(" {}", shown.word()) })),
            Words,
        ),
        (EvAction::Anim { anim, looped, wait, .. }, true) => (format!("{}{}{}", anim.word(), if *looped { " loop" } else { "" }, if *wait { " wait" } else { "" }), Words),
        (EvAction::Camera { look, at, .. }, true) => (look_words(*look, *at), Words),
        (EvAction::Fade { .. } | EvAction::Letterbox { .. } | EvAction::Shake { .. } | EvAction::Track { .. }, false) => (rest_words(a), Words),
        (EvAction::Hurt { .. } | EvAction::HealBy(_) | EvAction::Status { .. } | EvAction::Control(_) | EvAction::Checkpoint(_) | EvAction::Drop(_), false) => (rest_words(a), Words),
        (EvAction::Switch { .. } | EvAction::Swap(_) | EvAction::Equip { .. } | EvAction::Charge { .. }, false) => (rest_words(a), Words),
        (EvAction::Hazard { id, .. } | EvAction::Effect { id, .. } | EvAction::Game { id, .. } | EvAction::Mode { id, .. } | EvAction::Finish { id, .. }, false) => (id.to_string(), Count),
        // Part 89: the piece copied, then the spawn's words (where, how long, its list, its mover); a despawn's copy, piece
        // or all.
        (EvAction::SpawnCopy(x), false) => (x.id.to_string(), Count),
        (EvAction::SpawnCopy(x), true) => (neopets_sim::level_edit::spawn_copy_words(x).trim().to_string(), Words),
        (EvAction::Despawn(t), false) => (t.map_or("all".to_string(), |t| t.to_string()), Words),
        // Part 45: a mover's id, then start, stop or back and wait; an animate's thing, then what it does.
        (EvAction::Mover { id, .. }, false) => (id.to_string(), Count),
        // Part 53: a puzzle piece's id, then the rest of its words.
        (EvAction::Block { id, .. } | EvAction::Gate { id, .. } | EvAction::Flip { id, .. } | EvAction::Turn { id, .. } | EvAction::React { id, .. }, false) => (id.to_string(), Count),
        (EvAction::Block { .. } | EvAction::Gate { .. } | EvAction::Flip { .. } | EvAction::Turn { .. } | EvAction::React { .. }, true) => (rest_words(a).split_once(' ').map_or(String::new(), |(_, r)| r.to_string()), Words),
        (EvAction::Mover { .. }, true) => (rest_words(a).split_once(' ').map_or(String::new(), |(_, r)| r.to_string()), Words),
        (EvAction::Animate { id, object, .. }, false) => (if *object { format!("object {id}") } else { id.to_string() }, Words),
        (EvAction::Animate { how, wait, .. }, true) => (format!("{}{}", neopets_sim::level_edit::anim_do_text(how), if *wait { " wait" } else { "" }), Words),
        (EvAction::Clock(_), false) => (rest_words(a), Words),
        (EvAction::Map { .. }, false) => (rest_words(a), Words),
        // Part 50: the bar's character and name (or off); a message's words, then its seconds; a prompt's words, then
        // its button and seconds.
        (EvAction::Bar { .. }, false) => (rest_words(a), Words),
        (EvAction::Message { text, .. }, false) => (text.clone().unwrap_or_default(), Words),
        (EvAction::Message { seconds, .. }, true) => (seconds.to_string(), Seconds),
        (EvAction::Prompt { text, .. }, false) => (text.clone().unwrap_or_default(), Words),
        (EvAction::Prompt { button, seconds, .. }, true) => (
            format!("{}{}", neopets_sim::level_edit::PROMPT_BUTTONS.get(*button as usize).copied().unwrap_or("l1"), seconds.map_or(String::new(), |s| format!(" {s}"))),
            Words,
        ),
        (EvAction::If(_), false) => (rest_words(a), Words),
        (EvAction::Repeat(n), false) => (n.to_string(), Count),
        (EvAction::Set { n, .. } | EvAction::Add { n, .. }, true) => (n.to_string(), Signed),
        (EvAction::Give { item, .. } | EvAction::Take { item, .. }, false) => (item.to_string(), Count),
        (EvAction::Give { n, .. } | EvAction::Take { n, .. }, true) => (n.to_string(), Count),
        (EvAction::Money(n), false) => (n.to_string(), Signed),
        (EvAction::Quest { text, .. }, false) => (text.clone(), Words),
        (EvAction::Quest { name, .. }, true) => (name.clone(), Words),
        (EvAction::Done(name), false) => (name.clone(), Words),
        (EvAction::Step { to, .. }, false) => (to.map_or("next".to_string(), |n| n.to_string()), Words),
        (EvAction::Step { name, .. }, true) => (name.clone(), Words),
        (EvAction::Wait(t), false) => (t.to_string(), Seconds),
        (EvAction::Warp { pack, .. } | EvAction::Go { pack, .. } | EvAction::Exit { pack, .. }, false) => (pack.to_string(), Count),
        (EvAction::Warp { entry: v, .. } | EvAction::Go { point: v, .. } | EvAction::Exit { point: v, .. }, true) => (v.to_string(), Count),
        (EvAction::Line { pack, .. }, false) => (pack.to_string(), Count),
        (EvAction::Line { n, .. }, true) => (n.to_string(), Count),
        (EvAction::LandDoor { door }, false) => (door.to_string(), Count),
        (EvAction::Camera { id, .. } | EvAction::Glide { id, .. }, false) => (id.to_string(), Count),
        (EvAction::Glide { seconds, .. }, true) => (seconds.to_string(), Seconds),
        (EvAction::Movie(n), false) => (n.to_string(), Count),
        (EvAction::Fight(id), false) => (id.to_string(), Count),
        (EvAction::Walk { who, .. } | EvAction::Face { who, .. } | EvAction::Anim { who, .. }, false) => (who.map_or("hero".into(), |id| id.to_string()), Words),
        (EvAction::Face { at, .. }, true) => (at.map_or("hero".into(), |id| id.to_string()), Words),
        (EvAction::Place { id, .. }, false) => (id.to_string(), Count),
        (EvAction::Home { who, .. }, false) => (who.to_string(), Count),
        (EvAction::Walk { point, .. } | EvAction::Place { point, .. }, true) => (point.to_string(), Count),
        (EvAction::Sound { cue, .. }, false) => (cue.to_string(), Count),
        (EvAction::Sound { at, bank, .. }, true) => (format!("{}{}", at.map_or(String::new(), |p| p.to_string()), bank.map_or(String::new(), |b| format!(" bank {b}"))).trim().to_string(), Words),
        // Part 41: a loop's sound (its cue, point and bank, as on a level's line), the music, a stinger.
        (EvAction::Loop { .. }, false) => (rest_words(a).trim_end_matches(" loop").trim_end_matches(" stop").to_string(), Words),
        (EvAction::Music(_), false) => (rest_words(a), Words),
        (EvAction::Sting(n), false) => (n.to_string(), Count),
        (EvAction::Haze(h), false) => (neopets_sim::level_edit::haze_text(h).trim_start_matches("haze ").to_string(), Words),
        (EvAction::Move { id, .. }, false) => (id.to_string(), Count),
        (EvAction::Ride { path, .. }, false) => (path.to_string(), Count),
        (EvAction::Break(id), false) => (id.to_string(), Count),
        (EvAction::Spawn { id, .. } | EvAction::Shop { id, .. }, false) => (id.to_string(), Count),
        (EvAction::Ride { seconds, up, look, at, .. }, true) => (format!("{seconds} up {up}{}", if *look { format!(" {}", look_words(true, *at)) } else { String::new() }), Words),
        (EvAction::Move { point, seconds, wait, .. }, true) => (format!("{point} {seconds}{}", if *wait { " wait" } else { "" }), Words),
        _ => return None,
    })
}

/// A typed text read as a value of its kind; the error says what's wanted.
fn read_typed(text: &str, how: Typed) -> Result<String, &'static str> {
    let t = text.trim();
    let ok = match how {
        Typed::Words => return Ok(text.to_string()),
        Typed::Name => neopets_sim::level_edit::value_name_ok(t),
        Typed::Count => t.parse::<u32>().is_ok(),
        Typed::Signed => t.parse::<i32>().is_ok(),
        Typed::Seconds => t.parse::<f32>().is_ok_and(|v| (0.0..=600.0).contains(&v)),
    };
    if ok {
        Ok(t.to_string())
    } else {
        Err(match how {
            Typed::Name => "A value's name is letters, digits and _ (not first a digit)",
            Typed::Count => "That isn't a whole number",
            Typed::Signed => "That isn't a whole number (it may start with -)",
            _ => "Seconds are a number from 0 to 600",
        })
    }
}

/// An action's value set from typed text (`action_field`'s value); the error says what's wanted.
pub(crate) fn set_action_field(a: &mut EvAction, second: bool, text: &str) -> Result<(), &'static str> {
    let Some((_, how)) = action_field(a, second) else { return Ok(()) };
    let v = read_typed(text, how)?;
    let n = || v.parse::<u32>().unwrap_or(0);
    let i = || v.parse::<i32>().unwrap_or(0);
    match (a, second) {
        (EvAction::Text(t) | EvAction::Say { text: t, .. } | EvAction::Quest { text: t, .. }, false) => *t = v,
        (EvAction::Say { who: t, .. } | EvAction::Quest { name: t, .. } | EvAction::Step { name: t, .. }, true) | (EvAction::Done(t), false) => *t = v,
        // Part 49: a step's number, or next.
        (EvAction::Step { to, .. }, false) => {
            *to = match v.trim() {
                "next" | "" => None,
                t => Some(t.parse::<u32>().ok().filter(|n| (1..=neopets_sim::level_edit::QUEST_STEPS + 1).contains(n)).ok_or("A step's number (1 to 99; one past the last finishes the quest), or next")?),
            }
        }
        (EvAction::Show(id) | EvAction::Hide(id), false) => *id = n(),
        (EvAction::Flag { flag, .. }, false) => *flag = n(),
        (EvAction::Set { name, .. } | EvAction::Add { name, .. } | EvAction::Timer { name, .. } | EvAction::Counter { name, .. } | EvAction::Random { name, .. } | EvAction::Best(name), false) => *name = v,
        // Part 88: the least, then the most; the list's id.
        (EvAction::Random { lo, hi, .. }, true) => {
            let w: Vec<i32> = v.split_whitespace().filter_map(|t| t.parse().ok()).collect();
            match w[..] {
                [a, b] if a <= b => (*lo, *hi) = (a, b),
                _ => return Err("The least, then the most: 1 6"),
            }
        }
        (EvAction::Pick(id), false) => *id = v.parse().unwrap_or(0),
        // The seconds and `repeat`, or off.
        (EvAction::Timer { seconds, repeat, .. }, true) => {
            let w: Vec<&str> = v.split_whitespace().collect();
            if w.first().is_none_or(|t| t.eq_ignore_ascii_case("off")) {
                *seconds = None;
                *repeat = false;
            } else {
                let s = w[0].parse::<f32>().ok().filter(|s| (0.1..=36_000.0).contains(s)).ok_or("Seconds (0.1 to 36000), then repeat if wanted, or off")?;
                *seconds = Some(s);
                *repeat = w.contains(&"repeat");
            }
        }
        // The label, then `of N` if wanted, or off.
        (EvAction::Counter { label, of, shown, .. }, true) => {
            let mut t = v.trim();
            // Part 88: score or lives last: the HUD's instead of the quest list's line.
            *shown = neopets_sim::level_edit::Shown::List;
            for (w, s) in [(" score", neopets_sim::level_edit::Shown::Score), (" lives", neopets_sim::level_edit::Shown::Lives)] {
                if let Some(r) = t.strip_suffix(w) {
                    (t, *shown) = (r.trim_end(), s);
                }
            }
            if t.is_empty() || t.eq_ignore_ascii_case("off") {
                *label = None;
                *of = None;
            } else {
                let w: Vec<&str> = t.split_whitespace().collect();
                let n = w.len();
                match (n >= 3 && w[n - 2] == "of").then(|| w[n - 1].parse::<i32>().ok()).flatten() {
                    Some(k) => {
                        *label = Some(w[..n - 2].join(" "));
                        *of = Some(k);
                    }
                    None => {
                        *label = Some(t.to_string());
                        *of = None;
                    }
                }
            }
        }
        // The animation's number, its name or stop, then loop and wait if wanted.
        (EvAction::Anim { anim, looped, wait, .. }, true) => {
            use neopets_sim::level_edit::Clip;
            let w: Vec<&str> = v.split_whitespace().collect();
            let bad = "An animation's number (below 1000) or name, or stop, then loop and wait if wanted";
            *anim = match w.first() {
                Some(t) if t.eq_ignore_ascii_case("stop") => Clip::Stop,
                Some(t) if t.parse::<u32>().is_ok() => Clip::Number(t.parse::<u32>().ok().filter(|a| *a < 1000).ok_or(bad)?),
                Some(t) if neopets_sim::level_edit::anim_name_ok(t) => Clip::Named(t.to_string()),
                _ => return Err(bad),
            };
            *looped = w.contains(&"loop");
            *wait = w.contains(&"wait");
        }
        (EvAction::Set { n: x, .. } | EvAction::Add { n: x, .. }, true) => *x = i(),
        (EvAction::Give { item, .. } | EvAction::Take { item, .. }, false) => *item = n(),
        (EvAction::Give { n: x, .. } | EvAction::Take { n: x, .. }, true) => *x = n(),
        (EvAction::Money(x), false) => *x = i(),
        (EvAction::Wait(t), false) => *t = v.parse().unwrap_or(1.0),
        (EvAction::Warp { pack, .. } | EvAction::Go { pack, .. } | EvAction::Exit { pack, .. }, false) => *pack = n(),
        (EvAction::Warp { entry: x, .. } | EvAction::Go { point: x, .. } | EvAction::Exit { point: x, .. }, true) => *x = n(),
        (EvAction::Line { pack, .. }, false) => *pack = n(),
        (EvAction::Line { n: x, .. }, true) => *x = n(),
        (EvAction::LandDoor { door }, false) => *door = n(),
        (EvAction::Camera { id, .. } | EvAction::Glide { id, .. }, false) => *id = n(),
        (EvAction::Glide { seconds, .. }, true) => *seconds = v.parse::<f32>().unwrap_or(2.0).max(0.1),
        (EvAction::Movie(x), false) => *x = n().min(neopets_sim::level_edit::MOVIES - 1),
        (EvAction::Fight(x), false) => *x = n(),
        // A character's id, or hero.
        (EvAction::Walk { who: w, .. } | EvAction::Face { who: w, .. } | EvAction::Anim { who: w, .. }, false) | (EvAction::Face { at: w, .. }, true) => {
            *w = if v.trim().eq_ignore_ascii_case("hero") {
                None
            } else {
                Some(v.trim().parse::<u32>().map_err(|_| "A character's id, or hero")?)
            }
        }
        (EvAction::Place { id, .. }, false) => *id = n(),
        (EvAction::Home { who, .. }, false) => *who = n(),
        (EvAction::Walk { point: x, .. } | EvAction::Place { point: x, .. }, true) => *x = n(),
        (EvAction::Sound { cue, .. }, false) => *cue = n(),
        // A point's id and a bank (part 41), or nothing (heard everywhere, from the main bank).
        (EvAction::Sound { cue, at, bank }, true) => match neopets_sim::level_edit::action_from_text(&format!("sound {cue} {v}")) {
            Ok(EvAction::Sound { at: p, bank: b, .. }) => (*at, *bank) = (p, b),
            _ => return Err("A point's id and bank B (347 to 490) if wanted, or nothing to be heard everywhere"),
        },
        // Part 41: a loop's cue, point and bank; the music's key, off or back; a stinger (0 to 18).
        (EvAction::Loop { cue, at, bank, on }, false) => match neopets_sim::level_edit::action_from_text(&format!("sound {v} {}", if *on { "loop" } else { "stop" })) {
            Ok(EvAction::Loop { cue: c, at: p, bank: b, .. }) => (*cue, *at, *bank) = (c, p, b),
            _ => return Err("The sound's cue, then a point's id and bank B (347 to 490) if wanted"),
        },
        (EvAction::Music(t), false) => match neopets_sim::level_edit::action_from_text(&format!("music {v}")) {
            Ok(EvAction::Music(m)) => *t = m,
            _ => return Err("A disc world's music key (--level-catalog music), off, or back (the level's own again)"),
        },
        (EvAction::Sting(x), false) => *x = n().min(neopets_sim::level_edit::STINGS - 1),
        (EvAction::Haze(h), false) => *h = neopets_sim::level_edit::haze_from_text(&v).map_err(|_| "off, a disc world, or red green blue (0 to 255) and strength (0 to 1)")?,
        (EvAction::Move { id, .. }, false) => *id = n(),
        (EvAction::Ride { path, .. }, false) => *path = n(),
        (EvAction::Break(id), false) => *id = n(),
        (EvAction::Spawn { id, .. } | EvAction::Shop { id, .. }, false) => *id = n(),
        // The seconds, then `up H` and `look` if wanted.
        (EvAction::Ride { seconds, up, look, at, .. }, true) => {
            let w: Vec<&str> = v.split_whitespace().collect();
            let bad = "Seconds (0.1 to 600), then up H and look if wanted: 4 up 3 look";
            *seconds = w.first().and_then(|t| t.parse::<f32>().ok()).filter(|s| (0.1..=600.0).contains(s)).ok_or(bad)?;
            *up = match w.iter().position(|t| *t == "up") {
                Some(k) => w.get(k + 1).and_then(|t| t.parse::<f32>().ok()).filter(|h| h.is_finite()).ok_or(bad)?,
                None => neopets_sim::level_edit::RIDE_UP,
            };
            (*look, *at) = read_look_words(&w)?;
        }
        // Nothing (a fixed shot), look (at the hero) or look ID (at an added thing).
        (EvAction::Camera { look, at, .. }, true) => {
            let w: Vec<&str> = v.split_whitespace().collect();
            (*look, *at) = read_look_words(&w)?;
        }
        // The new kinds (part 31): their words read as on a level's line.
        (EvAction::Hazard { id, .. } | EvAction::Effect { id, .. } | EvAction::Game { id, .. } | EvAction::Mode { id, .. } | EvAction::Finish { id, .. }, false) => *id = n(),
        // Part 89: the piece copied; the spawn's words, read as on a level's line; a despawn's copy, piece or all.
        (EvAction::SpawnCopy(x), false) => x.id = n(),
        (x @ EvAction::SpawnCopy(_), true) => {
            const HOW: &str = "at X Y Z, at PIECE or at hero; for SECONDS; as LIST; fall, bounce, chase, flee or follow WAY; speed SPEED: for 5 fall";
            let id = if let EvAction::SpawnCopy(c) = x { c.id } else { 0 };
            match neopets_sim::level_edit::action_from_text(&format!("spawn {id} {v}")) {
                Ok(c @ EvAction::SpawnCopy(_)) => *x = c,
                _ => return Err(HOW),
            }
        }
        (EvAction::Despawn(t), false) => {
            *t = match v.trim() {
                "all" => None,
                w => Some(w.parse().map_err(|_| "A thing spawned, a piece whose copies go, or all")?),
            }
        }
        // Part 45: their words read as on a level's line.
        (EvAction::Mover { id, .. }, false) => *id = n(),
        // Part 53: their words read as on a level's line.
        (EvAction::Block { id, .. } | EvAction::Gate { id, .. } | EvAction::Flip { id, .. } | EvAction::Turn { id, .. } | EvAction::React { id, .. }, false) => *id = n(),
        (x @ (EvAction::Block { .. } | EvAction::Gate { .. } | EvAction::Flip { .. } | EvAction::Turn { .. } | EvAction::React { .. }), true) => {
            let t = neopets_sim::level_edit::action_text(x);
            let mut w = t.split(' ');
            let (word, id) = (w.next().unwrap_or("").to_string(), w.next().unwrap_or("0").to_string());
            *x = neopets_sim::level_edit::action_from_text(&format!("{word} {id} {v}")).map_err(|_| match word.as_str() {
                "block" => "home, to POINT, off or on",
                "gate" => "open, shut or toggle, then wait if wanted: open wait",
                "flip" => "on, off or toggle",
                "turn" => "nothing (its step), by DEGREES or to DEGREES, then wait if wanted: by 90 wait",
                _ => "wait, or nothing",
            })?;
        }
        (x @ EvAction::Mover { .. }, true) => {
            let id = if let EvAction::Mover { id, .. } = x { *id } else { 0 };
            *x = neopets_sim::level_edit::action_from_text(&format!("mover {id} {v}")).map_err(|_| "start, stop or back, then wait if wanted: back wait")?;
        }
        (EvAction::Animate { id, object, .. }, false) => {
            let w: Vec<&str> = v.split_whitespace().collect();
            let (o, rest) = match w.as_slice() {
                ["object", rest @ ..] => (true, rest),
                rest => (false, rest),
            };
            let [n] = rest else { return Err("An added model's id, or object N (the level's own placed object): 4, object 12") };
            *id = n.parse().map_err(|_| "An added model's id, or object N (the level's own placed object): 4, object 12")?;
            *object = o;
        }
        (x @ EvAction::Animate { .. }, true) => {
            let (id, object) = if let EvAction::Animate { id, object, .. } = x { (*id, *object) } else { (0, false) };
            *x = neopets_sim::level_edit::action_from_text(&format!("animate {}{id} {v}", if object { "object " } else { "" }))
                .map_err(|_| "play [SPEED], loop [SPEED], time SECONDS, stop, first or last; wait after play: play 2 wait")?;
        }
        (x @ EvAction::Clock(_), false) => {
            *x = neopets_sim::level_edit::action_from_text(&format!("clock {v}")).map_err(|_| "up [SECONDS], down SECONDS, stop, go, colour R G B or off: up 600")?;
        }
        // Part 50: as on a level's line; empty words take a message or a prompt off.
        (x @ EvAction::Bar { .. }, false) => {
            *x = neopets_sim::level_edit::action_from_text(&format!("bar {v}")).map_err(|_| "An added character's id, then its name in quotes if wanted (4 \"Big Gelert\"), or off")?;
        }
        (EvAction::Message { text, .. }, false) => *text = (!v.trim().is_empty()).then(|| v.clone()),
        (EvAction::Prompt { text, .. }, false) => {
            if v.chars().count() > neopets_sim::level_edit::PROMPT_WORDS_MOST {
                return Err("A prompt's words are at most 40 letters");
            }
            *text = (!v.trim().is_empty()).then(|| v.clone());
        }
        (EvAction::Message { seconds, .. }, true) => {
            let s = v.trim().parse::<f32>().unwrap_or(0.0);
            let (lo, hi) = neopets_sim::level_edit::MESSAGE_SECONDS_RANGE;
            if !(lo..=hi).contains(&s) {
                return Err("Seconds it shows, 0.5 to 60");
            }
            *seconds = s;
        }
        (x @ EvAction::Prompt { .. }, true) => {
            let words = if let EvAction::Prompt { text, .. } = x { text.clone() } else { None };
            let mut w = v.split_whitespace();
            let button = w.next().and_then(|b| neopets_sim::level_edit::PROMPT_BUTTONS.iter().position(|p| p.eq_ignore_ascii_case(b))).ok_or("l1, l2, r1, r2, square or cross, then seconds if wanted: l1 10")?;
            let seconds = match w.next() {
                Some(s) => Some(s.parse::<f32>().ok().filter(|s| (neopets_sim::level_edit::PROMPT_SECONDS_RANGE.0..=neopets_sim::level_edit::PROMPT_SECONDS_RANGE.1).contains(s)).ok_or("Seconds 0.1 to 600 after the button (left out: until taken off)")?),
                None => None,
            };
            *x = EvAction::Prompt { button: button as u8, text: words, seconds };
        }
        // Part 48: a dig site's id, or a world then its id.
        (x @ EvAction::Map { .. }, false) => {
            *x = neopets_sim::level_edit::action_from_text(&format!("map {v}")).map_err(|_| "A dig site's id here, or a world then its id: 5, or 91001 5")?;
        }
        // Part 35: an if's tests as on a level's line; a repeat's times.
        (x @ EvAction::If(_), false) => {
            *x = neopets_sim::level_edit::action_from_text(&format!("if {v}")).map_err(|_| "Tests joined by and, as on a level's line: value count >= 3 and hp hero < 5")?;
        }
        (EvAction::Repeat(times), false) => {
            *times = n();
            if !(1..=neopets_sim::level_edit::REPEAT_MOST).contains(times) {
                *times = (*times).clamp(1, neopets_sim::level_edit::REPEAT_MOST);
                return Err("A repeat runs 1 to 100 times");
            }
        }
        // Part 34's: their words read as on a level's line, the kind kept.
        (x @ (EvAction::Hurt { .. } | EvAction::HealBy(_) | EvAction::Status { .. } | EvAction::Control(_) | EvAction::Checkpoint(_) | EvAction::Drop(_)), false) => {
            let (word, bad) = match x {
                EvAction::Hurt { .. } => ("hurt", "HP (1 to 9999), then knock K and from ID if wanted: 2 knock 1 from 5"),
                EvAction::HealBy(_) => ("heal", "HP to give back (1 to 9999)"),
                EvAction::Status { .. } => ("status", "stun, curse, poison, slow, strength, speed, fire, nocurse, nopoison, noslow, regen or magic, then seconds if wanted (0 ends it)"),
                EvAction::Control(_) => ("control", "on or off"),
                EvAction::Checkpoint(_) => ("checkpoint", "A point's id"),
                _ => ("drop", "A point's id"),
            };
            let new = neopets_sim::level_edit::action_from_text(&format!("{word} {v}")).map_err(|_| bad)?;
            if std::mem::discriminant(&new) != std::mem::discriminant(x) {
                return Err(bad);
            }
            *x = new;
        }
        // Part 47's: as on a level's line, the kind kept.
        (x @ (EvAction::Switch { .. } | EvAction::Swap(_) | EvAction::Equip { .. } | EvAction::Charge { .. }), false) => {
            let (word, bad) = match x {
                EvAction::Switch { .. } => ("switch", "tor or roberta, then effects (its sound and sparkles) and fade (white) if wanted: roberta effects"),
                EvAction::Swap(_) => ("swap", "tor (Tor only), roberta (Roberta only), free (either) or locked (neither)"),
                EvAction::Equip { .. } => ("equip", "A Mote (160 to 173) or none, then armour, shield or weapon (weapon if left out), and tor or roberta if not the hero played: 165 shield"),
                _ => ("charge", "A Mote (160 to 173) or armour, shield or weapon (its Mote), then the charge to add (below 0 uses it): weapon 50"),
            };
            let new = neopets_sim::level_edit::action_from_text(&format!("{word} {v}")).map_err(|_| bad)?;
            if std::mem::discriminant(&new) != std::mem::discriminant(x) {
                return Err(bad);
            }
            *x = new;
        }
        (x @ (EvAction::Fade { .. } | EvAction::Letterbox { .. } | EvAction::Shake { .. } | EvAction::Track { .. }), false) => {
            let (word, bad) = match x {
                EvAction::Fade { .. } => ("fade", "out or in, then seconds (0 to 60), a colour (white, black or rgb R G B) and wait if wanted: out 1 white wait"),
                EvAction::Letterbox { .. } => ("letterbox", "on or off, then seconds (0 to 60) and wait if wanted: on 0.5 wait"),
                EvAction::Shake { .. } => ("shake", "Seconds (0.1 to 30), then a strength (0.1 to 10) if wanted: 1.5 2"),
                _ => ("track", "Cameras with the seconds between them, then look (or look ID) if wanted: 1 2 2 1.5 3"),
            };
            *x = neopets_sim::level_edit::action_from_text(&format!("{word} {v}")).map_err(|_| bad)?;
        }
        // The point, then the seconds and wait if wanted.
        (EvAction::Move { point, seconds, wait, .. }, true) => {
            let w: Vec<&str> = v.split_whitespace().collect();
            let bad = "A point, then seconds (0 to 600) and wait if wanted: 2 1.5 wait";
            *point = w.first().and_then(|t| t.parse().ok()).ok_or(bad)?;
            *seconds = match w.get(1) {
                Some(t) if *t != "wait" => t.parse::<f32>().ok().filter(|s| (0.0..=600.0).contains(s)).ok_or(bad)?,
                _ => 1.0,
            };
            *wait = w.len() > 1 && w.last() == Some(&"wait");
        }
        _ => {}
    }
    Ok(())
}

/// What a test checks, in the order the Inspector's button steps through them.
pub(crate) const TEST_KINDS: [&str; 26] = ["Flag", "Value", "Item", "NP", "Quest", "Alive", "HP", "Life", "Near", "Hero", "Odds", "Time", "Movie", "Clock", "Score", "Mote", "Dig", "Step", "Switch", "Gate", "Facing", "Petpet", "Players", "Best", "Spawned", "Hits"];

pub(crate) fn test_kind(t: &Test) -> usize {
    match t {
        Test::Flag { .. } => 0,
        Test::Value { .. } => 1,
        Test::Item { .. } => 2,
        Test::Money { .. } => 3,
        Test::Quest { .. } => 4,
        Test::Alive { .. } => 5,
        Test::Hp { .. } => 6,
        Test::HeroHp { .. } => 7,
        Test::Near { .. } => 8,
        Test::Hero(_) => 9,
        Test::Chance(_) => 10,
        Test::Time { .. } => 11,
        Test::Movie { .. } => 12,
        Test::Clock { .. } => 13,
        Test::Score { .. } => 14,
        Test::Mote { .. } => 15,
        Test::Dig { .. } => 16,
        Test::Step { .. } => 17,
        Test::Switch { .. } => 18,
        Test::Gate { .. } => 19,
        Test::Facing { .. } => 20,
        Test::Petpet(_) => 21,
        Test::Players { .. } => 22,
        Test::Best { .. } => 23,
        Test::Spawned { .. } => 24,
        Test::Hits { .. } => 25,
    }
}

/// A new test of kind `k` (`TEST_KINDS`): the editor's flag set, the value "count" at least 1, at least one of item
/// 1, at least 10 Neopoints, or the level's last quest under way.
pub(crate) fn new_test(ed: &Editor, k: usize) -> Test {
    match k % TEST_KINDS.len() {
        0 => Test::Flag { flag: USER_FLAG, on: true },
        1 => Test::Value { name: "count".into(), op: Op::Ge, n: 1 },
        2 => Test::Item { id: 1, op: Op::Ge, n: 1 },
        3 => Test::Money { op: Op::Ge, n: 10 },
        // None of the level's first spawner's enemies standing; the first added character's health above 0.
        5 => Test::Alive { id: first_spawner(ed), op: Op::Eq, n: 0 },
        6 => Test::Hp {
            id: ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Added(a) if matches!(a.thing, neopets_sim::level_edit::Thing::Character { .. }))).map_or(0, |(id, _)| *id),
            op: Op::Gt,
            n: 0,
        },
        // Part 35: the hero below 10 HP, within 3 of the level's first point, Tor, an even chance, half a minute in,
        // movie 0 seen.
        7 => Test::HeroHp { op: Op::Lt, n: 10 },
        8 => Test::Near { id: ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Point(_))).map_or(0, |(id, _)| *id), r: 3.0 },
        9 => Test::Hero(0),
        10 => Test::Chance(50),
        11 => Test::Time { op: Op::Ge, s: 30 },
        12 => Test::Movie { n: 0, seen: true },
        // Part 39: half a minute on the clock; the first game's score at least 1.
        13 => Test::Clock { op: Op::Ge, s: 30 },
        14 => Test::Score { id: first_game(ed), op: Op::Ge, n: 1 },
        // Part 47: a Fire Mote in the weapon word.
        15 => Test::Mote { word: 2, element: 1 },
        // Part 48: the level's first dig site dug.
        16 => Test::Dig { id: first_dig(ed), is: neopets_sim::level_edit::DigIs::Dug },
        // Part 49: the level's last quest on its second step or later.
        17 => Test::Step { name: last_quest(ed), op: Op::Ge, n: 2 },
        // Part 53: the level's first plate, hit switch or statue on; its first gate open; its first statue facing as placed.
        18 => Test::Switch { id: first_puzzle(ed, &["plate", "hitswitch", "statue"]), on: true },
        19 => Test::Gate { id: first_puzzle(ed, &["gate"]), open: true },
        20 => Test::Facing { id: first_puzzle(ed, &["statue"]), degrees: 0 },
        // Part 54: the hero has any petpet.
        21 => Test::Petpet(Some(neopets_sim::level_edit::PET_ANY)),
        // Part 57: two players or more.
        22 => Test::Players { op: Op::Ge, n: 2 },
        // Part 88: the score beaten its best.
        23 => Test::Best { name: "score".into(), than: None },
        // Part 89: none of the things spawned standing.
        24 => Test::Spawned { id: None, op: Op::Eq, n: 0 },
        // Part 90: the first added thing (or the first a spawn copies) hit once or more.
        25 => Test::Hits { id: first_spawned(ed), op: Op::Ge, n: 1 },
        _ => {
            // On an event that starts the quest itself (a quest giver's talk) the test wants it not started yet.
            let name = last_quest(ed);
            let gives = picked_event(ed).is_some_and(|(_, e)| e.actions.iter().any(|a| matches!(a, EvAction::Quest { name: n, .. } if *n == name)));
            Test::Quest { is: if gives { QuestIs::New } else { QuestIs::Active }, name }
        }
    }
}

/// A test's first or second value to type (as `action_field`); a flag's set-or-clear, a quest's state and the
/// comparisons are switched by clicks.
pub(crate) fn test_field(t: &Test, second: bool) -> Option<(String, Typed)> {
    use Typed::*;
    Some(match (t, second) {
        (Test::Flag { flag, .. }, false) => (flag.to_string(), Count),
        (Test::Value { name, .. }, false) => (name.clone(), Name),
        (Test::Item { id, .. }, false) => (id.to_string(), Count),
        (Test::Value { n, .. } | Test::Item { n, .. } | Test::Money { n, .. } | Test::Alive { n, .. } | Test::Hp { n, .. } | Test::HeroHp { n, .. } | Test::Time { s: n, .. } | Test::Clock { s: n, .. } | Test::Score { n, .. } | Test::Players { n, .. } | Test::Step { n, .. }, true) => (n.to_string(), Signed),
        (Test::Quest { name, .. } | Test::Step { name, .. }, false) => (name.clone(), Words),
        (Test::Alive { id, .. } | Test::Hp { id, .. } | Test::Near { id, .. } | Test::Movie { n: id, .. } | Test::Score { id, .. } | Test::Dig { id, .. }, false) => (id.to_string(), Count),
        (Test::Near { r, .. }, true) => (r.to_string(), Words),
        (Test::Chance(n), true) => (n.to_string(), Count),
        // Part 47: the word by name; the element is switched by clicks.
        (Test::Mote { word, .. }, false) => (neopets_sim::level_edit::MOTE_WORDS[(*word as usize).min(2)].to_string(), Words),
        // Part 53.
        (Test::Switch { id, .. } | Test::Gate { id, .. } | Test::Facing { id, .. }, false) => (id.to_string(), Count),
        (Test::Facing { degrees, .. }, true) => (degrees.to_string(), Signed),
        // Part 88: the value's name, then the number its best is held against (none for beaten).
        (Test::Best { name, .. }, false) => (name.clone(), Name),
        (Test::Best { than: Some((_, n)), .. }, true) => (n.to_string(), Signed),
        // Part 89: the piece whose copies are counted (or all), then the number.
        (Test::Spawned { id, .. }, false) => (id.map_or("all".to_string(), |t| t.to_string()), Words),
        (Test::Spawned { n, .. }, true) => (n.to_string(), Signed),
        // Part 90: the piece whose hits are counted, then the number.
        (Test::Hits { id, .. }, false) => (id.to_string(), Count),
        (Test::Hits { n, .. }, true) => (n.to_string(), Signed),
        _ => return None,
    })
}

pub(crate) fn set_test_field(t: &mut Test, second: bool, text: &str) -> Result<(), &'static str> {
    let Some((_, how)) = test_field(t, second) else { return Ok(()) };
    let v = read_typed(text, how)?;
    match (t, second) {
        (Test::Flag { flag, .. }, false) => *flag = v.parse().unwrap_or(0),
        (Test::Value { name, .. } | Test::Quest { name, .. } | Test::Step { name, .. }, false) => *name = v,
        (Test::Item { id, .. }, false) => *id = v.parse().unwrap_or(0),
        (Test::Value { n, .. } | Test::Item { n, .. } | Test::Money { n, .. } | Test::Alive { n, .. } | Test::Hp { n, .. } | Test::HeroHp { n, .. } | Test::Time { s: n, .. } | Test::Clock { s: n, .. } | Test::Score { n, .. } | Test::Players { n, .. } | Test::Step { n, .. }, true) => *n = v.parse().unwrap_or(0),
        (Test::Alive { id, .. } | Test::Hp { id, .. } | Test::Near { id, .. } | Test::Movie { n: id, .. } | Test::Score { id, .. } | Test::Dig { id, .. }, false) => *id = v.parse().unwrap_or(0),
        (Test::Near { r, .. }, true) => *r = v.trim().parse::<f32>().ok().filter(|r| *r > 0.0 && r.is_finite()).ok_or("A distance above 0")?,
        (Test::Chance(n), true) => *n = v.parse::<u32>().unwrap_or(0).min(100),
        (Test::Mote { word, .. }, false) => {
            *word = neopets_sim::level_edit::MOTE_WORDS.iter().position(|w| *w == v.trim()).ok_or("armour, shield or weapon")? as u8;
        }
        (Test::Switch { id, .. } | Test::Gate { id, .. } | Test::Facing { id, .. }, false) => *id = v.parse().unwrap_or(0),
        (Test::Facing { degrees, .. }, true) => *degrees = v.parse::<i32>().unwrap_or(0).rem_euclid(360),
        (Test::Best { name, .. }, false) => *name = v,
        (Test::Best { than: Some((_, n)), .. }, true) => *n = v.parse().unwrap_or(0),
        (Test::Spawned { id, .. }, false) => {
            *id = match v.trim() {
                "all" => None,
                w => Some(w.parse().map_err(|_| "An added thing or effect whose copies are counted, or all")?),
            }
        }
        (Test::Spawned { n, .. }, true) => *n = v.parse().unwrap_or(0),
        (Test::Hits { id, .. }, false) => *id = v.parse().unwrap_or(0),
        (Test::Hits { n, .. }, true) => *n = v.parse().unwrap_or(0),
        _ => {}
    }
    Ok(())
}

/// A click on a test's switch: a flag's set-or-clear, a quest's state (not started, under way, done), or a
/// comparison (=, not =, below, at most, above, at least).
pub(crate) fn test_switch(t: &mut Test, back: bool) {
    match t {
        Test::Flag { on, .. } => *on = !*on,
        Test::Quest { is, .. } => *is = ui::step_way(&[QuestIs::New, QuestIs::Active, QuestIs::Done], is, back),
        Test::Value { op, .. } | Test::Item { op, .. } | Test::Money { op, .. } | Test::Alive { op, .. } | Test::Hp { op, .. } | Test::HeroHp { op, .. } | Test::Time { op, .. } | Test::Clock { op, .. } | Test::Score { op, .. } | Test::Players { op, .. } | Test::Step { op, .. } | Test::Spawned { op, .. } | Test::Hits { op, .. } => {
            *op = ui::step_way(&Op::ALL, op, back);
        }
        Test::Hero(h) => *h = 1 - (*h).min(1),
        Test::Movie { seen, .. } => *seen = !*seen,
        // None, then each element (fire to nova).
        Test::Mote { element, .. } => *element = ui::step_k(*element as u32, neopets_sim::level_edit::ELEMENTS.len() as u32, back) as u8,
        Test::Dig { is, .. } => {
            use neopets_sim::level_edit::DigIs;
            *is = ui::step_way(&[DigIs::New, DigIs::Held, DigIs::Dug], is, back);
        }
        // None, any, then each kind a hero can have.
        Test::Petpet(k) => {
            use neopets_sim::level_edit::{PET_ANY, PET_KINDS};
            let ways: Vec<Option<u8>> = [None, Some(PET_ANY)].into_iter().chain(PET_KINDS.iter().map(|&x| Some(x))).collect();
            *k = ui::step_way(&ways, k, back);
        }
        Test::Near { .. } | Test::Chance(_) => {}
        // Part 53: on or off, open or shut; a statue's facing goes round by 45.
        Test::Switch { on, .. } => *on = !*on,
        Test::Gate { open, .. } => *open = !*open,
        Test::Facing { degrees, .. } => *degrees = (*degrees + 45).rem_euclid(360),
        // Part 88: beaten, then each comparison against a number.
        Test::Best { than, .. } => {
            let n = than.map_or(0, |(_, n)| n);
            let ways: Vec<Option<(Op, i32)>> = std::iter::once(None).chain(Op::ALL.iter().map(|o| Some((*o, n)))).collect();
            *than = ui::step_way(&ways, than, back);
        }
    }
}

/// The picked event area, if one is.
pub(crate) fn picked_event(ed: &Editor) -> Option<(u32, &Event)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    match ed.edits.pieces.get(&id)? {
        Piece::Event(e) => Some((id, e)),
        _ => None,
    }
}

/// The picked conversation, if one is (docs/EDITOR-ROADMAP.md part 27).
pub(crate) fn picked_talk(ed: &Editor) -> Option<(u32, &neopets_sim::level_edit::Talk)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    match ed.edits.pieces.get(&id)? {
        Piece::Talk(t) => Some((id, t)),
        _ => None,
    }
}

/// The picked conversation changed by `f`, as one change (as `event_change`).
pub(crate) fn talk_change(ed: &mut Editor, play: &mut crate::play::Play, f: impl FnOnce(&mut neopets_sim::level_edit::Talk)) -> bool {
    let Some((id, t)) = picked_talk(ed) else { return false };
    let mut new = t.clone();
    f(&mut new);
    if new != *t {
        ed.change(play, |x| {
            x.pieces.insert(id, Piece::Talk(new));
        });
    }
    true
}

/// A line added after the picked conversation's last (which, if it ended, now goes on to it), said by the same
/// speaker: its place in the list.
pub(crate) fn talk_add_line(ed: &mut Editor, play: &mut crate::play::Play) -> Option<usize> {
    let (_, t) = picked_talk(ed)?;
    let n = t.nodes.keys().next_back().map_or(1, |m| m + 1);
    let speaker = t.nodes.values().next_back().map_or(Speaker::Named("Name".into()), |x| x.speaker.clone());
    let node = neopets_sim::level_edit::Node { speaker, text: "...".into(), emote: None, hero_emote: None, next: NodeNext::End, actions: Vec::new() };
    let k = t.nodes.len();
    talk_change(ed, play, |t| {
        if let Some(last) = t.nodes.values_mut().next_back() {
            if last.next == NodeNext::End {
                last.next = NodeNext::Then(n);
            }
        }
        t.nodes.insert(n, node);
    });
    Some(k)
}

/// The picked conversation's line k (in the list) taken away; lines that went to it end there instead.
pub(crate) fn talk_del_line(ed: &mut Editor, play: &mut crate::play::Play, k: usize) {
    talk_change(ed, play, |t| {
        let Some(n) = t.nodes.keys().nth(k).copied() else { return };
        t.nodes.remove(&n);
        for node in t.nodes.values_mut() {
            match &mut node.next {
                NodeNext::Then(m) if *m == n => node.next = NodeNext::End,
                NodeNext::Ask(c) => {
                    for x in c.iter_mut().filter(|x| x.1 == n) {
                        x.1 = 0;
                    }
                }
                _ => {}
            }
        }
    });
}

/// The picked conversation's line k (in the list) set from its words as the file has them.
pub(crate) fn talk_set_line(ed: &mut Editor, play: &mut crate::play::Play, k: usize, text: &str) -> Result<(), String> {
    let Some(n) = picked_talk(ed).and_then(|(_, t)| t.nodes.keys().nth(k).copied()) else { return Err(format!("No line {}", k + 1)) };
    let node = neopets_sim::level_edit::read_node_text(text).map_err(|e| format!("Line {n}: {e} (as: \"Name\" \"Words\" then 2)"))?;
    talk_change(ed, play, |t| {
        t.nodes.insert(n, node);
    });
    Ok(())
}

/// The picked quest made of steps, if one is (docs/EDITOR-ROADMAP.md part 49).
pub(crate) fn picked_quest(ed: &Editor) -> Option<(u32, &neopets_sim::level_edit::UserQuest)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    match ed.edits.pieces.get(&id)? {
        Piece::Quest(q) => Some((id, q)),
        _ => None,
    }
}

/// The picked quest changed by `f`, as one change (as `talk_change`).
pub(crate) fn quest_change(ed: &mut Editor, play: &mut crate::play::Play, f: impl FnOnce(&mut neopets_sim::level_edit::UserQuest)) -> bool {
    let Some((id, q)) = picked_quest(ed) else { return false };
    let mut new = q.clone();
    f(&mut new);
    if new != *q {
        ed.change(play, |x| {
            x.pieces.insert(id, Piece::Quest(new));
        });
    }
    true
}

/// A step added after the picked quest's last, pointing where the last one does: its place in the list.
pub(crate) fn quest_add_step(ed: &mut Editor, play: &mut crate::play::Play) -> Option<usize> {
    let (_, q) = picked_quest(ed)?;
    let n = q.steps.keys().next_back().map_or(1, |m| m + 1).min(neopets_sim::level_edit::QUEST_STEPS);
    if q.steps.contains_key(&n) {
        return None;
    }
    let (marker, world) = q.steps.values().next_back().map_or((None, None), |s| (s.marker, s.world));
    let k = q.steps.len();
    quest_change(ed, play, |q| {
        q.steps.insert(n, neopets_sim::level_edit::QuestStep { text: "What to do next".into(), marker, rewards: Vec::new(), world });
    });
    Some(k)
}

/// The picked quest's step k (in the list) taken away.
pub(crate) fn quest_del_step(ed: &mut Editor, play: &mut crate::play::Play, k: usize) {
    quest_change(ed, play, |q| {
        if let Some(n) = q.steps.keys().nth(k).copied() {
            q.steps.remove(&n);
        }
    });
}

/// The picked quest's step k (in the list) set from its words as the file has them.
pub(crate) fn quest_set_step(ed: &mut Editor, play: &mut crate::play::Play, k: usize, text: &str) -> Result<(), String> {
    let Some(n) = picked_quest(ed).and_then(|(_, q)| q.steps.keys().nth(k).copied()) else { return Err(format!("No step {}", k + 1)) };
    let step = neopets_sim::level_edit::read_step_text(text).map_err(|e| format!("Step {n}: {e} (as: \"Find the key\" marker 4 reward money 50)"))?;
    quest_change(ed, play, |q| {
        q.steps.insert(n, step);
    });
    Ok(())
}

/// The + menu's Quest (part 49): a quest of the level's own name ("Quest", else "Quest 2" and on) ahead of the
/// camera, with a first step pointing to the level's first point if it has one.
pub(crate) fn new_quest(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform) {
    use neopets_sim::level_edit::{QuestStep, UserQuest};
    let (at, _) = spot_ahead(ed, play, camera, None);
    let taken = |n: &str| ed.edits.pieces.values().any(|p| matches!(p, Piece::Quest(q) if q.name == n));
    let name = std::iter::once("Quest".to_string()).chain((2..1000).map(|k| format!("Quest {k}"))).find(|n| !taken(n)).unwrap_or_else(|| "Quest".into());
    let marker = ed.edits.pieces.iter().find(|(_, p)| matches!(p, Piece::Point(_))).map(|(id, _)| *id);
    let step = QuestStep { text: "What to do first".into(), marker, rewards: Vec::new(), world: None };
    let quest = UserQuest { name: name.clone(), side: false, about: String::new(), rewards: Vec::new(), place: Place { at: [at[0], at[1] + 2.0, at[2]], ..Place::default() }, steps: [(1, step)].into() };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Quest(quest));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Quest {id} \"{name}\" added: its Settings line gives its name and rewards, + under its steps adds a step; an event's step \"{name}\" 1 starts it"));
}

/// A new conversation with the picked character (else the level's first), shown over its head, with one line.
pub(crate) fn new_talk(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, win: &crate::level_add::AddWindow) {
    use neopets_sim::level_edit::{Node, Talk};
    let who = target_for(ed, false);
    let (at, named) = match ed.edits.pieces.get(&who) {
        Some(Piece::Added(a)) => ([a.place.at[0], a.place.at[1] + 2.5, a.place.at[2]], win.name_of(&a.thing).map(str::to_string)),
        _ => (spot_ahead(ed, play, camera, None).0, None),
    };
    // The user's name for the character, else the catalogue's.
    let name = ed.edits.name(who).map(str::to_string).or(named).unwrap_or_else(|| "Name".into());
    let node = Node { speaker: Speaker::Named(name), text: "Hello!".into(), emote: None, hero_emote: None, next: NodeNext::End, actions: Vec::new() };
    let talk = Talk { who: TalkWho::Added(who), place: Place { at, ..Place::default() }, once: Once::Always, tests: Vec::new(), nodes: [(1, node)].into() };
    let id = ed.edits.next_id();
    ed.change(play, |e| {
        e.pieces.insert(id, Piece::Talk(talk));
    });
    ed.pick_only(Sel::Piece(id));
    ed.say(format!("Talk {id} added for character {who}: + under its lines adds a line; click a line to type it"));
}

/// The picked event area changed by `f`, as one change (one undo step, applied and saved; nothing when `f` changes
/// nothing). False when no event area is picked.
pub(crate) fn event_change(ed: &mut Editor, play: &mut crate::play::Play, f: impl FnOnce(&mut Event)) -> bool {
    let Some((id, e)) = picked_event(ed) else { return false };
    let mut new = e.clone();
    f(&mut new);
    if new != *e {
        ed.change(play, |x| {
            x.pieces.insert(id, Piece::Event(new));
        });
    }
    true
}

/// The picked event's action k turned to the next kind, with that kind's first values.
pub(crate) fn event_next_kind(ed: &mut Editor, play: &mut crate::play::Play, k: usize, back: bool) {
    let Some(kind) = picked_event(ed).and_then(|(_, e)| e.actions.get(k)).map(DoKind::of) else { return };
    let a = new_action(ed, if back { kind.prev() } else { kind.next() });
    event_change(ed, play, |e| e.actions[k] = a);
}

/// The picked event's test k turned to the next kind.
pub(crate) fn test_next_kind(ed: &mut Editor, play: &mut crate::play::Play, k: usize, back: bool) {
    let Some(kind) = picked_event(ed).and_then(|(_, e)| e.tests.get(k)).map(test_kind) else { return };
    let t = new_test(ed, if back { kind + TEST_KINDS.len() - 1 } else { kind + 1 });
    event_change(ed, play, |e| e.tests[k] = t);
}

/// A new action at the end of the picked event's list (a text, which is what is wanted most).
pub(crate) fn event_add(ed: &mut Editor, play: &mut crate::play::Play, kind: DoKind) -> Option<usize> {
    let a = new_action(ed, kind);
    let mut at = None;
    event_change(ed, play, |e| {
        e.actions.push(a);
        at = Some(e.actions.len() - 1);
    });
    at
}

/// The entry points' colour in the editor.
const POINT_COLOR: Color = Color::srgb(0.45, 0.70, 1.0);
/// Hills and water in the scene.
pub(crate) const LAND_COLOR: Color = Color::srgb(0.70, 0.62, 0.35);
pub(crate) const WATER_COLOR: Color = Color::srgb(0.35, 0.75, 0.95);
pub(crate) const CUT_COLOR: Color = Color::srgb(0.95, 0.40, 0.30);
/// Haze zones in the scene.
pub(crate) const HAZE_COLOR: Color = Color::srgb(0.75, 0.75, 0.85);
/// Light zones in the scene (part 52).
pub(crate) const LIGHT_ZONE_COLOR: Color = Color::srgb(1.0, 0.85, 0.40);
/// Cameras in the scene.
pub(crate) const CAMERA_COLOR: Color = Color::srgb(0.88, 0.88, 0.88);
/// The line along a walking path's middle in the editor.
const PATH_COLOR: Color = Color::srgba(0.95, 0.85, 0.6, 0.5);

/// What the editor draws (and picks by) for an event or an entry point: an area's outline; an event with no area, a
/// small diamond over its spot; an entry point, a post with an arrow along its facing and a ring at its foot.
fn piece_edges(p: &Piece, play: &crate::play::Play) -> Vec<(Vec3, Vec3)> {
    match p {
        Piece::Event(e) if e.trigger.has_area() => event_edges(e),
        Piece::Event(e) => {
            let c = Vec3::from(e.place.at) + Vec3::Y * 1.5;
            let r = 0.6;
            let side = [c + Vec3::X * r, c + Vec3::Z * r, c - Vec3::X * r, c - Vec3::Z * r];
            let (top, bottom) = (c + Vec3::Y * r * 1.4, c - Vec3::Y * r * 1.4);
            let mut v: Vec<(Vec3, Vec3)> = side.iter().flat_map(|&q| [(q, top), (q, bottom)]).collect();
            v.extend((0..4).map(|k| (side[k], side[(k + 1) % 4])));
            v
        }
        Piece::Point(pt) => {
            let base = Vec3::from(pt.place.at);
            let f = Vec3::from(pt.place.axes()[2]);
            let f = Vec3::new(f.x, 0.0, f.z).normalize_or_zero();
            let across = Vec3::new(f.z, 0.0, -f.x);
            let foot = base + Vec3::Y * 0.1;
            let tip = foot + f * 1.6;
            let mut v = vec![(base, base + Vec3::Y * 2.0), (foot, tip), (tip, tip - f * 0.5 + across * 0.35), (tip, tip - f * 0.5 - across * 0.35)];
            const N: usize = 16;
            let ring: Vec<Vec3> = (0..N).map(|k| foot + Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / N as f32) * Vec3::X * 0.7).collect();
            v.extend((0..N).map(|k| (ring[k], ring[(k + 1) % N])));
            v
        }
        Piece::Save(sp) => {
            // A post with a diamond, and the ring of the "Save Game" prompt's reach (5 units).
            let base = Vec3::from(sp.place.at);
            let c = base + Vec3::Y * 2.2;
            let r = 0.5;
            let side = [c + Vec3::X * r, c + Vec3::Z * r, c - Vec3::X * r, c - Vec3::Z * r];
            let (top, bottom) = (c + Vec3::Y * r * 1.4, c - Vec3::Y * r * 1.4);
            let mut v: Vec<(Vec3, Vec3)> = vec![(base, bottom)];
            v.extend(side.iter().flat_map(|&q| [(q, top), (q, bottom)]));
            v.extend((0..4).map(|k| (side[k], side[(k + 1) % 4])));
            const N: usize = 32;
            let ring: Vec<Vec3> = (0..N).map(|k| base + Vec3::Y * 0.1 + Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / N as f32) * Vec3::X * 5.0).collect();
            v.extend((0..N).map(|k| (ring[k], ring[(k + 1) % N])));
            v
        }
        Piece::Door(d) => {
            // The door's rectangle, and an arrow from its foot along the side the hero comes from.
            let pl = crate::play::quests::door_plane(&d.place);
            let (p, f, w, q) = (Vec3::from(pl.p), Vec3::from(pl.f), Vec3::from(pl.d) * pl.w, Vec3::Y * pl.h);
            let mut v = vec![(p, p + w), (p + w, p + w + q), (p + w + q, p + q), (p + q, p), (p, p + w + q), (p + w, p + q)];
            let foot = p + w * 0.5 + Vec3::Y * 0.1;
            let tip = foot + f * 2.0;
            let across = Vec3::new(f.z, 0.0, -f.x);
            v.extend([(foot, tip), (tip, tip - f * 0.6 + across * 0.4), (tip, tip - f * 0.6 - across * 0.4)]);
            v
        }
        Piece::Breakable(b) => {
            // A box round where a breakable stands (its own look is drawn), as wide and high as the disc breakable's
            // body is (its cylinder's or its box's), at least 1 across and 2 high.
            let pt = |x: f32, y: f32, z: f32| Vec3::from(b.place.point([x, y, z]));
            let body = play.break_sources.get(&(b.pack, b.index)).and_then(|s| s.as_ref()).and_then(|s| s.volume);
            let a = body.as_ref().map_or(1.0, |v| v.radius.max(v.extents[0]).max(v.extents[2])).clamp(1.0, 50.0);
            let h = body.as_ref().map_or(2.0, |v| v.height.max(v.extents[1] * 2.0)).clamp(2.0, 100.0);
            let k = [pt(-a, 0.0, -a), pt(a, 0.0, -a), pt(a, 0.0, a), pt(-a, 0.0, a)];
            let t = [pt(-a, h, -a), pt(a, h, -a), pt(a, h, a), pt(-a, h, a)];
            (0..4).flat_map(|i| [(k[i], k[(i + 1) % 4]), (t[i], t[(i + 1) % 4]), (k[i], t[i])]).collect()
        }
        // A rock: its blocks' edges (steps: their treads').
        Piece::Hill(h) if h.is_rock() => rock_boxes_of(h, play).iter().flat_map(box_edges).collect(),
        Piece::Paint(pt) => {
            // Its edge lying on the ground under it, and a cross at its middle.
            let [w, h, d] = pt.place.size.map(f32::abs);
            let (s, c) = pt.place.turn[0].to_radians().sin_cos();
            let at = Vec3::from(pt.place.at);
            let on_ground = |lx: f32, lz: f32| {
                let (x, z) = (at.x + lx * c + lz * s, at.z - lx * s + lz * c);
                let f = play.world.probe_land(x, z, at.y + h);
                Vec3::new(x, if f.found { f.height } else { at.y } + 0.1, z)
            };
            const N: usize = 48;
            let ring: Vec<Vec3> = (0..N)
                .map(|k| {
                    let t = k as f32 / N as f32 * std::f32::consts::TAU;
                    let (u, v) = (t.cos(), t.sin());
                    // A rectangle: the circle's point pushed out to the square round it.
                    let m = if pt.square { u.abs().max(v.abs()).max(1e-3) } else { 1.0 };
                    on_ground(u / m * w / 2.0, v / m * d / 2.0)
                })
                .collect();
            let mut v: Vec<(Vec3, Vec3)> = (0..N).map(|k| (ring[k], ring[(k + 1) % N])).collect();
            v.extend([(on_ground(-w * 0.1, 0.0), on_ground(w * 0.1, 0.0)), (on_ground(0.0, -d * 0.1), on_ground(0.0, d * 0.1))]);
            v
        }
        Piece::Hill(h) => {
            // Its footprint on the floor, a post at its middle to its top (or down to its bottom), and for a flat top
            // the edge of the flat.
            let (s, c) = h.place.turn[0].to_radians().sin_cos();
            let [w, ht, d] = h.place.size;
            let up = if h.shape >= 2 { -ht } else { ht };
            let mid = Vec3::new(h.place.at[0], 0.0, h.place.at[2]);
            let ring = |r: f32, y: f32| -> Vec<Vec3> {
                const N: usize = 40;
                (0..N)
                    .map(|k| {
                        let a = k as f32 / N as f32 * std::f32::consts::TAU;
                        let (lx, lz) = (a.cos() * w * 0.5 * r, a.sin() * d * 0.5 * r);
                        mid + Vec3::new(lx * c + lz * s, y, -lx * s + lz * c)
                    })
                    .collect()
            };
            let mut v = Vec::new();
            let foot = ring(1.0, 0.05);
            v.extend((0..foot.len()).map(|k| (foot[k], foot[(k + 1) % foot.len()])));
            if h.shape % 2 == 1 {
                let top = ring(0.5, up);
                v.extend((0..top.len()).map(|k| (top[k], top[(k + 1) % top.len()])));
            }
            v.push((mid, mid + Vec3::Y * up));
            v
        }
        Piece::Cut(k) => {
            // Its box, with each side crossed.
            let [w, h, d] = k.place.size;
            let pt = |x: f32, y: f32, z: f32| Vec3::from(k.place.point([x, y, z]));
            let c: [Vec3; 8] = std::array::from_fn(|i| pt(if i & 1 != 0 { w / 2.0 } else { -w / 2.0 }, if i & 2 != 0 { h } else { 0.0 }, if i & 4 != 0 { d / 2.0 } else { -d / 2.0 }));
            let mut v: Vec<(Vec3, Vec3)> = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)].map(|(a, b)| (c[a], c[b])).to_vec();
            v.extend([(0, 3), (4, 7), (0, 6), (1, 7)].map(|(a, b)| (c[a], c[b])));
            v
        }
        Piece::Water(wt) => {
            // Its rectangle at the surface, crossed.
            let (s, c) = wt.place.turn[0].to_radians().sin_cos();
            let (a, b) = (wt.place.size[0] * 0.5, wt.place.size[2] * 0.5);
            let at = Vec3::from(wt.place.at);
            let pt = |x: f32, z: f32| at + Vec3::new(x * c + z * s, 0.0, -x * s + z * c);
            let k = [pt(-a, -b), pt(a, -b), pt(a, b), pt(-a, b)];
            let mut v: Vec<(Vec3, Vec3)> = (0..4).map(|i| (k[i], k[(i + 1) % 4])).collect();
            v.extend([(k[0], k[2]), (k[1], k[3])]);
            v
        }
        Piece::Camera(k) => {
            // As Unity draws a camera: lines from the eye to the corners of what it sees, 1.5 ahead (4 by 3, as the
            // game's screen), and a little roof over the top edge to show which way is up.
            let [x, y, z] = k.place.axes().map(Vec3::from);
            let eye = Vec3::from(k.place.at);
            let d = 1.5;
            let h = d * (k.fov.to_radians() * 0.5).tan();
            let w = h * 4.0 / 3.0;
            let c = [eye + z * d - x * w - y * h, eye + z * d + x * w - y * h, eye + z * d + x * w + y * h, eye + z * d - x * w + y * h];
            let mut v: Vec<(Vec3, Vec3)> = (0..4).flat_map(|i| [(eye, c[i]), (c[i], c[(i + 1) % 4])]).collect();
            let (a, b, top) = (eye + z * d + y * h * 1.1 - x * w * 0.4, eye + z * d + y * h * 1.1 + x * w * 0.4, eye + z * d + y * h * 1.6);
            v.extend([(a, b), (b, top), (top, a)]);
            v
        }
        Piece::Boss(b) => {
            // The ring the hero starts the fight in (none when only an event starts it), and an arrow the way the
            // boss faces (its own look is drawn).
            let base = Vec3::from(b.place.at) + Vec3::Y * 0.1;
            let f = Vec3::from(b.place.axes()[2]);
            let tip = base + f * 3.0;
            let side = Vec3::Y.cross(f).normalize_or_zero() * 0.6;
            let mut v = vec![(base, tip), (tip, tip - f * 0.8 + side), (tip, tip - f * 0.8 - side)];
            const N: usize = 40;
            let r = if b.near > 0.0 { b.near } else { 1.5 };
            let ring: Vec<Vec3> = (0..N).map(|k| base + Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / N as f32) * Vec3::X * r).collect();
            v.extend((0..N).filter(|k| b.near > 0.0 || k % 2 == 0).map(|k| (ring[k], ring[(k + 1) % N])));
            // The Cloud Beast's six points (part 55): points 101 to 106 when all six are placed, else its own ring.
            if neopets_sim::level_edit::boss_fought_here(b.fight) {
                let users: Vec<Vec3> = (101..=106u32).filter_map(|k| play.world.user_points.get(&k)).map(|p| Vec3::from(p.at)).collect();
                let six: Vec<Vec3> = if users.len() == 6 { users } else { neopets_sim::level_edit::cloud_ring(&b.place).iter().map(|(p, _)| Vec3::from(*p)).collect() };
                let lift = Vec3::Y * 0.1;
                v.extend((0..6).map(|k| (six[k] + lift, six[(k + 1) % 6] + lift)));
                v.extend(six.iter().map(|&p| (p + lift, p + Vec3::Y * 2.0)));
            }
            v
        }
        // A music zone (part 41): its box.
        Piece::MusicZone(z) => area_edges(&z.place, false),
        // A climbing piece (part 46): its box with an arrow out of the side the hero takes hold of; a grab line from its
        // start to its end, with a tick where the half it is reached on ends; an anchor's diamond.
        Piece::Climb(x) => climb_edges(x),
        // A map icon (part 51): a post with a flag on it.
        Piece::MapIcon(m) => {
            let at = Vec3::from(m.place.at);
            let top = at + Vec3::Y * 2.5;
            vec![(at, top), (top, top + Vec3::new(1.0, -0.4, 0.0)), (top + Vec3::new(1.0, -0.4, 0.0), top - Vec3::Y * 0.8), (at - Vec3::X * 0.4, at + Vec3::X * 0.4), (at - Vec3::Z * 0.4, at + Vec3::Z * 0.4)]
        }
        // A puzzle piece (part 53): its box, a statue's facing, the way a gate opens, a block's room.
        Piece::Puzzle(x) => puzzle_edges(x),
        // A mode (part 87): a fixed camera drawn as a camera is, where it stands; the others' diamond, with an arrow the
        // way its turn looks (a side camera's way, an above camera's up the screen).
        Piece::Mode(m) if m.camera == Some(neopets_sim::level_edit::ModeCamera::Fixed) => piece_edges(&Piece::Camera(neopets_sim::level_edit::Camera { place: m.place, fov: m.fov }), play),
        Piece::Mode(m) => {
            let at = Vec3::from(m.place.at);
            let a = 0.6;
            let k = [at + Vec3::X * a, at + Vec3::Z * a, at - Vec3::X * a, at - Vec3::Z * a];
            let (top, foot) = (at + Vec3::Y * a, at - Vec3::Y * a);
            let mut v: Vec<(Vec3, Vec3)> = (0..4).flat_map(|i| [(k[i], k[(i + 1) % 4]), (k[i], top), (k[i], foot)]).collect();
            let f = Vec3::from(Place { turn: [m.place.turn[0], if m.camera == Some(neopets_sim::level_edit::ModeCamera::Above) { 0.0 } else { m.place.turn[1] }, 0.0], ..Place::default() }.axes()[2]);
            let tip = at + f * 2.0;
            let side = Vec3::Y.cross(f).normalize_or_zero() * 0.4;
            v.extend([(at, tip), (tip, tip - f * 0.6 + side), (tip, tip - f * 0.6 - side)]);
            v
        }
        // A mover (part 45): a small cross at its middle, the way a point there (or beside it for a turn, below it for a
        // swing) goes, and lines to where its things rest.
        Piece::Mover(m) => {
            use neopets_sim::level_edit::MoverMotion;
            let at = Vec3::from(m.place.at);
            let [side, up, fwd] = m.place.axes().map(Vec3::from);
            let a = 0.5;
            let mut v = vec![(at - side * a, at + side * a), (at - up * a, at + up * a), (at - fwd * a, at + fwd * a)];
            let start = match m.motion {
                MoverMotion::Slide(_) => at,
                MoverMotion::Turn(_) => at + side * 2.0,
                MoverMotion::Swing(_) => at - up * 3.0,
            };
            const N: usize = 24;
            let way: Vec<Vec3> = (0..=N).map(|k| Vec3::from(m.point_at(k as f32 / N as f32, 0.0, start.to_array()))).collect();
            v.extend(way.windows(2).map(|w| (w[0], w[1])));
            if let (MoverMotion::Slide(_), Some(&end)) = (m.motion, way.last()) {
                let d = (end - at).normalize_or_zero();
                let s = if d.cross(Vec3::Y).length() > 0.1 { d.cross(Vec3::Y).normalize() } else { side };
                v.extend([(end, end - d * 0.5 + s * 0.3), (end, end - d * 0.5 - s * 0.3)]);
            }
            v.extend(m.things.iter().filter_map(|t| play.world.mover_rests.get(t)).map(|r| (at, Vec3::from(r.at))));
            v
        }
        // A quest (part 49): a small flag, a pole and its pennant.
        Piece::Quest(q) => {
            let at = Vec3::from(q.place.at);
            let top = at + Vec3::Y * 1.5;
            let tip = at + Vec3::Y * 1.2 + Vec3::X * 0.8;
            vec![(at, top), (top, tip), (tip, at + Vec3::Y * 0.9)]
        }
        // An effect (part 38): a small cross and an arrow up its own up (where most send their particles).
        Piece::Effect(x) => {
            let at = Vec3::from(x.place.at);
            let [side, up, fwd] = x.place.axes().map(Vec3::from);
            let a = 0.4;
            let tip = at + up * 1.5;
            vec![(at - side * a, at + side * a), (at - fwd * a, at + fwd * a), (at, tip), (tip, tip - up * 0.4 + side * 0.25), (tip, tip - up * 0.4 - side * 0.25)]
        }
        Piece::Lamp(l) => {
            // A small star: its three axes and the diamond round them.
            let at = Vec3::from(l.place.at);
            let a = 0.5;
            let p = [at + Vec3::X * a, at - Vec3::X * a, at + Vec3::Y * a, at - Vec3::Y * a, at + Vec3::Z * a, at - Vec3::Z * a];
            let mut v = vec![(p[0], p[1]), (p[2], p[3]), (p[4], p[5])];
            for (i, j) in [(0, 2), (2, 1), (1, 3), (3, 0), (4, 2), (2, 5), (5, 3), (3, 4), (0, 4), (4, 1), (1, 5), (5, 0)] {
                v.push((p[i], p[j]));
            }
            v
        }
        // Plants: their area, and a short post at each plant (up to 2000).
        Piece::Plants(x) => {
            let mut v = area_edges(&x.place, false);
            for (at, _, s) in x.plants(0).into_iter().take(2000) {
                let a = Vec3::from(at);
                v.push((a, a + Vec3::Y * (1.5 * s)));
            }
            v
        }
        // A hazard's area at rest, and the lines from its pivot to its foot at each end of its swing.
        Piece::Hazard(h) => {
            let mut v = area_edges(&h.place, h.cylinder);
            if let Some([_, seconds]) = h.swing {
                let pivot = Vec3::from(h.place.point([0.0, h.place.size[1], 0.0]));
                for q in [0.25, 0.75] {
                    let tick = (seconds * 60.0 * q).round() as u64;
                    v.push((pivot, Vec3::from(h.swung(&h.place, tick).at)));
                }
            }
            v
        }
        // A shrine (part 54): its zone, the level disc the Mortogs hold in (as wide as its box), at its foot and top.
        Piece::Game(g) if matches!(g.kind, neopets_sim::level_edit::GameKind::Shrine { .. }) => {
            let (c, l) = neopets_sim::level_edit::GameKind::shrine_zone(&g.place);
            let (c, r, h) = (Vec3::from(c), l.sqrt(), g.place.size[1]);
            const N: usize = 32;
            let ring = |y: f32| -> Vec<Vec3> { (0..N).map(|k| k as f32 / N as f32 * std::f32::consts::TAU).map(|a| c + Vec3::new(a.cos() * r, y, a.sin() * r)).collect() };
            let (lo, hi) = (ring(0.1), ring(h));
            let mut v: Vec<(Vec3, Vec3)> = (0..N).flat_map(|k| [(lo[k], lo[(k + 1) % N]), (hi[k], hi[(k + 1) % N])]).collect();
            v.extend([0, N / 4, N / 2, 3 * N / 4].map(|k| (lo[k], hi[k])));
            v
        }
        // A delivery (part 39) has no area: a diamond where it is kept.
        Piece::Game(g) if matches!(g.kind, neopets_sim::level_edit::GameKind::Delivery { .. }) => {
            let c = Vec3::from(g.place.at) + Vec3::Y * 1.5;
            let r = 0.6;
            let side = [c + Vec3::X * r, c + Vec3::Z * r, c - Vec3::X * r, c - Vec3::Z * r];
            let (top, bottom) = (c + Vec3::Y * r * 1.4, c - Vec3::Y * r * 1.4);
            let mut v: Vec<(Vec3, Vec3)> = side.iter().flat_map(|&q| [(q, top), (q, bottom)]).collect();
            v.extend((0..4).map(|k| (side[k], side[(k + 1) % 4])));
            v
        }
        Piece::Book(b) => {
            // Its upright cylinder (the game's station volume) and a book standing in it.
            let (base, r, h) = (Vec3::from(b.place.at), b.place.size[0] * 0.5, b.place.size[1]);
            const N: usize = 24;
            let ring = |y: f32| -> Vec<Vec3> { (0..N).map(|k| base + Vec3::Y * y + Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / N as f32) * Vec3::X * r).collect() };
            let (lo, hi) = (ring(0.05), ring(h));
            let mut v: Vec<(Vec3, Vec3)> = (0..N).flat_map(|k| [(lo[k], lo[(k + 1) % N]), (hi[k], hi[(k + 1) % N])]).collect();
            v.extend((0..4).map(|k| (lo[k * N / 4], hi[k * N / 4])));
            let c = base + Vec3::Y * 1.2;
            let (x, y) = (Vec3::X * 0.35, Vec3::Y * 0.45);
            let k = [c - x - y, c + x - y, c + x + y, c - x + y];
            v.extend((0..4).map(|i| (k[i], k[(i + 1) % 4])));
            v.push((c - y, c + y));
            v
        }
        Piece::Sign(s) => {
            // Its plain board on its post (or, on a model, a post at its foot), and the ring of its reach.
            let base = Vec3::from(s.place.at);
            let [sx, sy, _] = s.place.size;
            let (bw, bh, post) = (neopets_sim::level_edit::SIGN_BOARD[0] * sx, neopets_sim::level_edit::SIGN_BOARD[1] * sy, neopets_sim::level_edit::SIGN_POST * sy);
            let at = Place { size: [1.0; 3], ..s.place };
            let pt = |x: f32, y: f32| Vec3::from(at.point([x, y, 0.0]));
            let mut v: Vec<(Vec3, Vec3)> = vec![(pt(0.0, 0.0), pt(0.0, post))];
            if s.on.is_none() {
                let k = [pt(-bw / 2.0, post), pt(bw / 2.0, post), pt(bw / 2.0, post + bh), pt(-bw / 2.0, post + bh)];
                v.extend((0..4).map(|i| (k[i], k[(i + 1) % 4])));
            }
            const N: usize = 32;
            let ring: Vec<Vec3> = (0..N).map(|k| base + Vec3::Y * 0.1 + Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / N as f32) * Vec3::X * s.reach).collect();
            v.extend((0..N).map(|k| (ring[k], ring[(k + 1) % N])));
            v
        }
        Piece::HazeZone(neopets_sim::level_edit::HazeZone { place: z, .. })
        | Piece::LightZone(neopets_sim::level_edit::LightZone { place: z, .. })
        | Piece::Spawner(neopets_sim::level_edit::Spawner { place: z, .. })
        | Piece::Shop(neopets_sim::level_edit::Shop { place: z, .. })
        | Piece::Game(neopets_sim::level_edit::Game { place: z, .. }) => {
            // Its box.
            let z = neopets_sim::level_edit::HazeZone { place: *z, haze: neopets_sim::level_edit::Haze::Off, fade: 0.0, hero: false };
            let [w, h, d] = z.place.size;
            let pt = |x: f32, y: f32, z0: f32| Vec3::from(z.place.point([x, y, z0]));
            let c: [Vec3; 8] = std::array::from_fn(|i| pt(if i & 1 != 0 { w / 2.0 } else { -w / 2.0 }, if i & 2 != 0 { h } else { 0.0 }, if i & 4 != 0 { d / 2.0 } else { -d / 2.0 }));
            [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)].map(|(a, b)| (c[a], c[b])).to_vec()
        }
        Piece::Fall(f) => {
            // Its sheet's outline and an arrow down its middle.
            let [w, h, d] = f.place.size;
            let pt = |x: f32, y: f32, z: f32| Vec3::from(f.place.point([x, y, z]));
            let k = [pt(-w / 2.0, h, -d / 2.0), pt(w / 2.0, h, -d / 2.0), pt(w / 2.0, 0.0, d / 2.0), pt(-w / 2.0, 0.0, d / 2.0)];
            let mut v: Vec<(Vec3, Vec3)> = (0..4).map(|i| (k[i], k[(i + 1) % 4])).collect();
            let (top, foot) = f.ends();
            let (top, foot) = (Vec3::from(top), Vec3::from(foot));
            let x = Vec3::from(f.place.axes()[0]) * (w * 0.1).min(1.0);
            let back = (top - foot).normalize_or_zero() * (w * 0.1).min(1.0);
            v.extend([(top, foot), (foot, foot + back + x), (foot, foot + back - x)]);
            v
        }
        Piece::Chest(c) => {
            // A box round where a chest stands (its own look is drawn).
            let pt = |x: f32, y: f32, z: f32| Vec3::from(c.place.point([x, y, z]));
            let (a, h) = (1.6, 2.4);
            let k = [pt(-a, 0.0, -a), pt(a, 0.0, -a), pt(a, 0.0, a), pt(-a, 0.0, a)];
            let t = [pt(-a, h, -a), pt(a, h, -a), pt(a, h, a), pt(-a, h, a)];
            (0..4).flat_map(|i| [(k[i], k[(i + 1) % 4]), (t[i], t[(i + 1) % 4]), (k[i], t[i])]).collect()
        }
        Piece::Dig(d) => {
            // The ring where walking onto it digs (its disc site's sphere, moved with it; 4 round its place until read),
            // and an arrow from where the hero stands to dig, the way he digs.
            let src = play.treasure.sources.get(&(d.pack, d.group)).cloned().flatten();
            let (centre, r) = src.as_ref().map_or((d.place.at, 4.0), |s| s.sphere(d));
            const N: usize = 24;
            let ring: Vec<Vec3> = (0..N)
                .map(|k| {
                    let a = k as f32 / N as f32 * std::f32::consts::TAU;
                    Vec3::new(centre[0] + a.cos() * r, d.place.at[1] + 0.1, centre[2] + a.sin() * r)
                })
                .collect();
            let mut v: Vec<(Vec3, Vec3)> = (0..N).map(|k| (ring[k], ring[(k + 1) % N])).collect();
            if let Some(s) = src {
                let (p, f) = s.locator(d);
                let (p, f) = (Vec3::from(p) + Vec3::Y * 0.1, Vec3::from(f));
                let from = p - f * 2.2;
                let side = Vec3::new(f.z, 0.0, -f.x) * 0.5;
                v.extend([(from, p), (p, p - f * 0.6 + side), (p, p - f * 0.6 - side)]);
            }
            v
        }
        _ => Vec::new(),
    }
}

/// An event area's outline: a box's twelve edges, or a cylinder's rings at its bottom and top and four of its sides.
fn event_edges(e: &Event) -> Vec<(Vec3, Vec3)> {
    area_edges(&e.place, e.shape == Shape::Cylinder)
}

/// An area's box, or its upright oval cylinder, as lines.
fn area_edges(place: &Place, cylinder: bool) -> Vec<(Vec3, Vec3)> {
    let [w, h, d] = place.size;
    let pt = |x: f32, y: f32, z: f32| Vec3::from(place.point([x, y, z]));
    if cylinder {
        const N: usize = 24;
        let ring = |y: f32| -> Vec<Vec3> {
            (0..N)
                .map(|k| {
                    let a = k as f32 / N as f32 * std::f32::consts::TAU;
                    pt(a.cos() * w / 2.0, y, a.sin() * d / 2.0)
                })
                .collect()
        };
        let (lo, hi) = (ring(0.0), ring(h));
        let mut out = Vec::with_capacity(N * 2 + 4);
        for k in 0..N {
            out.push((lo[k], lo[(k + 1) % N]));
            out.push((hi[k], hi[(k + 1) % N]));
        }
        for k in [0, N / 4, N / 2, 3 * N / 4] {
            out.push((lo[k], hi[k]));
        }
        out
    } else {
        let c: [Vec3; 8] = std::array::from_fn(|k| pt(if k & 1 != 0 { w / 2.0 } else { -w / 2.0 }, if k & 2 != 0 { h } else { 0.0 }, if k & 4 != 0 { d / 2.0 } else { -d / 2.0 }));
        [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)].map(|(a, b)| (c[a], c[b])).to_vec()
    }
}

/// NEOPETS_EDITOR_TEST's event actions (diagnostic): `event box|cylinder|talk|pickup|defeat|enter|when` makes one
/// (`point` an entry point); on the picked one, `event trigger k` (`TRIGGERS`' position), `event target N`, `event
/// once` (the next: every time, once a visit, once ever), `event if F on|off` or `event if none`, `event test add
/// k` (`TEST_KINDS`' position), `event test set k second WORDS`, `event test switch k`, `event test del k`, `event
/// add KIND`, `event kind k` (the next kind), `event set k second WORDS` (action k's first or second value, as
/// typed: second 0 or 1; \n a new line), `event text k WORDS` and `event del k`.
fn event_test(ed: &mut Editor, play: &mut crate::play::Play, camera: &Transform, words: &[&str]) {
    let num = |i: usize| words.get(i).and_then(|w| w.parse::<u32>().ok());
    let rest = |i: usize| words.get(i..).unwrap_or(&[]).join(" ").replace("\\n", "\n");
    match words {
        ["box"] => new_event(ed, play, camera, Shape::Box, Trigger::Area),
        ["cylinder"] => new_event(ed, play, camera, Shape::Cylinder, Trigger::Area),
        ["talk"] => new_event(ed, play, camera, Shape::Box, Trigger::Talk(0)),
        ["pickup"] => new_event(ed, play, camera, Shape::Box, Trigger::Pickup(0)),
        ["defeat"] => new_event(ed, play, camera, Shape::Box, Trigger::Defeat(0)),
        ["enter"] => new_event(ed, play, camera, Shape::Box, Trigger::Enter),
        ["when"] => new_event(ed, play, camera, Shape::Box, Trigger::When),
        ["point"] => new_point(ed, play, camera),
        ["trigger", _] => {
            if let Some(k) = num(1) {
                let mut e = picked_event(ed).map(|(_, e)| e.clone());
                if let Some(e) = e.as_mut() {
                    set_trigger(ed, e, k as usize);
                }
                if let Some(new) = e {
                    event_change(ed, play, |x| *x = new);
                }
            }
        }
        ["target", _] => {
            if let Some(t) = num(1) {
                event_change(ed, play, |e| {
                    if let Trigger::Talk(x) | Trigger::Pickup(x) | Trigger::Defeat(x) = &mut e.trigger {
                        *x = t;
                    } else if let Trigger::Used { item, .. } = &mut e.trigger {
                        // Part 47: the item used (0: any item).
                        *item = (t != 0).then_some(t);
                    }
                });
            }
        }
        ["once"] => {
            event_change(ed, play, |e| {
                e.once = match e.once {
                    Once::Always => Once::Visit,
                    Once::Visit => Once::Ever,
                    Once::Ever => Once::Always,
                }
            });
        }
        ["if", "none"] => {
            event_change(ed, play, |e| e.tests.clear());
        }
        ["if", _, on] => {
            if let Some(f) = num(1) {
                let on = *on == "on";
                event_change(ed, play, |e| e.tests.push(Test::Flag { flag: f, on }));
            }
        }
        ["test", "add", _] => {
            if let Some(k) = num(2) {
                let t = new_test(ed, k as usize);
                event_change(ed, play, |e| e.tests.push(t));
            }
        }
        ["test", "set", _, _, ..] => {
            if let (Some(k), Some(second)) = (num(2), num(3)) {
                let text = rest(4);
                let mut err = None;
                event_change(ed, play, |e| {
                    if let Some(t) = e.tests.get_mut(k as usize) {
                        err = set_test_field(t, second != 0, &text).err();
                    }
                });
                if let Some(m) = err {
                    ed.say(m);
                }
            }
        }
        ["test", "switch", _] => {
            if let Some(k) = num(2) {
                event_change(ed, play, |e| {
                    if let Some(t) = e.tests.get_mut(k as usize) {
                        test_switch(t, false);
                    }
                });
            }
        }
        ["test", "del", _] => {
            if let Some(k) = num(2) {
                event_change(ed, play, |e| {
                    if (k as usize) < e.tests.len() {
                        e.tests.remove(k as usize);
                    }
                });
            }
        }
        ["add", kind] => {
            if let Some(k) = DoKind::named(kind) {
                event_add(ed, play, k);
            }
        }
        ["kind", _] => {
            if let Some(k) = num(1) {
                event_next_kind(ed, play, k as usize, false);
            }
        }
        ["set", _, _, ..] => {
            if let (Some(k), Some(second)) = (num(1), num(2)) {
                let text = rest(3);
                let mut err = None;
                event_change(ed, play, |e| {
                    if let Some(x) = e.actions.get_mut(k as usize) {
                        err = set_action_field(x, second != 0, &text).err();
                    }
                });
                if let Some(m) = err {
                    ed.say(m);
                }
            }
        }
        ["text", _, ..] => {
            if let Some(k) = num(1) {
                let text = rest(2);
                event_change(ed, play, |e| {
                    if let Some(x) = e.actions.get_mut(k as usize) {
                        let _ = set_action_field(x, false, &text);
                    }
                });
            }
        }
        ["flip", _] => {
            if let Some(k) = num(1) {
                event_change(ed, play, |e| {
                    if let Some(EvAction::Flag { on, .. }) = e.actions.get_mut(k as usize) {
                        *on = !*on;
                    }
                });
            }
        }
        ["del", _] => {
            if let Some(k) = num(1) {
                event_change(ed, play, |e| {
                    if (k as usize) < e.actions.len() {
                        e.actions.remove(k as usize);
                    }
                });
            }
        }
        _ => info!("NEOPETS_EDITOR_TEST: no event action {words:?}"),
    }
    if let Some((id, e)) = picked_event(ed) {
        info!("NEOPETS_EDITOR_TEST: event {id}: {:?} {:?} once {:?} tests {:?} actions {:?}", e.trigger, e.shape, e.once, e.tests, e.actions);
    }
}

/// While a bug report's note is typed, and the frame after it closes, the keys are the note's alone (report 380: the
/// note's words went into the Project's search box too). The note reads the keyboard's text, not these, so they are
/// let go for everything else; a script's keys come after this.
pub fn hush_keys(mut keys: ResMut<ButtonInput<KeyCode>>, dev: Res<DevMenu>, mut was: Local<bool>) {
    let open = dev.debug.note_open;
    if open || *was {
        keys.reset_all();
    }
    *was = open;
}

/// The mouse in the view: the handles, picking (a click, or a box dragged out, as in Unity) and dragging. The panels'
/// clicks are `ui::ui_input`'s and the camera's `ui::editor_view`'s (both run first).
#[allow(clippy::too_many_arguments)]
pub fn editor_mouse(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    cameras: Query<(&Camera, &GlobalTransform, &Transform), With<Orbit>>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    meshes: Res<Assets<Mesh>>,
    shapes: Query<(&Mesh3d, &GlobalTransform, &ViewVisibility)>,
    roots: Query<(&crate::ObjectRoot, &Children)>,
    added_roots: Query<(&crate::added_view::AddedRoot, &Children)>,
    descendants: Query<&Children>,
    ui: Res<ui::EditorUi>,
    time: Res<Time<bevy::time::Real>>,
    mut dev: ResMut<DevMenu>,
    win: Res<crate::level_add::AddWindow>,
) {
    if !ed.open {
        return;
    }
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let Some((camera, at, cam_t)) = cameras.iter().next() else { return };
    let now = time.elapsed_secs();
    // NEOPETS_EDITOR_TEST's actions for this frame (diagnostic).
    let chests = win.chests.clone();
    let digs = win.digs.clone();
    let breakables = win.breakables.clone();
    if ed.line_world.is_none() {
        ed.line_world = win.lines.keys().next().copied();
    }
    for act in std::mem::take(&mut ed.test_do) {
        match act.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["breakable"] => new_breakable(&mut ed, play, cam_t, &breakables),
            ["breakable", "look", way] => breakable_look(&mut ed, play, &breakables, *way == "back"),
            ["breakable", "once", on] => {
                let on = *on == "on";
                piece_change(&mut ed, play, |p| {
                    if let Piece::Breakable(b) = p {
                        b.once = on;
                    }
                });
            }
            ["breakable", "gives", what, rest @ ..] => {
                let n = |k: usize| rest.get(k).and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                let reward = match *what {
                    "item" => neopets_sim::level_edit::Reward::Item { id: n(0), count: n(1) },
                    "money" => neopets_sim::level_edit::Reward::Money(n(0)),
                    _ => neopets_sim::level_edit::Reward::Nothing,
                };
                piece_change(&mut ed, play, |p| {
                    if let Piece::Breakable(b) = p {
                        b.reward = reward;
                    }
                });
            }
            ["hill"] => new_hill(&mut ed, play, cam_t),
            ["hill", shape] => {
                if let Some(k) = neopets_sim::level_edit::HILL_SHAPES.iter().position(|s| s == shape) {
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Hill(h) = p {
                            h.shape = k as u32;
                        }
                    });
                }
            }
            ["view", rest @ ..] => script_view(&mut ed, play, &mut dev, camera, ui.size, rest),
            ["ids", on] => ed.show_ids = *on == "on",
            // The panels' sizes (report 379): the Hierarchy's width, the Inspector's and the Project's height.
            ["panels", h, i, p] => {
                for (k, v) in [h, i, p].iter().enumerate() {
                    if let Ok(v) = v.parse::<f32>() {
                        ui::set_panel(k, v);
                    }
                }
            }
            ["reload"] => reload(&mut ed, play, true),
            ["camera"] => new_camera(&mut ed, play, cam_t),
            // Part 87: a mode where the view is (the + menu's Mode).
            ["mode", "new"] => new_mode(&mut ed, play, cam_t),
            ["camera", "align"] => camera_align(&mut ed, play, cam_t),
            ["camera", "view"] => camera_view(&mut ed, &mut dev),
            ["camera", "fov", n] => {
                if let Ok(v) = n.parse::<f32>() {
                    let (lo, hi) = neopets_sim::level_edit::CAMERA_FOVS;
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Camera(k) = p {
                            k.fov = v.clamp(lo, hi);
                        }
                    });
                }
            }
            ["water"] => new_water(&mut ed, play, cam_t),
            ["cut"] => new_cut(&mut ed, play, cam_t),
            ["boss"] => new_boss(&mut ed, play, cam_t),
            // The picked boss fight's boss, reach, way back and things (as the Inspector's buttons set them).
            ["boss", "fight", w] => match neopets_sim::level_edit::BOSS_FIGHTS.iter().position(|k| k == w) {
                Some(k) => piece_change(&mut ed, play, |p| {
                    if let Piece::Boss(b) = p {
                        b.fight = k as u32;
                    }
                }),
                None => ed.say(format!("There is no boss fight {w}")),
            },
            ["boss", "near", n] => {
                if let Ok(v) = n.parse::<f32>() {
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Boss(b) = p {
                            b.near = v.clamp(0.0, neopets_sim::level_edit::BOSS_NEAR_MOST);
                        }
                    });
                }
            }
            ["cut", what @ ("objects" | "boxes")] => {
                let objects = *what == "objects";
                piece_change(&mut ed, play, |p| {
                    if let Piece::Cut(k) = p {
                        if objects {
                            k.objects = !k.objects;
                        } else {
                            k.boxes = !k.boxes;
                        }
                    }
                });
            }
            ["cylinder"] => new_solid(&mut ed, play, cam_t, Shape::Cylinder),
            ["steps"] => new_solid(&mut ed, play, cam_t, Shape::Steps),
            ["solid", "shape", k] => {
                if let Ok(k) = k.parse::<usize>() {
                    let shape = SOLID_SHAPES[k % SOLID_SHAPES.len()];
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Solid(s) = p {
                            s.shape = shape;
                        }
                    });
                }
            }
            ["boss", "kit", on @ ("on" | "off")] => {
                let on = *on == "on";
                piece_change(&mut ed, play, |p| {
                    if let Piece::Boss(b) = p {
                        b.kit = on;
                    }
                });
            }
            ["lamp"] => new_lamp(&mut ed, play, cam_t),
            ["hazezone"] => new_haze_zone(&mut ed, play, cam_t),
            ["lightzone"] => new_light_zone(&mut ed, play, cam_t),
            ["musiczone"] => new_music_zone(&mut ed, play, cam_t, &win),
            ["climb", which] => match CLIMB_KINDS.iter().position(|k| climb_script_word(*k) == *which) {
                Some(k) => new_climb(&mut ed, play, cam_t, CLIMB_KINDS[k]),
                None => ed.say(format!("\"{which}\" isn't a climbing piece (ladder, wall, ceiling, ledge, line or anchor)")),
            },
            ["puzzle", which] if neopets_sim::level_edit::PUZZLE_WORDS.contains(which) => new_puzzle(&mut ed, play, cam_t, which),
            ["puzzle", which] => ed.say(format!("\"{which}\" isn't a puzzle piece (block, plate, hitswitch, statue, gate or reaction)")),
            ["spawner"] => new_spawner(&mut ed, play, cam_t, &win),
            ["shop"] => new_shop(&mut ed, play, cam_t),
            ["hazard"] => new_hazard(&mut ed, play, cam_t),
            ["fall"] => new_fall(&mut ed, play, cam_t),
            // The picked lamp's, haze zone's or fall's settings, as the Inspector takes them typed.
            ["settings", rest @ ..] => {
                let text = rest.join(" ");
                let picked = ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.edits.pieces.get(&id).cloned() } else { None });
                match picked.map(|p| neopets_sim::level_edit::with_look_settings(&p, &text)) {
                    Some(Ok(p)) => match quest_name_taken(&ed, &p) {
                        Some(e) => {
                            println!("script: {e}");
                            ed.say(e);
                        }
                        None => piece_change(&mut ed, play, |q| *q = p),
                    },
                    Some(Err(e)) => ed.say(e),
                    None => ed.say("Pick a piece first"),
                }
            }
            ["rock"] => new_rock(&mut ed, play, cam_t),
            ["paint"] => new_paint(&mut ed, play, cam_t),
            ["paint", "look", k] => {
                if let Ok(k) = k.parse::<u32>() {
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Paint(x) = p {
                            x.look = k % neopets_sim::level_edit::GROUNDS.len() as u32;
                            if x.texture.take().is_some() {
                                x.repeat = neopets_sim::terrain::LOOK_REPEAT;
                            }
                        }
                    });
                }
            }
            // A disc world's ground texture for the picked paint (part 40), its repeat and its soft edge.
            ["paint", "texture", w, g, rest @ ..] => match (w.parse::<u32>(), g.parse::<u32>()) {
                (Ok(w), Ok(g)) => {
                    let r = match rest {
                        ["repeat", s] => s.parse::<f32>().unwrap_or(neopets_sim::terrain::TEXTURE_REPEAT),
                        _ => neopets_sim::terrain::TEXTURE_REPEAT,
                    };
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Paint(x) = p {
                            x.look = 0;
                            x.texture = Some(GroundTexture { pack: w, group: g });
                            x.repeat = repeat_of(r);
                        }
                    });
                }
                _ => ed.say("paint texture PACK GROUP [repeat S]"),
            },
            ["paint", "repeat", s] => {
                if let Ok(s) = s.parse::<f32>() {
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Paint(x) = p {
                            x.repeat = repeat_of(s);
                        }
                    });
                }
            }
            ["paint", "soft", e] => {
                if let Ok(e) = e.parse::<f32>() {
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Paint(x) = p {
                            x.soft = (e.clamp(0.0, 1.0) * 100.0).round() / 100.0;
                        }
                    });
                }
            }
            ["paint", "square"] => piece_change(&mut ed, play, |p| {
                if let Piece::Paint(x) = p {
                    x.square = !x.square;
                }
            }),
            ["water", kind @ ("wade" | "deep")] => {
                let deep = *kind == "deep";
                piece_change(&mut ed, play, |p| {
                    if let Piece::Water(w) = p {
                        w.deep = deep;
                    }
                });
            }
            ["water", "back", n] => {
                let back = n.parse::<u32>().ok();
                piece_change(&mut ed, play, |p| {
                    if let Piece::Water(w) = p {
                        w.back = back;
                    }
                });
            }
            // The picked water's flow (part 52): S units a second along its forward turned D degrees, or `off`.
            ["water", "flow", rest @ ..] => {
                let flow = match rest {
                    ["off"] => Ok(None),
                    [s] | [s, _] => match (s.parse::<f32>(), rest.get(1).map_or(Ok(0.0), |d| d.parse::<f32>())) {
                        (Ok(speed), Ok(turn)) => Ok(Some(neopets_sim::level_edit::Flow { speed: speed.clamp(neopets_sim::level_edit::FLOW_SPEEDS.0, neopets_sim::level_edit::FLOW_SPEEDS.1), turn })),
                        _ => Err(()),
                    },
                    _ => Err(()),
                };
                match flow {
                    Ok(flow) => piece_change(&mut ed, play, |p| {
                        if let Piece::Water(w) = p {
                            w.flow = flow;
                        }
                    }),
                    Err(()) => println!("script: water flow SPEED [DEGREES] | off"),
                }
            }
            ["box"] => new_solid(&mut ed, play, cam_t, Shape::Box),
            ["ramp"] => new_solid(&mut ed, play, cam_t, Shape::Ramp),
            ["wall"] => new_wall(&mut ed, play, cam_t),
            ["savepoint"] => new_save(&mut ed, play, cam_t),
            ["door"] => new_door(&mut ed, play, cam_t),
            ["door", "exit"] => piece_change(&mut ed, play, |p| {
                if let Piece::Door(d) = p {
                    d.exit = !d.exit;
                }
            }),
            // Part 59: the land's own door.
            ["door", "land", n] => {
                if let Ok(door) = n.parse::<u32>() {
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Door(d) = p {
                            d.to = neopets_sim::level_edit::Action::LandDoor { door };
                        }
                    });
                }
            }
            ["door", how @ ("go" | "warp"), pack, n] => {
                if let (Ok(pack), Ok(n)) = (pack.parse::<u32>(), n.parse::<u32>()) {
                    let to = if *how == "go" { neopets_sim::level_edit::Action::Go { pack, point: n } } else { neopets_sim::level_edit::Action::Warp { pack, entry: n } };
                    piece_change(&mut ed, play, |p| {
                        if let Piece::Door(d) = p {
                            d.to = to;
                        }
                    });
                }
            }
            ["chest"] => new_chest(&mut ed, play, cam_t, &chests),
            // Part 48: a dig site, its look, what it gives and its map (an added item's id, or none).
            ["dig"] => new_dig(&mut ed, play, cam_t, &digs),
            ["dig", "look", way] => dig_look(&mut ed, play, &digs, *way == "back"),
            ["dig", "gives", what, rest @ ..] => {
                let n = |k: usize| rest.get(k).and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                let reward = match *what {
                    "item" => neopets_sim::level_edit::Reward::Item { id: n(0), count: n(1) },
                    "money" => neopets_sim::level_edit::Reward::Money(n(0)),
                    _ => neopets_sim::level_edit::Reward::Nothing,
                };
                piece_change(&mut ed, play, |p| {
                    if let Piece::Dig(d) = p {
                        d.reward = reward;
                    }
                });
            }
            ["dig", "map", m] => {
                let map = m.parse::<u32>().ok();
                piece_change(&mut ed, play, |p| {
                    if let Piece::Dig(d) = p {
                        d.map = map;
                    }
                });
            }
            ["chest", "look", way] => chest_look(&mut ed, play, &chests, *way == "back"),
            ["chest", "gives", what, rest @ ..] => {
                let n = |k: usize| rest.get(k).and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                let reward = match *what {
                    "item" => neopets_sim::level_edit::Reward::Item { id: n(0), count: n(1) },
                    "money" => neopets_sim::level_edit::Reward::Money(n(0)),
                    _ => neopets_sim::level_edit::Reward::Nothing,
                };
                piece_change(&mut ed, play, |p| {
                    if let Piece::Chest(c) = p {
                        c.reward = reward;
                    }
                });
            }
            ["solid", "seen"] => toggle_seen(&mut ed, play),
            ["world", "new"] => new_world(&mut ed, play),
            ["world", "land"] => {
                if let Some(p) = new_land_world(&mut ed, play) {
                    println!("script: world {p} is built on the land of world {}", play.world.pack);
                }
            }
            // Part 102: an editable copy of this world of the disc (`world copy [WORLD] [import]`).
            ["world", "copy", rest @ ..] => {
                let base = play.world.pack;
                let import = rest.contains(&"import");
                let pack = rest.iter().find_map(|w| w.parse::<u32>().ok());
                if let Some(p) = new_copy_world(&mut ed, play, pack, import) {
                    println!("script: world {p} is a copy of world {base} with its script{}", if import { ", its characters brought in" } else { "" });
                }
            }
        ["world", "ground", k] => {
            if let Ok(k) = k.parse::<u32>() {
                world_change(&mut ed, play, |l, _| l.ground = k % neopets_sim::level_edit::GROUNDS.len() as u32);
            }
        }
        // A dome 1 to 3, or a disc world whose sky the world takes (part 52).
        ["world", "sky", k] => {
            if let Ok(k) = k.parse::<u32>() {
                world_change(&mut ed, play, |l, _| l.sky = k.max(1));
            }
        }
        // The world's sun or ambient light (part 52), as the file writes them; `off` for none.
        ["world", which @ ("sun" | "ambient"), rest @ ..] => {
            let text = rest.join(" ");
            let sun = *which == "sun";
            match (text.as_str(), neopets_sim::level_edit::world_light_from_text(&format!("{which} {text}"))) {
                ("off", _) => world_change(&mut ed, play, |l, _| if sun { l.sun = None } else { l.ambient = None }),
                (_, Ok((s, a))) => world_change(&mut ed, play, |l, _| if sun { l.sun = s } else { l.ambient = a }),
                (_, Err(e)) => println!("script: world {which}: {e}"),
            }
        }
        ["world", "name", rest @ ..] => {
            let name = rest.join(" ");
            world_change(&mut ed, play, |l, _| l.name = name);
        }
        ["world", "start"] => {
            let (at, yaw) = spot_ahead(&ed, play, cam_t, None);
            world_change(&mut ed, play, |_, s| *s = Some(Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [1.0; 3] }));
        }
        ["event", rest @ ..] => event_test(&mut ed, play, cam_t, rest),
        // Conversations: `talk new` (for the picked character), and on the picked one `talk add` (a line), `talk del K`
        // and `talk line K WORDS` (line K, from 1 in the list, typed as the file has it), as the Talk section's.
        ["talk", "new"] => new_talk(&mut ed, play, cam_t, &win),
        ["talk", "add"] => {
            talk_add_line(&mut ed, play);
        }
        ["talk", "del", k] => {
            if let Ok(k) = k.parse::<usize>() {
                talk_del_line(&mut ed, play, k.saturating_sub(1));
            }
        }
        ["talk", "line", k, _, ..] => {
            if let Ok(k) = k.parse::<usize>() {
                let rest = act.trim_start().splitn(4, char::is_whitespace).nth(3).unwrap_or("").to_string();
                if let Err(e) = talk_set_line(&mut ed, play, k.saturating_sub(1), &rest) {
                    println!("script: {e}");
                }
            }
        }
        // Quests made of steps (part 49): `quest new`, and on the picked one `quest add` (a step), `quest del K` and
        // `quest step K WORDS` (step K, from 1 in the list, typed as the file has it), as the Quest section's; its
        // name, side, about and rewards are its Settings line (`settings WORDS`).
        ["quest", "new"] => new_quest(&mut ed, play, cam_t),
        ["quest", "add"] => {
            quest_add_step(&mut ed, play);
        }
        ["quest", "del", k] => {
            if let Ok(k) = k.parse::<usize>() {
                quest_del_step(&mut ed, play, k.saturating_sub(1));
            }
        }
        ["quest", "step", k, _, ..] => {
            if let Ok(k) = k.parse::<usize>() {
                let rest = act.trim_start().splitn(4, char::is_whitespace).nth(3).unwrap_or("").to_string();
                if let Err(e) = quest_set_step(&mut ed, play, k.saturating_sub(1), &rest) {
                    println!("script: {e}");
                }
            }
        }
        // Walking paths: `path new`, and on the picked one `path look k`, `path width w`, `path loop`, `path add`
        // (after the picked point) and `path del` (the picked point); `pick id` and `pick id k` (a path's point k);
        // `walks` (the Character section's button), `name WORDS` (rename the picked thing), `world music` (the next).
        ["path", "new"] => new_path(&mut ed, play, cam_t),
        ["path", "look", k] => {
            if let Ok(k) = k.parse::<u32>() {
                path_change(&mut ed, play, |x| x.look = k % neopets_sim::level_edit::PATH_LOOKS.len() as u32);
            }
        }
        ["path", "width", w] => {
            if let Ok(w) = w.parse::<f32>() {
                let (lo, hi) = neopets_sim::level_edit::PATH_WIDTH;
                path_change(&mut ed, play, |x| x.width = w.clamp(lo, hi));
            }
        }
        ["path", "loop"] => path_change(&mut ed, play, |x| x.closed = !x.closed),
        ["path", "add"] => path_add_point(&mut ed, play),
        ["path", "del"] => {
            if let Some(Sel::PathPoint(id, k)) = ed.selected {
                path_remove_point(&mut ed, play, id, k);
            }
        }
        ["pick", id] => {
            if let Ok(id) = id.parse::<u32>() {
                ed.pick_only(Sel::Piece(id));
            }
        }
        // Another picked with what is picked (the first stays the main one), as Ctrl+click.
        ["pick", "also", id] => {
            if let Ok(id) = id.parse::<u32>() {
                if !ed.is_picked(Sel::Piece(id)) {
                    ed.also.push(Sel::Piece(id));
                }
            }
        }
        // Report 405: the level's own placed object N or scenery piece T L P picked (or picked with what is picked).
        ["pick", "object", n] => {
            if let Ok(n) = n.parse::<u32>() {
                ed.pick_only(Sel::Object(n));
            }
        }
        ["pick", "scenery", t, l, p] => {
            if let (Ok(tree), Ok(leaf), Ok(piece)) = (t.parse(), l.parse(), p.parse()) {
                ed.pick_only(Sel::Scenery(SceneryKey { tree, leaf, piece }));
            }
        }
        ["pick", "also", "object", n] => {
            if let Ok(n) = n.parse::<u32>() {
                if !ed.is_picked(Sel::Object(n)) {
                    ed.also.push(Sel::Object(n));
                }
            }
        }
        ["pick", "also", "scenery", t, l, p] => {
            if let (Ok(tree), Ok(leaf), Ok(piece)) = (t.parse(), l.parse(), p.parse()) {
                let s = Sel::Scenery(SceneryKey { tree, leaf, piece });
                if !ed.is_picked(s) {
                    ed.also.push(s);
                }
            }
        }
        ["pick", id, k] => {
            if let (Ok(id), Ok(k)) = (id.parse::<u32>(), k.parse::<usize>()) {
                ed.pick_only(Sel::PathPoint(id, k));
            }
        }
        // Part 64: the File menu's Save, Save as, Revert to saved and Open, a saved version brought back, and the
        // versions and the mark printed.
        ["file", "save"] => file_save(&mut ed),
        ["file", "saveas"] => file_save_as(&mut ed, play),
        ["file", "revert"] => file_revert(&mut ed, play),
        ["file", "open", n] => match n.parse::<u32>() {
            Ok(n) => open_world(&mut ed, play, n),
            Err(_) => println!("script: file open WORLD"),
        },
        ["file", "versions"] => {
            let all = versions(ed.pack);
            println!("script: versions of {}: {} | unsaved {}", ed.pack, all.len(), if ed.unsaved { "yes" } else { "no" });
            for (k, v) in all.iter().enumerate() {
                println!("script: version {k}: {} | {}", if v.saved { "saved" } else { "opened" }, v.file.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned()));
            }
        }
        ["file", "version", k] => match k.parse::<usize>().ok().and_then(|k| versions(ed.pack).into_iter().nth(k)) {
            Some(v) => version_load(&mut ed, play, &v.file),
            None => println!("script: file version K: there is no version {k}"),
        },
        // Report 405: the Inspector's Favourite button pressed, and the Model section's facts printed.
        ["favourite"] => match ed.selected.and_then(|s| ed.thing_of(play, s)) {
            Some(t) => ed.favourite_ask = Some(t),
            None => println!("script: favourite: pick a model, scenery piece, character or item first"),
        },
        ["model", "print"] => match ed.selected.and_then(|s| ed.thing_of(play, s).map(|t| (s, t))) {
            Some((s, t)) => {
                let size = ed.size_of(play, s).map_or_else(|| "-".to_string(), |v| format!("{:.1} {:.1} {:.1}", v.x, v.y, v.z));
                let kit = ed.kit_kind_of(&t).map_or("none", |k| k.word());
                println!("script: model: {} | from {} | size {size} | kit {kit} | favourite {}", win.thing_name(&t), ui::thing_from(&win, &t, s), if win.is_favourite(&t) { "yes" } else { "no" });
            }
            None => println!("script: model: nothing picked that is a model, scenery piece, character or item"),
        },
        ["walks"] => ui::next_walk(&mut ed, play, false),
        // Part 51: this world put in the user's campaign, as one of its worlds or where its new game starts; its map
        // picture taken in play.
        ["campaign", "start"] => campaign_here(&mut ed, true),
        ["campaign", "world"] => campaign_here(&mut ed, false),
        ["map", "picture"] => map_picture(&mut ed),
        ["play"] => ed.go_play = true,
        // Play here (where the camera looks) and Play from this point (part 37).
        ["play", "here"] => {
            let (at, yaw) = spot_ahead(&ed, play, cam_t, None);
            ed.play_from = Some(PlayFrom::At(at, yaw));
            ed.go_play = true;
        }
        ["play", "point", id] => match id.parse::<u32>().ok().filter(|id| matches!(ed.edits.pieces.get(id), Some(Piece::Point(_)))) {
            Some(id) => {
                ed.play_from = Some(PlayFrom::Point(id));
                ed.go_play = true;
            }
            None => ed.say(format!("{id} isn't an entry point of this level")),
        },
        // Part 70: Play from a spot and heading (degrees about +y from +z), as Play here plays from where the camera
        // looks (the live link's play at).
        ["play", "at", x, y, z, rest @ ..] => match (x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>(), rest.first().map_or(Ok(0.0), |t| t.parse::<f32>())) {
            (Ok(x), Ok(y), Ok(z), Ok(yaw)) if rest.len() <= 1 => {
                ed.play_from = Some(PlayFrom::At([x, y, z], yaw));
                ed.go_play = true;
            }
            _ => println!("script: play at X Y Z [YAW]"),
        },
        ["world", "open", n] => {
            if let Ok(n) = n.parse::<u32>() {
                play.enter_user_world(n, None);
                ed.reopen = true;
            }
        }
        ["world", "music"] => ui::next_music(&mut ed, play, &win, false),
        ["name", rest @ ..] => {
            if let Some(Sel::Piece(id) | Sel::PathPoint(id, _)) = ed.selected {
                let name = rest.join(" ");
                ed.change(play, |e| {
                    e.names.insert(id, name);
                });
            }
        }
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
            ["copy"] => duplicate(&mut ed, play),
            // The clipboard, prefabs and world files (part 33).
            ["clip", "copy"] => clip_copy(&mut ed, play, false),
            ["clip", "cut"] => clip_copy(&mut ed, play, true),
            ["clip", "paste", rest @ ..] => {
                let v: Vec<f32> = rest.iter().filter_map(|w| w.parse().ok()).collect();
                let new = clip_paste(&mut ed, play, (v.len() == 3).then(|| Vec3::new(v[0], v[1], v[2])));
                println!("script: pasted {new:?} into world {}", ed.pack);
            }
            ["clip", "print"] => {
                for l in std::fs::read_to_string(clip_path()).unwrap_or_default().lines() {
                    println!("script: clip: {l}");
                }
            }
            ["prefab", "save", rest @ ..] => {
                let name = rest.join(" ");
                if let Some(f) = prefab_save(&mut ed, play, (!name.is_empty()).then_some(name.as_str())) {
                    println!("script: prefab saved to {}", f.display());
                }
            }
            ["prefab", "place", rest @ ..] if rest.len() >= 4 => {
                let (name, at) = rest.split_at(rest.len() - 3);
                let v: Vec<f32> = at.iter().filter_map(|w| w.parse().ok()).collect();
                if v.len() == 3 {
                    let file = prefab_folder().join(format!("{}.txt", name.join(" ")));
                    let new = prefab_place(&mut ed, play, &file, [v[0], v[1], v[2]]);
                    println!("script: prefab {} put {new:?} into world {}", name.join(" "), ed.pack);
                }
            }
            // Part 80: `template place NAME X Y Z`, one of the templates (`templates::files`) put in with its blanks'
            // defaults, as a double-click in the Project panel's Templates folder puts one in.
            ["template", "place", rest @ ..] if rest.len() >= 4 => {
                let (name, at) = rest.split_at(rest.len() - 3);
                let v: Vec<f32> = at.iter().filter_map(|w| w.parse().ok()).collect();
                let name = name.join(" ");
                match crate::templates::files().into_iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                    Some((_, file)) if v.len() == 3 => {
                        let new = prefab_place(&mut ed, play, &file, [v[0], v[1], v[2]]);
                        println!("script: template {name} put {new:?} into world {}", ed.pack);
                    }
                    Some(_) => println!("script: template place NAME X Y Z"),
                    None => println!("script: template {name}: there's no template of that name (--level-templates lists them)"),
                }
            }
            ["world", "export"] => {
                if let Some(f) = world_export(&mut ed) {
                    println!("script: world {} exported to {}", ed.pack, f.display());
                }
            }
            ["world", "import", rest @ ..] => {
                let name = rest.join(" ");
                let file = if name.ends_with(".world") { PathBuf::from(&name) } else { world_folder().join(format!("{name}.world")) };
                if let Some(p) = world_import(&mut ed, play, &file) {
                    println!("script: {} brought in as world {p}", file.display());
                }
            }
            ["active", v] => set_active(&mut ed, play, *v == "on"),
            ["reset"] => reset_to_level(&mut ed, play),
            ["shift"] => ed.test_shift = !ed.test_shift,
            ["tool", t] => {
                ed.tool = match *t {
                    "hand" => Tool::Hand,
                    "rotate" => Tool::Rotate,
                    "scale" => Tool::Scale,
                    _ => Tool::Move,
                }
            }
            ["local"] => space(&mut ed),
            ["pivot"] => pivot_toggle(&mut ed),
            ["focus"] => focus(&mut ed, play, &mut dev),
            ["help"] => ed.help = !ed.help,
            ["move", dx, dy] => {
                if let (Ok(dx), Ok(dy), Some(c)) = (dx.parse::<f32>(), dy.parse::<f32>(), ed.test_cursor) {
                    ed.test_cursor = Some(c + Vec2::new(dx, dy) / ui.size.max(Vec2::ONE));
                }
            }
            ["grab", h] => match ed.frame(play, camera, at).and_then(|f| grab_point(&f, ed.tool, h, camera, at)) {
                Some(s) => ed.test_cursor = Some(s / ui.size.max(Vec2::ONE)),
                None => info!("NEOPETS_EDITOR_TEST: no handle {h} to grab"),
            },
            ["floor"] => {
                if let Some(sel) = ed.selected {
                    to_floor(&mut ed, play, sel);
                }
            }
            // The grid (part 29): its step, drawn or not, snapping or not, the turns' step.
            ["grid", "on" | "off"] => ed.grid.shown = act.ends_with("on"),
            ["grid", v] => {
                if let Some(v) = v.parse::<f32>().ok().filter(|v| (0.01..=100.0).contains(v)) {
                    ed.grid.step = v;
                }
            }
            ["snap", v] => ed.grid.snap = *v == "on",
            // Part 56: the picked kit piece snapped to the kit pieces near it now; kit snapping on or off.
            ["kit", "snap"] => kit_snap_picked(&mut ed, play),
            ["kit", "snap", v @ ("on" | "off")] => ed.kit_free = *v == "off",
            ["angle", v] => {
                if let Some(v) = v.parse::<f32>().ok().filter(|v| (1.0..=180.0).contains(v)) {
                    ed.grid.angle = v;
                }
            }
            ["quarter", way] => quarter_turn(&mut ed, play, if *way == "left" { -90.0 } else { 90.0 }),
            ["align", k] | ["spread", k] => {
                let k = match *k {
                    "x" => 0,
                    "y" => 1,
                    _ => 2,
                };
                if act.starts_with("align") {
                    align_picked(&mut ed, play, k);
                } else {
                    spread_picked(&mut ed, play, k);
                }
            }
            ["copies", rest @ ..] => {
                if let Err(e) = array_copies(&mut ed, play, &rest.join(" ")) {
                    ed.say(e);
                }
            }
            ["measure"] => measure_toggle(&mut ed),
            ["measure", "say"] => println!("script: {}", ed.measure.and_then(|(a, b)| Some(measure_text(a, b?))).unwrap_or_else(|| "nothing measured".into())),
            // Several picked: every one's field K set to V (the Inspector's typing with more than one picked).
            ["fields", k, v] => {
                if let (Ok(k), Ok(v)) = (k.parse::<usize>(), v.parse::<f32>()) {
                    ui::set_field_all(&mut ed, play, Field::ALL[k.min(8)], v);
                }
            }
            ["hidden"] => toggle_hidden(&mut ed, play),
            ["undo"] => {
                ed.undo_step(play);
            }
            // Part 67: the undo and redo steps there are, and the level's pieces now.
            ["history"] => {
                let ids: Vec<String> = ed.edits.pieces.keys().map(u32::to_string).collect();
                println!("script: history undo {} redo {} | pieces {}", ed.undo.len(), ed.redo.len(), ids.join(" "));
            }
            ["redo"] => {
                ed.redo_step(play);
            }
            // The picked added model's or scenery copy's Solid (the Inspector's Model section), or its next.
            ["solid", w @ ("own" | "box" | "off")] => {
                if let Some(c) = neopets_sim::level_edit::Collide::from_word(w) {
                    ui::set_solid(&mut ed, play, c);
                }
            }
            ["solid", "next"] => ui::next_solid(&mut ed, play, false),
            _ => {}
        }
        ed.test_log(play, &act);
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = ed.test_shift || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    // A drag, a click or a box ends on the button's release wherever the mouse is (over a panel, or off the window).
    if mouse.just_released(MouseButton::Left) {
        // A stroke of the plant brush: one undo step, if a plant came or went; the world takes the plants now.
        if let Some(s) = ed.plant_stroke.take() {
            if ed.edits != s.before {
                ed.undo.push(s.before);
                ed.redo.clear();
                ed.apply(play);
                ed.save_now();
            } else {
                ed.edits = s.before;
            }
        }
        // A stroke of the texture brush (part 40): one undo step, if it painted.
        if let Some(before) = ed.texture_stroke.take() {
            if ed.edits != before {
                ed.undo.push(before);
                ed.redo.clear();
                ed.save_now();
            } else {
                ed.edits = before;
            }
        }
        // A stroke: one undo step, if it changed the ground.
        if let Some(s) = ed.stroke.take() {
            if ed.edits != s.before {
                ed.undo.push(s.before);
                ed.redo.clear();
                ed.save_now();
            } else {
                ed.edits = s.before;
            }
        }
        if let Some(drag) = ed.drag.take() {
            if drag.moved && ed.edits != drag.before {
                ed.undo.push(drag.before);
                ed.redo.clear();
                ed.apply(play);
                ed.save_now();
            } else {
                // A click without a move changed nothing.
                ed.edits = drag.before;
                ed.apply(play);
            }
        }
        if let Some((_, under)) = ed.press.take() {
            match ed.marquee.take() {
                Some((a, b)) => {
                    let drawn: Vec<Sel> = roots.iter().filter(|(r, _)| r.0 == ed.pack).map(|(r, _)| Sel::Object(r.1 as u32)).collect();
                    box_select(&mut ed, play, camera, at, drawn, a, b, shift, ctrl);
                }
                None => click_select(&mut ed, under, shift || ctrl),
            }
        }
    }
    // The panels have the mouse, or the camera has the button (`ui::editor_view`).
    if (ui.over.is_some() && ed.drag.is_none() && ed.press.is_none()) || ui.busy {
        ed.hover = None;
        return;
    }
    let Some(cursor) = ui.cursor else { return };
    let Ok(ray) = camera.viewport_to_world(at, cursor) else { return };
    let (o, d) = (ray.origin, *ray.direction);
    // Stamping (part 44): the Project's clicks in the view place its thing (`level_add`); nothing is picked.
    if ed.stamping {
        ed.hover = None;
        return;
    }
    // The measuring tool (M, part 29): a click sets its first end on what is under the mouse, the next its second
    // (the line follows the mouse between), a third starts again. Nothing is picked while it is on.
    if ed.measuring {
        let p = floor_point(&ed, play, o, d);
        ed.measure_hover = p;
        if mouse.just_pressed(MouseButton::Left) && !mouse.pressed(MouseButton::Right) {
            if let Some(p) = p {
                match ed.measure {
                    Some((a, None)) => {
                        ed.measure = Some((a, Some(p)));
                        ed.say(measure_text(a, p));
                    }
                    _ => ed.measure = Some((p, None)),
                }
            }
        }
        return;
    }
    // Sculpting (T, part 32): the brush on the land under the mouse; a press starts a stroke, and each frame it is
    // held the brush touches the ground there. Nothing is picked while it is on.
    if ed.sculpt.on {
        if !ed.can_sculpt() {
            ed.sculpt.on = false;
            return;
        }
        let p = land_point(play, o, d);
        ed.sculpt_hover = p;
        if mouse.just_pressed(MouseButton::Left) && !mouse.pressed(MouseButton::Right) {
            if let Some(p) = p {
                let level = ed.edits.terrain.as_ref().map_or(0.0, |t| t.height(p.x, p.z));
                ed.stroke = Some(Stroke { before: ed.edits.clone(), level });
            }
        }
        if mouse.pressed(MouseButton::Left) {
            if let (Some(level), Some(p)) = (ed.stroke.as_ref().map(|s| s.level), p) {
                if ed.dab(p.x, p.z, time.delta_secs().min(0.1), shift, level) {
                    ed.apply(play);
                }
            }
        }
        return;
    }
    // Painting textures (L, part 40): the brush on the land under the mouse; a press starts a stroke (one undo step),
    // and each frame it is held the brush paints there (Shift: takes its look away). Nothing is picked while it is on.
    if ed.texturing.on {
        if !ed.can_sculpt() {
            ed.texturing.on = false;
            return;
        }
        let p = land_point(play, o, d);
        ed.texture_hover = p;
        if mouse.just_pressed(MouseButton::Left) && !mouse.pressed(MouseButton::Right) && p.is_some() {
            ed.texture_stroke = Some(ed.edits.clone());
        }
        if mouse.pressed(MouseButton::Left) && ed.texture_stroke.is_some() {
            if let Some(p) = p {
                if ed.texture_dab(p.x, p.z, time.delta_secs().min(0.1), shift) {
                    ed.apply(play);
                }
            }
        }
        return;
    }
    // Painting plants (B, part 36): the brush on the ground under the mouse; a press starts a stroke, and each frame it
    // is held the brush dabs there (Shift: takes the brush's plants away). The world takes the plants a few times a
    // second while it goes on, and at its end. Nothing is picked while it is on.
    if ed.planting.on {
        let p = brush_point(&ed, play, o, d);
        ed.plant_hover = p;
        if mouse.just_pressed(MouseButton::Left) && !mouse.pressed(MouseButton::Right) && p.is_some() {
            ed.plant_stroke = Some(PlantStroke { before: ed.edits.clone(), since: 0.0 });
        }
        if mouse.pressed(MouseButton::Left) && ed.plant_stroke.is_some() {
            if let Some(p) = p {
                ed.plant_seed = ed.plant_seed.wrapping_add(1);
                let seed = ed.plant_seed;
                let changed = ed.plant_dab(play, p, shift, seed);
                let due = ed.plant_stroke.as_mut().is_some_and(|s| {
                    s.since += time.delta_secs();
                    changed && s.since > 0.25
                });
                if due {
                    ed.apply(play);
                    if let Some(s) = ed.plant_stroke.as_mut() {
                        s.since = 0.0;
                    }
                }
            }
        }
        return;
    }
    // The handle under the mouse (none while a drag holds one or a press may draw a box, or the right button flies
    // the camera).
    let frame = ed.frame(play, camera, at);
    let under = if ed.drag.is_some() || ed.press.is_some() || mouse.pressed(MouseButton::Right) { None } else { frame.as_ref().and_then(|f| handle_at(f, ed.tool, cursor, camera, at)) };
    if ed.drag.is_none() {
        ed.hover = under.map(|(h, _)| h);
    }
    if mouse.just_pressed(MouseButton::Left) {
        // A handle of the picked thing, before anything behind it.
        if let (Some((handle, tangent)), Some(f), Some(sel)) = (under, frame, ed.selected) {
            let Some(start) = ed.place_of(play, sel) else { return };
            let grab = match handle {
                Grip::Axis(k) | Grip::Size(k) => Vec3::new(line_param(f.o, f.axes[k], o, d).unwrap_or(0.0), 0.0, 0.0),
                Grip::Plane(k) => {
                    let denom = d.dot(f.axes[k]);
                    if denom.abs() < 1e-4 {
                        return;
                    }
                    o + d * ((f.o - o).dot(f.axes[k]) / denom)
                }
                Grip::Ring(_) | Grip::SizeAll => f.o,
            };
            // What the Scene view can't move (part 43: hidden or locked there) stays where it is.
            let others = ed.others(play, sel).into_iter().filter(|(s, _)| ed.movable(*s)).collect();
            ed.drag = Some(Drag { sel, before: ed.edits.clone(), start, others, handle, on_handle: true, frame: f, grab, cursor0: cursor, tangent, moved: false });
            return;
        }
        // The nearest of the user's solids and the level's drawn placed objects under the cursor.
        let mut best: Option<(f32, Sel)> = None;
        fn take(best: &mut Option<(f32, Sel)>, t: f32, s: Sel) {
            if best.is_none_or(|(b, _)| t < b) {
                *best = Some((t, s));
            }
        }
        for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| ed.pickable(**id)) {
            let boxes = match p {
                Piece::Solid(s) => s.boxes(),
                // A user's world's rock, by its blocks.
                Piece::Hill(h) if h.is_rock() => rock_boxes_of(h, play),
                _ => continue,
            };
            for b in boxes {
                if let Some(t) = ray_box(o, d, &b) {
                    take(&mut best, t, Sel::Piece(*id));
                }
            }
        }
        // The level's placed objects and the added models, by their drawn triangles.
        let rooted = roots.iter().filter(|(r, _)| r.0 == ed.pack).map(|(r, c)| (Sel::Object(r.1 as u32), c)).chain(added_roots.iter().filter(|(r, _)| r.0 == ed.pack && ed.pickable(r.1)).map(|(r, c)| (Sel::Piece(r.1), c)));
        for (sel, children) in rooted {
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
                        take(&mut best, (world - o).length(), sel);
                    }
                }
            }
        }
        // The added characters and item pickups, by their boxes (hidden ones only while shown).
        for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| ed.pickable(**id)) {
            let Piece::Added(a) = p else { continue };
            if matches!(a.thing, Thing::Model { .. }) || (a.hidden && !ed.show_hidden) {
                continue;
            }
            let (m, lo, hi) = ed.added_box(a);
            let from = m.inverse();
            if let Some(t) = ray_aabb(from.transform_point3(o), from.transform_vector3(d), lo, hi) {
                take(&mut best, t, Sel::Piece(*id));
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
        // A walking path where the ray meets its strip (taken as a little nearer than the ground it lies on).
        for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| ed.pickable(**id)) {
            let Piece::Path(x) = p else { continue };
            if d.y.abs() < 1e-4 {
                continue;
            }
            for w in x.curve(0.5).windows(2) {
                let (a, b) = (Vec3::from(w[0]), Vec3::from(w[1]));
                let t = ((a.y + b.y) / 2.0 + 0.05 - o.y) / d.y;
                if t <= 0.0 {
                    continue;
                }
                let hit = o + d * t;
                if segment_distance(Vec2::new(hit.x, hit.z), Vec2::new(a.x, a.z), Vec2::new(b.x, b.z)) <= x.width / 2.0 {
                    take(&mut best, (t - 0.3).max(0.0), Sel::Piece(*id));
                    break;
                }
            }
        }
        // An event area by its outline (as Unity draws a trigger): a press within a few pixels of one of its edges
        // picks it; inside it, the press goes through to what is there.
        let mut edge: Option<(f32, Sel)> = None;
        for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| ed.pickable(**id)) {
            for (a, b) in piece_edges(p, play) {
                let (Ok(sa), Ok(sb)) = (camera.world_to_viewport(at, a), camera.world_to_viewport(at, b)) else { continue };
                let ahead = at.forward().as_vec3();
                if (a - at.translation()).dot(ahead) <= 0.1 || (b - at.translation()).dot(ahead) <= 0.1 {
                    continue;
                }
                let dist = segment_distance(cursor, sa, sb);
                if dist < 6.0 && edge.is_none_or(|(x, _)| dist < x) {
                    edge = Some((dist, Sel::Piece(*id)));
                }
            }
        }
        // The picked path's points, by their squares (drawn over everything).
        if let Some((pid, _, x)) = picked_path(&ed).filter(|(pid, ..)| ed.pickable(*pid)) {
            let ahead = at.forward().as_vec3();
            for (k, q) in x.world_points().into_iter().enumerate() {
                let q = Vec3::from(q);
                if (q - at.translation()).dot(ahead) <= 0.1 {
                    continue;
                }
                let Ok(sq) = camera.world_to_viewport(at, q) else { continue };
                let dist = (sq - cursor).length();
                if dist < 9.0 && edge.is_none_or(|(e, _)| dist <= e + 3.0) {
                    edge = Some((dist, Sel::PathPoint(pid, k)));
                }
            }
        }
        if let Some((_, s)) = edge {
            best = Some((0.0, s));
        }
        ed.press = Some((cursor, best.map(|(_, s)| s)));
        return;
    }
    if mouse.pressed(MouseButton::Left) {
        // A box dragged out from the press picks what is in it, as in Unity.
        if let Some((start, _)) = ed.press {
            if ed.marquee.is_some() || (cursor - start).length() > 4.0 {
                ed.marquee = Some((start, cursor));
            }
            return;
        }
        let Some(drag) = ed.drag.as_ref() else { return };
        // Nothing changes until the mouse has moved a few pixels (a click picks).
        if !drag.moved && (cursor - drag.cursor0).length() < 3.0 {
            return;
        }
        let f = drag.frame;
        // Snapped to the grid (part 29) when it snaps without Ctrl, or with Ctrl when it doesn't.
        let snapping = ed.grid.snap != ctrl;
        let (step, angle) = (ed.grid.step, ed.grid.angle);
        let start = Vec3::from(drag.start.at);
        let along = |axis: Vec3, t: f32| if snapping { grid_move(start, axis, t, step) } else { tidy(t, false, step) };
        // The change, as a matrix the others are carried by, or as sizes along each one's own axes.
        let (mut moved, mut sized) = (Mat4::IDENTITY, None);
        match drag.handle {
            Grip::Axis(k) => {
                let Some(t) = line_param(f.o, f.axes[k], o, d) else { return };
                moved = Mat4::from_translation(f.axes[k] * along(f.axes[k], t - drag.grab.x));
            }
            Grip::Plane(k) => {
                let n = f.axes[k];
                let denom = d.dot(n);
                if denom.abs() < 1e-4 {
                    return;
                }
                let t = (drag.grab - o).dot(n) / denom;
                if t <= 0.0 {
                    return;
                }
                let delta = o + d * t - drag.grab;
                let (u, v) = (f.axes[(k + 1) % 3], f.axes[(k + 2) % 3]);
                moved = Mat4::from_translation(u * along(u, delta.dot(u)) + v * along(v, delta.dot(v)));
            }
            Grip::Ring(k) => {
                // Along the ring's way round where it was grabbed: its radius on the screen is a radian.
                let turned = ((cursor - drag.cursor0).dot(drag.tangent) / (f.len * f.px)).to_degrees();
                let degrees = if snapping { snap(turned, angle) } else { (turned * 10.0).round() / 10.0 };
                moved = Mat4::from_translation(f.o) * Mat4::from_axis_angle(f.axes[k], degrees.to_radians()) * Mat4::from_translation(-f.o);
            }
            Grip::Size(k) => {
                let Some(t) = line_param(f.o, f.axes[k], o, d) else { return };
                let mut by = [1.0; 3];
                by[k] = tidy(1.0 + (t - drag.grab.x) / f.len, snapping, 0.1).max(0.01);
                sized = Some(by);
            }
            Grip::SizeAll => {
                // Right or up grows it; 180 pixels doubles it.
                let m = cursor - drag.cursor0;
                sized = Some([tidy(1.0 + (m.x - m.y) / 180.0, snapping, 0.1).max(0.01); 3]);
            }
        }
        let change = |q: &Place| match sized {
            // Sized about the handles' middle along the main thing's own axes: each thing keeps its turn, grows
            // along its own axes and moves out from (or in to) the middle.
            Some(by) if by == [1.0; 3] => *q,
            Some(by) => {
                let mut q = *q;
                let from = Vec3::from(q.at) - f.o;
                let at = f.o + (0..3).map(|k| f.axes[k] * by[k] * from.dot(f.axes[k])).sum::<Vec3>();
                q.at = at.to_array().map(|v| (v * 1000.0).round() / 1000.0);
                for k in 0..3 {
                    q.size[k] = ((q.size[k] * by[k]).max(0.05) * 1000.0).round() / 1000.0;
                }
                q
            }
            // A move keeps the numbers it didn't change exactly as they were.
            None if moved.x_axis == Vec4::X && moved.y_axis == Vec4::Y && moved.z_axis == Vec4::Z => {
                let mut q = *q;
                let by = moved.w_axis.truncate().to_array();
                // The numbers moved are kept to thousandths (a grid's steps add up exactly).
                for k in 0..3 {
                    if by[k] != 0.0 {
                        q.at[k] = ((q.at[k] + by[k]) * 1000.0).round() / 1000.0;
                    }
                }
                q
            }
            None => carried(q, moved),
        };
        let p = change(&drag.start);
        let others: Vec<(Sel, Place)> = drag.others.iter().map(|(s, q)| (*s, change(q))).collect();
        let sel = drag.sel;
        // Part 56: a kit piece moved (not turned or sized) snaps to the kit pieces near it (this build's own snapping):
        // it and the others picked with it move on so that its nearest snap point meets one of theirs.
        let (p, others) = match (sel, sized, drag.handle) {
            (Sel::Piece(id), None, Grip::Axis(_) | Grip::Plane(_)) => {
                let except: Vec<u32> = std::iter::once(id).chain(others.iter().filter_map(|(s, _)| if let Sel::Piece(i) = s { Some(*i) } else { None })).collect();
                match ed.kit_snapped(id, p, &except) {
                    (q, Some(d)) => (q, others.into_iter().map(|(s, o)| (s, shifted(o, d))).collect()),
                    (q, None) => (q, others),
                }
            }
            _ => (p, others),
        };
        if p == drag.start && !drag.moved {
            return;
        }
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
        if play.edit_pack() == ed.pack {
            play.world.apply_edits(&e);
        }
        // The added characters and items follow (the game is paused).
        play.sync_added();
    }
}

/// Where a line from the camera first meets the floor (the ground, a solid, a rock) within 300, its x and z on the
/// grid while it snaps.
fn floor_point(ed: &Editor, play: &crate::play::Play, o: Vec3, d: Vec3) -> Option<Vec3> {
    let p = (1..=1200).map(|k| o + d * k as f32 * 0.25).find_map(|p| ed.floor_under(play, p.x, p.z, p.y + 0.25, None).filter(|h| p.y <= h + 0.25).map(|h| Vec3::new(p.x, h, p.z)))?;
    Some(if ed.grid.snap { Vec3::new(snap(p.x, ed.grid.step), p.y, snap(p.z, ed.grid.step)) } else { p })
}

/// The handle under a point of the screen, and for a ring its way round there (as its angle grows).
fn handle_at(f: &Frame, tool: Tool, cursor: Vec2, camera: &Camera, cam: &GlobalTransform) -> Option<(Grip, Vec2)> {
    let screen = |p: Vec3| camera.world_to_viewport(cam, p).ok();
    let o = screen(f.o)?;
    let mut best: Option<(f32, Grip, Vec2)> = None;
    fn take(best: &mut Option<(f32, Grip, Vec2)>, d: f32, h: Grip, t: Vec2) {
        if best.is_none_or(|(b, ..)| d < b) {
            *best = Some((d, h, t));
        }
    }
    match tool {
        Tool::Move => {
            for k in 0..3 {
                let corners = plane_corners(f, k, cam.translation()).map(screen);
                if let [Some(a), Some(b), Some(c), Some(e)] = corners {
                    // An arrow right under the mouse goes before a square behind it.
                    if in_quad(cursor, [a, b, c, e]) {
                        take(&mut best, 3.0, Grip::Plane(k), Vec2::ZERO);
                    }
                }
                // An arrow seen end-on can't be held.
                let Some(tip) = screen(f.o + f.axes[k] * f.len) else { continue };
                if (tip - o).length() < 10.0 {
                    continue;
                }
                let d = segment_distance(cursor, o + (tip - o) * 0.15, tip);
                if d < 10.0 {
                    take(&mut best, d + 1.0, Grip::Axis(k), Vec2::ZERO);
                }
            }
        }
        Tool::Rotate => {
            for k in 0..3 {
                let (u, v) = (f.axes[(k + 1) % 3], f.axes[(k + 2) % 3]);
                let ring: Vec<Option<Vec2>> = (0..=64)
                    .map(|i| {
                        let a = i as f32 / 64.0 * std::f32::consts::TAU;
                        screen(f.o + (u * a.cos() + v * a.sin()) * f.len)
                    })
                    .collect();
                for w in ring.windows(2) {
                    let (Some(a), Some(b)) = (w[0], w[1]) else { continue };
                    let d = segment_distance(cursor, a, b);
                    if d < 8.0 {
                        // Where the ring is seen edge-on its way round is out from the middle.
                        let way = (b - a).try_normalize().unwrap_or_else(|| (a - o).perp().normalize_or_zero());
                        take(&mut best, d, Grip::Ring(k), way);
                    }
                }
            }
        }
        Tool::Hand => {}
        Tool::Scale => {
            if (cursor - o).length() < 12.0 {
                take(&mut best, 0.0, Grip::SizeAll, Vec2::ZERO);
            }
            for k in 0..3 {
                let Some(tip) = screen(f.o + f.axes[k] * f.len) else { continue };
                if (tip - o).length() < 10.0 {
                    continue;
                }
                let d = segment_distance(cursor, o + (tip - o) * 0.15, tip + (tip - o).normalize_or_zero() * 6.0);
                if d < 10.0 {
                    take(&mut best, d + 1.0, Grip::Size(k), Vec2::ZERO);
                }
            }
        }
    }
    best.map(|(_, h, t)| (h, t))
}

/// NEOPETS_EDITOR_TEST's `grab` (diagnostic): a point on a handle of the tool's, on the screen. `x`, `y` and `z`
/// name an arrow, ring or cube, `px`, `py` and `pz` a square and `all` the middle cube.
fn grab_point(f: &Frame, tool: Tool, name: &str, camera: &Camera, cam: &GlobalTransform) -> Option<Vec2> {
    let screen = |p: Vec3| camera.world_to_viewport(cam, p).ok();
    let k = match name.trim_start_matches('p') {
        "x" => 0,
        "y" => 1,
        _ => 2,
    };
    if name == "all" {
        return screen(f.o);
    }
    match tool {
        Tool::Move if name.starts_with('p') => {
            let c = plane_corners(f, k, cam.translation());
            screen((c[0] + c[2]) / 2.0)
        }
        Tool::Hand => None,
        Tool::Move => screen(f.o + f.axes[k] * f.len * 0.7),
        Tool::Scale => screen(f.o + f.axes[k] * f.len),
        // Between the other rings, on the side nearer the camera, where only this ring is under the mouse.
        Tool::Rotate => {
            let (u, v) = (f.axes[(k + 1) % 3], f.axes[(k + 2) % 3]);
            [45.0f32, 135.0, 225.0, 315.0]
                .iter()
                .map(|a| f.o + (u * a.to_radians().cos() + v * a.to_radians().sin()) * f.len)
                .filter(|p| screen(*p).is_some_and(|s| matches!(handle_at(f, tool, s, camera, cam), Some((Grip::Ring(j), _)) if j == k)))
                .min_by(|a, b| a.distance(cam.translation()).total_cmp(&b.distance(cam.translation())))
                .and_then(screen)
        }
    }
}

/// The navigation meshes' colours (part 42), one a mesh in turn, and how far from where the view looks they are drawn.
const NAV_COLOURS: [Color; 6] = [Color::srgb(0.2, 0.9, 1.0), Color::srgb(1.0, 0.85, 0.2), Color::srgb(1.0, 0.4, 0.9), Color::srgb(0.5, 1.0, 0.4), Color::srgb(1.0, 0.55, 0.25), Color::srgb(0.6, 0.6, 1.0)];
const NAV_REACH: f32 = 250.0;

/// A script's `nav` lines (part 42): the world's meshes, made first if they are being made; the meshes holding a
/// point; or the way between two points.
fn script_nav(play: &mut crate::play::Play, rest: &[&str]) -> String {
    use neopets_sim::navbuild;
    let num = |s: &str| s.parse::<f32>().ok();
    let w = &play.world;
    match rest {
        [] => {
            play.user_nav_step(Some(std::time::Duration::from_secs(120)));
            let w = &play.world;
            let tris: usize = w.navmeshes.iter().map(|m| m.len()).sum();
            if w.user_nav.active() {
                format!("nav of world {}: {}, made in {} ms{}", w.pack, w.user_nav.summary, w.user_nav.millis, if w.user_nav.ready() { "" } else { " (being made again)" })
            } else {
                format!("nav of world {}: {} meshes from the disc ({tris} triangles)", w.pack, w.navmeshes.len())
            }
        }
        ["at", x, z] => {
            let (Some(x), Some(z)) = (num(x), num(z)) else { return "nav at X Z".into() };
            let picked = navbuild::pick(&w.navmeshes, [x, 0.0, z]);
            let held: Vec<String> = w
                .navmeshes
                .iter()
                .enumerate()
                .filter_map(|(i, m)| m.first_holding([x, 0.0, z]).map(|t| format!("mesh {i} triangle {t} height {:.2}{}", navbuild::height_at(m, t, x, z), if picked == Some((i, t)) { " (a walker's pick)" } else { "" })))
                .collect();
            format!("nav at {x} {z}: {}", if held.is_empty() { "no mesh holds it".into() } else { held.join("; ") })
        }
        ["route", x0, z0, x1, z1] => {
            let (Some(x0), Some(z0), Some(x1), Some(z1)) = (num(x0), num(z0), num(x1), num(z1)) else { return "nav route X Z X Z".into() };
            let Some((i, a)) = navbuild::pick(&w.navmeshes, [x0, 0.0, z0]) else { return format!("nav route from {x0} {z0}: no ground mesh holds it") };
            let m = &w.navmeshes[i];
            let Some(b) = m.first_holding([x1, 0.0, z1]) else { return format!("nav route from {x0} {z0} to {x1} {z1}: mesh {i} doesn't reach it (no way)") };
            match navbuild::route_path(m, a, b) {
                Some(path) => {
                    let mut pts: Vec<[f32; 3]> = vec![[x0, 0.0, z0]];
                    pts.extend(path.iter().skip(1).take(path.len().saturating_sub(2)).map(|&t| m.centroid(t)));
                    pts.push([x1, 0.0, z1]);
                    let long: f32 = pts.windows(2).map(|p| (p[1][0] - p[0][0]).hypot(p[1][2] - p[0][2])).sum();
                    format!("nav route from {x0} {z0} to {x1} {z1}: mesh {i}, {} triangles, about {long:.0} long (straight {:.0})", path.len(), (x1 - x0).hypot(z1 - z0))
                }
                None => format!("nav route from {x0} {z0} to {x1} {z1}: mesh {i} has no way"),
            }
        }
        _ => "nav, nav on|off, nav at X Z, nav route X Z X Z, nav walkers".into(),
    }
}

/// The handles' lines: over everything, and thicker than the outlines.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct EditorHandles;

/// The handles' look (main.rs registers it).
pub fn handle_config() -> GizmoConfig {
    GizmoConfig { depth_bias: -1.0, line: GizmoLineConfig { width: 3.5, ..default() }, ..default() }
}

/// The outlines (the picked things in Unity's orange, the other solids faintly, hidden objects in red while shown),
/// the handles on the picked thing and the scene gizmo.
pub fn editor_draw(ed: Res<Editor>, play: Option<Res<PlayState>>, mut gizmos: Gizmos, mut handles: Gizmos<EditorHandles>, cameras: Query<(&Camera, &Transform), With<Orbit>>, eui: Res<ui::EditorUi>) {
    // The camera as it is this frame (report 384): the free camera moves its Transform in Update, and its GlobalTransform
    // is brought up to date only after, so drawn from that the scene gizmo was a frame behind and swung out of its
    // corner while the camera turned.
    let cameras: Vec<(&Camera, GlobalTransform)> = cameras.iter().map(|(c, t)| (c, GlobalTransform::from(*t))).collect();
    if !ed.open {
        return;
    }
    let Some(play) = play else { return };
    let play = &play.play;
    // The grid (part 29): flat at the main picked thing's height round it, else round where the view looks; every
    // tenth line brighter.
    if ed.grid.shown {
        let main = ed.selected.and_then(|s| ed.place_of(play, s)).map(|p| Vec3::from(p.at));
        let centre = main.or_else(|| {
            let (_, cam) = cameras.first()?;
            let c = cam.translation() + cam.forward().as_vec3() * ed.view_dist;
            Some(Vec3::new(c.x, ed.floor_under(play, c.x, c.z, cam.translation().y, None).unwrap_or(0.0), c.z))
        });
        if let Some(c) = centre {
            let g = ed.grid.step;
            let n = ((30.0 / g).ceil() as i32).clamp(4, 40);
            let (cx, cz) = ((c.x / g).round() as i32, (c.z / g).round() as i32);
            let y = c.y + 0.02;
            for i in -n..=n {
                for (k, along_x) in [(cx + i, false), (cz + i, true)] {
                    let color = if k % 10 == 0 { Color::srgba(1.0, 1.0, 1.0, 0.35) } else { Color::srgba(1.0, 1.0, 1.0, 0.12) };
                    let v = k as f32 * g;
                    let (lo, hi) = ((if along_x { cx } else { cz } - n) as f32 * g, (if along_x { cx } else { cz } + n) as f32 * g);
                    if along_x {
                        gizmos.line(Vec3::new(lo, y, v), Vec3::new(hi, y, v), color);
                    } else {
                        gizmos.line(Vec3::new(v, y, lo), Vec3::new(v, y, hi), color);
                    }
                }
            }
        }
    }
    // The navigation meshes (part 42): each mesh's triangles in a colour of its own, its edges (where walkers stop)
    // brighter, those near where the view looks.
    if ed.nav_shown {
        let look = cameras.first().map(|(_, cam)| cam.translation() + cam.forward().as_vec3() * ed.view_dist);
        for (i, m) in play.world.navmeshes.iter().enumerate() {
            let colour = NAV_COLOURS[i % NAV_COLOURS.len()];
            for (t, tri) in m.triangles.iter().enumerate() {
                let c = m.centroid(t);
                if look.is_some_and(|l| (c[0] - l.x).hypot(c[2] - l.z) > NAV_REACH) {
                    continue;
                }
                for k in 0..3 {
                    let n = m.neighbours[t][k];
                    if n >= 0 && n < t as i32 {
                        continue;
                    }
                    let (a, b) = (tri[k], tri[(k + 1) % 3]);
                    let (a, b) = (Vec3::new(a[0], a[1] + 0.08, a[2]), Vec3::new(b[0], b[1] + 0.08, b[2]));
                    gizmos.line(a, b, if n < 0 { colour } else { colour.with_alpha(0.3) });
                }
            }
        }
    }
    // The terrain brush (part 32): its edge and half its reach, on the land under the mouse; orange while sculpting.
    if let (true, Some(c), Some(land)) = (ed.sculpt.on, ed.sculpt_hover, play.world.flat_land()) {
        let colour = if ed.stroke.is_some() { Color::srgb(1.0, 0.6, 0.2) } else { Color::srgb(0.4, 0.85, 1.0) };
        for (r, a) in [(ed.sculpt.size, 1.0), (ed.sculpt.size * 0.5, 0.45)] {
            let ring: Vec<Vec3> = (0..=48)
                .map(|k| {
                    let (s, co) = (k as f32 / 48.0 * std::f32::consts::TAU).sin_cos();
                    let (x, z) = (c.x + r * co, c.z + r * s);
                    Vec3::new(x, land.height(x, z) + 0.08, z)
                })
                .collect();
            gizmos.linestrip(ring, colour.with_alpha(a));
        }
        gizmos.line(c, c + Vec3::Y * 0.8, colour);
    }
    // The texture brush (part 40): its edge and half its reach, on the land under the mouse; pink while painting.
    if let (true, Some(c), Some(land)) = (ed.texturing.on, ed.texture_hover, play.world.flat_land()) {
        let colour = if ed.texture_stroke.is_some() { Color::srgb(1.0, 0.45, 0.85) } else { Color::srgb(0.8, 0.55, 1.0) };
        for (r, a) in [(ed.texturing.size, 1.0), (ed.texturing.size * 0.5, 0.45)] {
            let ring: Vec<Vec3> = (0..=48)
                .map(|k| {
                    let (s, co) = (k as f32 / 48.0 * std::f32::consts::TAU).sin_cos();
                    let (x, z) = (c.x + r * co, c.z + r * s);
                    Vec3::new(x, land.height(x, z) + 0.08, z)
                })
                .collect();
            gizmos.linestrip(ring, colour.with_alpha(a));
        }
        gizmos.line(c, c + Vec3::Y * 0.8, colour);
    }
    // The plant brush (part 36): its edge on the ground under the mouse; green while painting, red with Shift.
    if let (true, Some(c)) = (ed.planting.on, ed.plant_hover) {
        let colour = if ed.plant_stroke.is_some() { Color::srgb(0.45, 1.0, 0.45) } else { Color::srgb(0.3, 0.8, 0.3) };
        let r = ed.planting.brush.radius;
        let ring: Vec<Vec3> = (0..=48)
            .map(|k| {
                let (s, co) = (k as f32 / 48.0 * std::f32::consts::TAU).sin_cos();
                let (x, z) = (c.x + r * co, c.z + r * s);
                let y = match play.world.flat_land() {
                    Some(land) => land.height(x, z),
                    None => ed.floor_under(play, x, z, c.y + 8.0, None).unwrap_or(c.y),
                };
                Vec3::new(x, y + 0.1, z)
            })
            .collect();
        gizmos.linestrip(ring, colour);
        gizmos.line(c, c + Vec3::Y * 1.5, colour);
    }
    // The measured line, yellow, with a post at each end.
    if ed.measuring {
        let ends = match ed.measure {
            Some((a, Some(b))) => Some((a, b)),
            Some((a, None)) => ed.measure_hover.map(|b| (a, b)),
            None => None,
        };
        let yellow = Color::srgb(1.0, 0.9, 0.2);
        if let Some((a, b)) = ends {
            gizmos.line(a, b, yellow);
            for p in [a, b] {
                gizmos.line(p, p + Vec3::Y * 0.6, yellow);
            }
        } else if let Some(p) = ed.measure_hover {
            gizmos.line(p, p + Vec3::Y * 0.6, yellow);
        }
    }
    let edges = |g: &mut Gizmos, corners: [Vec3; 8], color: Color| {
        for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
            g.line(corners[a], corners[b], color);
        }
    };
    for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| !ed.unseen(**id)) {
        if let Piece::Solid(s) = p {
            let picked = ed.selected == Some(Sel::Piece(*id)) || ed.also.contains(&Sel::Piece(*id));
            let color = if picked {
                PICKED
            } else if s.invisible {
                INVISIBLE_COLOR
            } else {
                Color::srgba(1.0, 1.0, 1.0, 0.25)
            };
            for (a, b) in solid_edges(s) {
                gizmos.line(a, b, color);
            }
        }
    }
    // The event areas: green outlines, as Unity draws a trigger; events with no area as small diamonds, with a line
    // to the thing they wait for while picked; entry points as blue posts with an arrow (none drawn in play).
    for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| !ed.unseen(**id)) {
        let picked = ed.is_picked(Sel::Piece(*id));
        let color = match p {
            _ if picked => PICKED,
            Piece::Point(_) => POINT_COLOR,
            Piece::Save(_) | Piece::Door(_) | Piece::Boss(_) => GAME_COLOR,
            // A chest or a breakable is drawn as itself; its box shows only while picked.
            Piece::Chest(_) | Piece::Breakable(_) => continue,
            // A dig site lies buried until it's dug: its ring and arrow always show.
            Piece::Dig(_) => GAME_COLOR,
            Piece::Hill(_) => LAND_COLOR,
            Piece::Water(_) => WATER_COLOR,
            Piece::Cut(_) => CUT_COLOR,
            Piece::Paint(_) => LAND_COLOR,
            Piece::Camera(_) => CAMERA_COLOR,
            // A mode (part 87): a minigame's, its camera in the minigames' colour.
            Piece::Mode(_) => GAME_COLOR,
            Piece::Lamp(l) => Color::srgb_u8(l.colour[0], l.colour[1], l.colour[2]),
            Piece::HazeZone(_) => HAZE_COLOR,
            Piece::LightZone(_) => LIGHT_ZONE_COLOR,
            Piece::Fall(_) => WATER_COLOR,
            Piece::Spawner(_) | Piece::Shop(_) | Piece::Game(_) | Piece::Book(_) | Piece::Sign(_) => GAME_COLOR,
            Piece::Hazard(_) => HAZARD_COLOR,
            Piece::Plants(_) => PLANT_COLOR,
            Piece::Effect(_) => EFFECT_COLOR,
            Piece::Mover(_) => MOVER_COLOR,
            Piece::MapIcon(_) => GAME_COLOR,
            Piece::MusicZone(_) => MUSIC_COLOR,
            Piece::Climb(_) => CLIMB_COLOR,
            Piece::Puzzle(_) => PUZZLE_COLOR,
            _ => EVENT_COLOR,
        };
        for (a, b) in piece_edges(p, play) {
            gizmos.line(a, b, color);
        }
        // A picked lamp's reach: whole within the inner ring, gone at the outer (0.5 and 0.9 of its radius).
        if let (true, Piece::Lamp(l)) = (picked, p) {
            for r in [0.5, 0.9] {
                gizmos.circle(Isometry3d::new(Vec3::from(l.place.at), Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), l.radius * r, Color::srgb_u8(l.colour[0], l.colour[1], l.colour[2]));
            }
        }
        if let (true, Piece::Event(e)) = (picked, p) {
            if let Trigger::Talk(t) | Trigger::Pickup(t) | Trigger::Defeat(t) = e.trigger {
                if let Some(Piece::Added(a)) = ed.edits.pieces.get(&t) {
                    gizmos.line(Vec3::from(e.place.at) + Vec3::Y * 1.5, Vec3::from(a.place.at) + Vec3::Y, EVENT_COLOR);
                }
            }
        }
        // A picked quest (part 49): a line from its flag to each step's marker, and a ring round the marker.
        if let (true, Piece::Quest(q)) = (picked, p) {
            let from = Vec3::from(q.place.at) + Vec3::Y * 1.2;
            // A step done in another world (part 124) points to a piece of that world.
            for m in q.steps.values().filter(|s| s.world.is_none_or(|w| w == ed.pack)).filter_map(|s| s.marker) {
                if let Some(to) = ed.edits.pieces.get(&m).map(|x| Vec3::from(x.place().at)) {
                    gizmos.line(from, to + Vec3::Y * 0.5, EVENT_COLOR);
                    gizmos.circle(Isometry3d::new(to + Vec3::Y * 0.1, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), 1.2, EVENT_COLOR);
                }
            }
        }
    }
    // The walking paths: a line along the middle (gold while the path or one of its points is picked).
    for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| !ed.unseen(**id)) {
        let Piece::Path(x) = p else { continue };
        let picked = ed.is_picked(Sel::Piece(*id)) || matches!(ed.selected, Some(Sel::PathPoint(i, _)) if i == *id);
        let color = if picked { PICKED } else { PATH_COLOR };
        for w in x.curve(0.5).windows(2) {
            gizmos.line(Vec3::from(w[0]) + Vec3::Y * 0.1, Vec3::from(w[1]) + Vec3::Y * 0.1, color);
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
                edges(&mut gizmos, c, PICKED);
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
                edges(&mut gizmos, c, PICKED);
            }
        }
    }
    // Added things: the picked in gold; the characters and items faintly (they are found by them while killed or
    // picked up), hidden ones in red while shown.
    for (id, p) in ed.edits.pieces.iter().filter(|(id, _)| !ed.unseen(**id)) {
        let Piece::Added(a) = p else { continue };
        let picked = ed.selected == Some(Sel::Piece(*id)) || ed.also.contains(&Sel::Piece(*id));
        let color = if picked {
            PICKED
        } else if a.hidden && ed.show_hidden {
            Color::srgb(1.0, 0.3, 0.3)
        } else if !matches!(a.thing, Thing::Model { .. }) {
            Color::srgba(1.0, 1.0, 1.0, 0.25)
        } else {
            continue;
        };
        let (m, lo, hi) = ed.added_box(a);
        let size = hi - lo;
        edges(&mut gizmos, std::array::from_fn(|c| m.transform_point3(lo + size * Vec3::new((c & 1) as f32, ((c >> 1) & 1) as f32, ((c >> 2) & 1) as f32))), color);
    }
    // The handles (as Unity draws them): arrows and squares to move, rings to turn, cubes to size; the one under
    // the mouse or held in yellow.
    let Some(&(camera, ref cam)) = cameras.first() else { return };
    // The scene gizmo: the world's axes, X red, Y green and Z blue, the other way grey.
    if let Some((o, len, _)) = ui::scene_gizmo(camera, cam, ui::gizmo_corner(eui.size)) {
        for k in 0..3 {
            handles.arrow(o, o + ui::AXES[k] * len, AXIS_COLOR[k]).with_tip_length(len * 0.35);
            handles.line(o, o + ui::AXES[k + 3] * len * 0.75, Color::srgb(0.62, 0.62, 0.62));
        }
        handles.cube(Transform::from_translation(o).with_scale(Vec3::splat(len * 0.22)), Color::srgb(0.85, 0.85, 0.85));
    }
    // The picked path's points: squares about 10 pixels across facing the camera, over everything (the picked one
    // yellow), with lines between them.
    if let Some((_, k, x)) = picked_path(&ed).filter(|(id, ..)| !ed.unseen(*id)) {
        let pts: Vec<Vec3> = x.world_points().into_iter().map(Vec3::from).collect();
        for (i, q) in pts.iter().enumerate() {
            let px = match (camera.world_to_viewport(cam, *q), camera.world_to_viewport(cam, *q + cam.right().as_vec3())) {
                (Ok(a), Ok(b)) => (b - a).length().max(1e-3),
                _ => continue,
            };
            let col = if k == Some(i) { LIT } else { Color::WHITE };
            handles.rect(Isometry3d::new(*q, cam.rotation()), Vec2::splat(10.0 / px), col);
            if let Some(n) = pts.get(i + 1).or(if x.closed { pts.first() } else { None }) {
                handles.line(*q, *n, Color::srgba(1.0, 1.0, 1.0, 0.35));
            }
        }
    }
    // The picked breakable's chain: an arrow from the stage before it, and to each stage after it.
    if let Some((id, b)) = picked_breakable(&ed) {
        let top = |k: u32| match ed.edits.pieces.get(&k) {
            Some(Piece::Breakable(x)) => Some(Vec3::from(x.place.at) + Vec3::Y * 1.5),
            _ => None,
        };
        let me = Vec3::from(b.place.at) + Vec3::Y * 1.5;
        if let Some(q) = b.after.and_then(top) {
            handles.arrow(q, me, LIT).with_tip_length(0.5);
        }
        for (k, p) in &ed.edits.pieces {
            if matches!(p, Piece::Breakable(x) if x.after == Some(id)) {
                if let Some(q) = top(*k) {
                    handles.arrow(me, q, Color::WHITE).with_tip_length(0.5);
                }
            }
        }
    }
    let Some(f) = ed.frame(play, camera, cam) else { return };
    let lit = ed.drag.as_ref().filter(|d| d.on_handle).map(|d| d.handle).or(ed.hover);
    let color = |h: Grip, k: usize| if lit == Some(h) { LIT } else { AXIS_COLOR[k] };
    match ed.tool {
        Tool::Hand => {}
        Tool::Move => {
            for k in 0..3 {
                handles.arrow(f.o, f.o + f.axes[k] * f.len, color(Grip::Axis(k), k)).with_tip_length(f.len * 0.2);
                let c = plane_corners(&f, k, cam.translation());
                let col = color(Grip::Plane(k), k);
                for i in 0..4 {
                    handles.line(c[i], c[(i + 1) % 4], col);
                }
                // Lines across, so the square reads as filled.
                for s in 1..5 {
                    let t = s as f32 / 5.0;
                    handles.line(c[0].lerp(c[3], t), c[1].lerp(c[2], t), col);
                }
            }
        }
        Tool::Rotate => {
            // The ball the rings lie on, outlined facing the camera.
            let toward = (cam.translation() - f.o).normalize_or(Vec3::Z);
            handles.circle(Isometry3d::new(f.o, Quat::from_rotation_arc(Vec3::Z, toward)), f.len, Color::srgba(1.0, 1.0, 1.0, 0.35)).resolution(64);
            for k in 0..3 {
                handles.circle(Isometry3d::new(f.o, Quat::from_rotation_arc(Vec3::Z, f.axes[k])), f.len, color(Grip::Ring(k), k)).resolution(64);
            }
        }
        Tool::Scale => {
            let turn = Quat::from_mat3(&Mat3::from_cols(f.axes[0], f.axes[1], f.axes[2]));
            for k in 0..3 {
                let tip = f.o + f.axes[k] * f.len;
                let col = color(Grip::Size(k), k);
                handles.line(f.o, tip, col);
                handles.cube(Transform::from_translation(tip).with_rotation(turn).with_scale(Vec3::splat(f.len * 0.12)), col);
            }
            let middle = if lit == Some(Grip::SizeAll) { LIT } else { Color::srgb(0.9, 0.9, 0.9) };
            handles.cube(Transform::from_translation(f.o).with_rotation(turn).with_scale(Vec3::splat(f.len * 0.16)), middle);
        }
    }
}

/// A user solid's drawn block (this build's own look: plain stone), by its place among the level's own solids.
#[derive(Component)]
pub struct SolidPart(pub usize);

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
#[allow(clippy::too_many_arguments)]
pub fn sync_solids(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    ed: Res<Editor>,
    mut parts: Query<(Entity, &SolidPart, &mut Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut built: Local<(u32, Vec<Solid>, bool)>,
    mut looks: Local<Option<(Handle<StandardMaterial>, Handle<StandardMaterial>)>>,
) {
    let Some(play) = play else { return };
    let w = &play.play.world;
    // The user's own solids (the boxes round added models made solid that way are kept after them, and not drawn).
    let own = &w.user_solids[..w.user_solids.len().saturating_sub(w.added_solids.len())];
    if built.0 == w.pack && built.1 == own && built.2 == ed.open {
        return;
    }
    // Part 45: only moved (a mover carries them): the parts are put where they are now.
    let moved = built.0 == w.pack && built.2 == ed.open && built.1.len() == own.len() && built.1.iter().zip(own).all(|(a, b)| a.shape == b.shape && a.invisible == b.invisible && a.place.size == b.place.size);
    built.1 = own.to_vec();
    if moved {
        for (_, part, mut t) in &mut parts {
            if let Some(s) = own.get(part.0) {
                let m = solid_transform(s);
                if *t != m {
                    *t = m;
                }
            }
        }
        return;
    }
    *built = (w.pack, own.to_vec(), ed.open);
    for (e, _, _) in &parts {
        commands.entity(e).despawn();
    }
    let (stone, ghost) = looks
        .get_or_insert_with(|| {
            let stone = materials.add(StandardMaterial { base_color: Color::srgb(0.58, 0.56, 0.52), perceptual_roughness: 0.95, reflectance: 0.1, ..default() });
            let ghost = materials.add(StandardMaterial {
                base_color: INVISIBLE_COLOR.with_alpha(0.18),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                double_sided: true,
                cull_mode: None,
                ..default()
            });
            (stone, ghost)
        })
        .clone();
    for (i, s) in own.iter().enumerate() {
        if s.invisible && !ed.open {
            continue;
        }
        // Part 53: a puzzle piece's box is drawn as the piece (sync_puzzles).
        if w.user_solid_ids.get(i).is_some_and(|id| w.puzzles.pieces.contains_key(id)) {
            continue;
        }
        let look = if s.invisible { ghost.clone() } else { stone.clone() };
        let [wd, h, d] = s.place.size;
        let mesh = match s.shape {
            Shape::Ramp => wedge(wd, h, d),
            Shape::Cylinder => crate::quest_view::cylinder_mesh(wd, h, d),
            Shape::Steps => crate::quest_view::quads_mesh(&crate::quest_view::stair_quads(wd, h, d, 0.0), |p, _| [p.x, p.z]),
            _ => Mesh::from(Cuboid::new(wd, h, d)),
        };
        let mut part = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(look), solid_transform(s), SolidPart(i)));
        if s.invisible {
            part.insert((bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver));
        }
    }
}

/// A climbing piece's plain look (part 46; this build's own).
#[derive(Component)]
pub struct ClimbPart;

/// The current world's climbing pieces without a model of their own, drawn plain in play as in the editor (this build's
/// own looks: a ladder's rails and rungs, a climb wall's or ceiling's block with its holds, a ledge's lip and its block
/// when solid, a grab line's rope, an anchor's ring); built again whenever they change.
#[allow(clippy::too_many_arguments)]
pub fn sync_climbs(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    parts: Query<Entity, With<ClimbPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut built: Local<(u32, Vec<neopets_sim::level_edit::Climb>)>,
    mut looks: Local<Option<[Handle<StandardMaterial>; 5]>>,
) {
    use neopets_sim::level_edit::ClimbKind::*;
    let Some(play) = play else { return };
    let w = &play.play.world;
    let climbs: Vec<neopets_sim::level_edit::Climb> = w.user_climbs.iter().filter(|c| c.model.is_none()).copied().collect();
    if built.0 == w.pack && built.1 == climbs {
        return;
    }
    *built = (w.pack, climbs.clone());
    for e in &parts {
        commands.entity(e).despawn();
    }
    let [wood, leaf, stone, rope, metal] = looks
        .get_or_insert_with(|| {
            let m = |c: Color, rough: f32| StandardMaterial { base_color: c, perceptual_roughness: rough, reflectance: 0.1, ..default() };
            [
                materials.add(m(Color::srgb(0.55, 0.38, 0.2), 0.9)),
                materials.add(m(Color::srgb(0.33, 0.5, 0.24), 0.95)),
                materials.add(m(Color::srgb(0.62, 0.6, 0.55), 0.95)),
                materials.add(m(Color::srgb(0.78, 0.68, 0.45), 0.9)),
                materials.add(m(Color::srgb(0.7, 0.7, 0.76), 0.4)),
            ]
        })
        .clone();
    for c in &climbs {
        let p = &c.place;
        let rot = rotation(p);
        let [wd, h, d] = p.size;
        let mut part = |mesh: Mesh, local: Vec3, turn: Quat, look: &Handle<StandardMaterial>| {
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(look.clone()), Transform::from_translation(Vec3::from(p.point(local.to_array()))).with_rotation(rot * turn), ClimbPart));
        };
        match c.kind {
            Ladder => {
                let z = d * 0.5 - 0.06;
                for s in [-1.0, 1.0] {
                    part(Mesh::from(Cuboid::new(0.12, h, 0.12)), Vec3::new(s * (wd * 0.5 - 0.06), h * 0.5, z), Quat::IDENTITY, &wood);
                }
                let mut y = 0.45;
                while y < h - 0.1 {
                    part(Mesh::from(Cuboid::new((wd - 0.12).max(0.1), 0.09, 0.09)), Vec3::new(0.0, y, z), Quat::IDENTITY, &wood);
                    y += 1.25;
                }
            }
            Wall | Ceiling => {
                part(Mesh::from(Cuboid::new(wd, h, d)), Vec3::new(0.0, h * 0.5, 0.0), Quat::IDENTITY, &leaf);
                // The holds: bars across its front (a wall's) or under it (a ceiling's), 1.25 apart, at most 40.
                if c.kind == Wall {
                    for k in (0..).map(|k| 0.6 + 1.25 * k as f32).take_while(|y| *y < h).take(40) {
                        part(Mesh::from(Cuboid::new(wd * 0.9, 0.12, 0.12)), Vec3::new(0.0, k, d * 0.5 + 0.06), Quat::IDENTITY, &wood);
                    }
                } else {
                    for k in (0..).map(|k| -d * 0.5 + 0.6 + 1.25 * k as f32).take_while(|z| *z < d * 0.5).take(40) {
                        part(Mesh::from(Cuboid::new(wd * 0.9, 0.12, 0.12)), Vec3::new(0.0, -0.08, k), Quat::IDENTITY, &metal);
                    }
                }
            }
            Ledge => {
                if c.solid {
                    part(Mesh::from(Cuboid::new(wd, h, d)), Vec3::new(0.0, h * 0.5, 0.0), Quat::IDENTITY, &stone);
                }
                part(Mesh::from(Cuboid::new(wd, 0.22, 0.4)), Vec3::new(0.0, h - 0.11, d * 0.5 - 0.15), Quat::IDENTITY, &wood);
            }
            Line => {
                let r = (wd * 0.5).max(0.05);
                part(Mesh::from(Cylinder::new(r, d)), Vec3::new(0.0, 0.0, d * 0.5), Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), &rope);
            }
            Anchor => {
                part(Mesh::from(Torus::new(0.3, 0.55)), Vec3::ZERO, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), &metal);
                part(Mesh::from(Sphere::new(0.22)), Vec3::ZERO, Quat::IDENTITY, &metal);
            }
        }
    }
}

/// A puzzle piece's plain look (part 53; this build's own): its root, moved each frame, and the part that shows
/// whether it is on.
#[derive(Component)]
pub struct PuzzlePart(u32);

#[derive(Component)]
pub struct PuzzleLamp(u32);

/// The current world's puzzle pieces without a model of their own, drawn plain in play as in the editor (this build's
/// own looks: a block's crate, a plate's slab that sinks and turns gold while it is on, a hit switch's post with a knob
/// red while it is off and green while it is on, a statue's block with a nose on its front turned as it turns, a gate's
/// bars where its mover has it); built again whenever the pieces change, and moved each frame.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_puzzles(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    mut roots: Query<(Entity, &PuzzlePart, &mut Transform, &mut Visibility)>,
    mut lamps: Query<(&PuzzleLamp, &mut MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut built: Local<(u32, std::collections::BTreeMap<u32, neopets_sim::level_edit::Puzzle>)>,
    mut looks: Local<Option<[Handle<StandardMaterial>; 7]>>,
) {
    use neopets_sim::level_edit::PuzzleKind::*;
    let Some(play) = play else { return };
    let p = &play.play;
    let w = &p.world;
    let [wood, stone, gold, red, green, metal, plate] = looks
        .get_or_insert_with(|| {
            let m = |c: Color, rough: f32| StandardMaterial { base_color: c, perceptual_roughness: rough, reflectance: 0.1, ..default() };
            [
                materials.add(m(Color::srgb(0.6, 0.42, 0.22), 0.9)),
                materials.add(m(Color::srgb(0.6, 0.58, 0.54), 0.95)),
                materials.add(m(Color::srgb(0.9, 0.72, 0.25), 0.4)),
                materials.add(m(Color::srgb(0.8, 0.15, 0.12), 0.6)),
                materials.add(m(Color::srgb(0.2, 0.8, 0.25), 0.6)),
                materials.add(m(Color::srgb(0.45, 0.45, 0.5), 0.45)),
                materials.add(m(Color::srgb(0.48, 0.46, 0.44), 0.9)),
            ]
        })
        .clone();
    // The pieces drawn plain: those with no model of their own (a reaction is its models).
    let plain = |x: &neopets_sim::level_edit::Puzzle| match x.kind {
        Block { .. } | Statue { .. } | Gate { .. } => x.model.is_none(),
        Plate { .. } | Switch { .. } => x.model.is_none() && x.other.is_none(),
        Reaction { .. } => false,
    };
    let pieces: std::collections::BTreeMap<u32, neopets_sim::level_edit::Puzzle> = w.puzzles.pieces.iter().filter(|(_, x)| plain(x)).map(|(id, x)| (*id, x.clone())).collect();
    if built.0 != w.pack || built.1 != pieces {
        *built = (w.pack, pieces.clone());
        for (e, ..) in &roots {
            commands.entity(e).despawn();
        }
        for (&id, x) in &pieces {
            let [wd, h, d] = x.place.size;
            let mut parts: Vec<(Mesh, Vec3, Handle<StandardMaterial>, bool)> = Vec::new();
            match &x.kind {
                Block { .. } => {
                    parts.push((Mesh::from(Cuboid::new(wd, h, wd)), Vec3::new(0.0, h * 0.5, 0.0), wood.clone(), false));
                    // Its planks' edges: a darker band round its middle and its top.
                    parts.push((Mesh::from(Cuboid::new(wd + 0.04, h * 0.12, wd + 0.04)), Vec3::new(0.0, h * 0.5, 0.0), metal.clone(), false));
                    parts.push((Mesh::from(Cuboid::new(wd + 0.04, h * 0.06, wd + 0.04)), Vec3::new(0.0, h * 0.97, 0.0), metal.clone(), false));
                }
                Plate { .. } => {
                    parts.push((Mesh::from(Cuboid::new(wd + 0.3, (h * 0.4).max(0.04), d + 0.3)), Vec3::new(0.0, h * 0.2, 0.0), plate.clone(), false));
                    parts.push((Mesh::from(Cuboid::new(wd, h, d)), Vec3::new(0.0, h * 0.5, 0.0), stone.clone(), true));
                }
                Switch { .. } => {
                    let r = 0.2 * wd.min(d);
                    parts.push((Mesh::from(Cuboid::new(wd, 0.2, d)), Vec3::new(0.0, 0.1, 0.0), plate.clone(), false));
                    parts.push((Mesh::from(Cylinder::new(r, (h - 0.2 - 2.0 * r).max(0.1))), Vec3::new(0.0, 0.2 + (h - 0.2 - 2.0 * r).max(0.1) * 0.5, 0.0), metal.clone(), false));
                    parts.push((Mesh::from(Sphere::new(r * 1.6)), Vec3::new(0.0, h - r * 1.6, 0.0), red.clone(), true));
                }
                Statue { .. } => {
                    parts.push((Mesh::from(Cuboid::new(wd * 1.1, 0.3, d * 1.1)), Vec3::new(0.0, 0.15, 0.0), plate.clone(), false));
                    parts.push((Mesh::from(Cuboid::new(wd * 0.8, h - 0.3, d * 0.8)), Vec3::new(0.0, 0.3 + (h - 0.3) * 0.5, 0.0), stone.clone(), false));
                    // Its nose: the way it faces.
                    parts.push((Mesh::from(Cuboid::new(wd * 0.3, h * 0.12, d * 0.35)), Vec3::new(0.0, h * 0.72, d * 0.4 + d * 0.175), gold.clone(), false));
                }
                Gate { .. } => {
                    let n = ((wd / 0.6).round() as i32).clamp(2, 40);
                    for k in 0..n {
                        let x0 = -wd * 0.5 + wd * (k as f32 + 0.5) / n as f32;
                        parts.push((Mesh::from(Cuboid::new(0.14, h, d.min(0.3))), Vec3::new(x0, h * 0.5, 0.0), metal.clone(), false));
                    }
                    for y in [0.15, h * 0.5, h - 0.15] {
                        parts.push((Mesh::from(Cuboid::new(wd, 0.2, d)), Vec3::new(0.0, y, 0.0), metal.clone(), false));
                    }
                }
                Reaction { .. } => {}
            }
            commands.spawn((Transform::default(), Visibility::Hidden, PuzzlePart(id))).with_children(|c| {
                for (mesh, at, look, lamp) in parts {
                    let mut e = c.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(look), Transform::from_translation(at)));
                    if lamp {
                        e.insert(PuzzleLamp(id));
                    }
                }
            });
        }
    }
    // Each frame: where each stands now, and its lamp.
    for (_, part, mut t, mut v) in &mut roots {
        let Some(x) = w.puzzles.pieces.get(&part.0) else { continue };
        let place = &x.place;
        let rot = rotation(place);
        let (want, shown) = match &x.kind {
            Block { .. } => match w.puzzles.block_index(part.0).and_then(|i| w.blocks.get(i)) {
                Some(b) => (Transform::from_translation(Vec3::from(b.position)), b.active != 0),
                None => (Transform::default(), false),
            },
            Plate { .. } => {
                let sink = if w.puzzles.switch_on(part.0) { place.size[1] * 0.6 } else { 0.0 };
                (Transform::from_translation(Vec3::from(place.at) - Vec3::from(place.axes()[1]) * sink).with_rotation(rot), true)
            }
            Statue { .. } => {
                let drawn = w.puzzles.statues.get(&part.0).map_or(0.0, |s| s.drawn());
                (Transform::from_translation(Vec3::from(place.at)).with_rotation(rot * Quat::from_rotation_y(drawn.to_radians())), true)
            }
            Gate { .. } => {
                let now = w.user_solid_ids.iter().position(|s| *s == part.0).and_then(|k| w.user_solids.get(k)).map_or(*place, |s| s.place);
                (Transform::from_translation(Vec3::from(now.at)).with_rotation(rotation(&now)), true)
            }
            _ => (Transform::from_translation(Vec3::from(place.at)).with_rotation(rot), true),
        };
        if *t != want {
            *t = want;
        }
        let vis = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *v != vis {
            *v = vis;
        }
    }
    for (lamp, mut m) in &mut lamps {
        let Some(x) = w.puzzles.pieces.get(&lamp.0) else { continue };
        let on = w.puzzles.switch_on(lamp.0);
        let want = match (&x.kind, on) {
            (Plate { .. }, true) => &gold,
            (Plate { .. }, false) => &stone,
            (_, true) => &green,
            (_, false) => &red,
        };
        if m.0 != *want {
            m.0 = want.clone();
        }
    }
}

/// Where a solid's drawn part stands: a box's middle, or the place of the others (their meshes start at their bottom).
fn solid_transform(s: &Solid) -> Transform {
    let at = match s.shape {
        Shape::Ramp | Shape::Cylinder | Shape::Steps => Vec3::from(s.place.at),
        _ => Vec3::from(s.place.point([0.0, s.place.size[1] / 2.0, 0.0])),
    };
    Transform::from_translation(at).with_rotation(rotation(&s.place))
}

/// A walking path's drawn strip (this build's own look).
#[derive(Component)]
pub struct PathPart;

/// The current world's walking paths, drawn on the ground in play as in the editor; built again whenever they change.
#[allow(clippy::too_many_arguments)]
pub fn sync_paths(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    parts: Query<Entity, With<PathPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut built: Local<(u32, std::collections::BTreeMap<u32, WalkPath>, u64)>,
    mut looks: Local<HashMap<u32, Handle<StandardMaterial>>>,
) {
    let Some(play) = play else { return };
    let w = &play.play.world;
    if built.0 == w.pack && built.1 == w.user_paths && built.2 == w.land_gen {
        return;
    }
    *built = (w.pack, w.user_paths.clone(), w.land_gen);
    for e in &parts {
        commands.entity(e).despawn();
    }
    for x in w.user_paths.values() {
        let material = looks.entry(x.look).or_insert_with(|| crate::quest_view::path_material(&mut materials, &mut images, x.look)).clone();
        let floor = |px: f32, pz: f32, ceiling: f32| {
            let h = w.probe_land(px, pz, ceiling);
            h.found.then_some(h.height)
        };
        if let Some(mesh) = path_mesh(x, floor) {
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material), Transform::IDENTITY, bevy::light::NotShadowCaster, PathPart));
        }
    }
}

/// A path's strip: five corners across it on every half unit of its curve, each on the ground under it (`floor`; at the
/// curve's own height where there is none) and a little above it, so the strip lies over hills. Its picture runs along
/// it one width to a repeat (`quest_view::path_material`), its edges at the strip's sides.
fn path_mesh(x: &WalkPath, floor: impl Fn(f32, f32, f32) -> Option<f32>) -> Option<Mesh> {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    const COLS: usize = 5;
    let c: Vec<Vec3> = x.curve(0.5).into_iter().map(Vec3::from).collect();
    let n = c.len();
    if n < 2 {
        return None;
    }
    let (mut pos, mut nor, mut uv, mut ix) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut along = 0.0f32;
    // Just above the ground, and a narrower path a little higher, so that where two cross the narrower lies on top
    // (the racetrack's finish line across its dirt) rather than the two flickering through each other.
    let lift = 0.04 + (0.08 / x.width.max(0.25)).min(0.08);
    for i in 0..n {
        // The way along at this row, from the rows either side (a loop's two ends are one row).
        let (prev, next) = if x.closed && (i == 0 || i == n - 1) { (c[n - 2], c[1]) } else { (c[i.saturating_sub(1)], c[(i + 1).min(n - 1)]) };
        let t = Vec3::new(next.x - prev.x, 0.0, next.z - prev.z).normalize_or(Vec3::Z);
        let across = Vec3::new(t.z, 0.0, -t.x);
        if i > 0 {
            along += Vec3::new(c[i].x - c[i - 1].x, 0.0, c[i].z - c[i - 1].z).length();
        }
        for k in 0..COLS {
            let s = k as f32 / (COLS - 1) as f32;
            let q = c[i] + across * (s - 0.5) * x.width;
            let y = floor(q.x, q.z, c[i].y + 6.0).unwrap_or(c[i].y) + lift;
            pos.push([q.x, y, q.z]);
            nor.push([0.0, 1.0, 0.0]);
            uv.push([s, along / x.width]);
        }
    }
    for i in 0..n - 1 {
        for k in 0..COLS - 1 {
            let a = (i * COLS + k) as u32;
            let b = a + COLS as u32;
            ix.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(ix));
    Some(m)
}

/// When a world's file was last changed (None when it has none).
fn file_time(pack: u32) -> Option<std::time::SystemTime> {
    std::fs::metadata(path(pack)).ok()?.modified().ok()
}

/// The file read again when another program (a text editor, an AI writing it) changed it since the editor last wrote
/// or read it, with an undo step; `force`: read it anyway (a script's `reload`).
fn reload(ed: &mut Editor, play: &mut crate::play::Play, force: bool) {
    let t = file_time(ed.pack);
    if !force && (t.is_none() || t == ed.file_time) {
        return;
    }
    ed.file_time = t;
    let (edits, skipped) = read(ed.pack);
    if edits == ed.edits {
        if force {
            ed.say("The file has nothing new");
        }
        return;
    }
    // One undo step for all the file's change, however many pieces it touched (part 67: a batch of operations is
    // written at once, so it is one).
    ed.undo.push(std::mem::replace(&mut ed.edits, edits));
    ed.redo.clear();
    ed.skipped = skipped;
    ed.apply(play);
    // The changed mark (part 64) follows the file's change too.
    ed.unsaved = ed.saved.as_ref().is_some_and(|s| *s != state_of(&ed.edits));
    let file = path(ed.pack);
    ed.say(if skipped > 0 {
        format!("{} changed and was read again; {skipped} lines couldn't be read and were left out (Ctrl+Z goes back)", file.display())
    } else {
        format!("{} changed and was read again (Ctrl+Z goes back)", file.display())
    });
}

/// The editor's view for a script (docs/LEVEL-AI.md): `top` from above and `all` from above at a slant, the level's
/// pieces (around the hero when it has none) filling the scene between the panels, `camera ID` through a camera, or
/// `X Y Z X Y Z` from a point at a point. Seen from above, +x is to the right and +z down the picture.
fn script_view(ed: &mut Editor, play: &crate::play::Play, dev: &mut DevMenu, camera: &Camera, size: Vec2, words: &[&str]) {
    let num: Vec<f32> = words.iter().filter_map(|w| w.parse().ok()).collect();
    let (eye, at) = match words {
        ["camera", id] => {
            let Some(Piece::Camera(k)) = id.parse().ok().and_then(|id: u32| ed.edits.pieces.get(&id)) else {
                ed.say(format!("There is no camera {id}"));
                return;
            };
            let eye = Vec3::from(k.place.at);
            (eye, eye + Vec3::from(k.place.axes()[2]) * 10.0)
        }
        [_, _, _, _, _, _] if num.len() == 6 => (Vec3::new(num[0], num[1], num[2]), Vec3::new(num[3], num[4], num[5])),
        ["top"] | ["all"] => {
            let mut spots: Vec<(Vec3, f32)> = Vec::new();
            let mut take = |p: Vec3, r: f32| spots.push((p, r));
            for p in ed.edits.pieces.values() {
                let place = p.place();
                let reach = match p {
                    // An event with no area has no place.
                    Piece::Event(e) if !e.trigger.has_area() => continue,
                    Piece::Solid(_) | Piece::Hill(_) | Piece::Water(_) | Piece::Cut(_) | Piece::Event(_) | Piece::Door(_) | Piece::Paint(_) => place.size[0].max(place.size[2]) * 0.5,
                    Piece::Boss(b) => b.near.max(3.0),
                    _ => 1.0,
                };
                take(Vec3::from(place.at), reach);
                if let Piece::Path(x) = p {
                    for q in x.world_points() {
                        take(Vec3::from(q), x.width * 0.5);
                    }
                }
            }
            if let Some(s) = ed.edits.start {
                take(Vec3::from(s.at), 1.0);
            }
            if spots.is_empty() {
                spots.push((Vec3::from(play.player.loco.position()), 20.0));
            }
            let lo = spots.iter().fold(Vec3::splat(f32::MAX), |a, (p, r)| a.min(*p - Vec3::new(*r, 0.0, *r)));
            let hi = spots.iter().fold(Vec3::splat(f32::MIN), |a, (p, r)| a.max(*p + Vec3::new(*r, 0.0, *r)));
            // A box round it all, at least 16 across and as high as a character.
            let c = (lo + hi) * 0.5;
            let half = Vec3::new(((hi.x - lo.x) * 0.5).max(8.0) + 1.0, 0.0, ((hi.z - lo.z) * 0.5).max(8.0) + 1.0);
            let corners: Vec<Vec3> = (0..8)
                .map(|k| Vec3::new(if k & 1 == 0 { c.x - half.x } else { c.x + half.x }, if k & 2 == 0 { lo.y } else { hi.y + 3.0 }, if k & 4 == 0 { c.z - half.z } else { c.z + half.z }))
                .collect();
            // The scene's part of the window (between the panels) in the view's -1 to 1, its middle, and how far a
            // point one ahead is from the middle at its edge (the camera's own projection).
            let p = camera.clip_from_view();
            let (th, tv) = (1.0 / p.x_axis.x.abs().max(1e-3), 1.0 / p.y_axis.y.abs().max(1e-3));
            let size = size.max(Vec2::ONE);
            let (x0, x1) = (ui::hier_w() / size.x * 2.0 - 1.0, (size.x - ui::insp_w()) / size.x * 2.0 - 1.0);
            let (y0, y1) = (1.0 - (size.y - ui::STATUS_H - ui::proj_h()) / size.y * 2.0, 1.0 - (ui::TOOLBAR_H + ui::TAB_H) / size.y * 2.0);
            let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
            // Straight down as near as the free camera turns (+x to the right, +z down the picture), or from the +z
            // side at a slant.
            let f = if words == ["top"] {
                Vec3::new(0.0, -(1.5f32.sin()), -(1.5f32.cos()))
            } else {
                let (yaw, pitch) = (210f32.to_radians(), 35f32.to_radians());
                Vec3::new(yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos())
            };
            let right = f.cross(Vec3::Y).normalize();
            let up = right.cross(f);
            // The middle of the box at the scene's middle, as near as every corner stays in the scene.
            let fits = |d: f32| {
                corners.iter().all(|k| {
                    let v = *k - c;
                    let z = d + v.dot(f);
                    let nx = (v.dot(right) + d * mx * th) / (z * th);
                    let ny = (v.dot(up) + d * my * tv) / (z * tv);
                    z > 0.5 && nx >= x0 + 0.03 && nx <= x1 - 0.03 && ny >= y0 + 0.03 && ny <= y1 - 0.03
                })
            };
            let (mut near, mut far) = (1.0f32, 20000.0f32);
            for _ in 0..40 {
                let d = (near + far) * 0.5;
                if fits(d) {
                    far = d;
                } else {
                    near = d;
                }
            }
            let eye = c - far * (f + right * mx * th + up * my * tv);
            (eye, eye + f * far)
        }
        _ => {
            ed.say("view top, view all, view camera ID or view X Y Z X Y Z");
            return;
        }
    };
    dev.free = Some(FreeCam::looking(eye, at));
    ed.view_dist = (at - eye).length().max(1.0);
}

/// The level tools' script run (NEOPETS_EDITOR_SCRIPT), its place and what it waits for.
#[derive(Default)]
pub struct ScriptRun {
    lines: std::collections::VecDeque<String>,
    /// When the next line runs (none until the game is up), a world being loaded (its number, since when), the keys
    /// pressed last frame (let go now), when the game ends, and whether it has.
    next: Option<f32>,
    load: Option<(u32, f32)>,
    held: Vec<KeyCode>,
    /// A double click's next presses and releases of the left button, one a frame (`double`).
    clicks: Vec<bool>,
    quit_at: Option<f32>,
    over: bool,
    /// A map picture is being taken, and the title is to be shown (part 51).
    shooting: bool,
    title: bool,
    /// The lines taken so far (the script's line number of the last one), and whether each command's line is
    /// printed as a step before what it prints (NEOPETS_SCRIPT_STEPS, for `--level-script --json`; part 65).
    taken: usize,
    steps: bool,
    /// A picture for AIs is being taken (part 69).
    ai: bool,
}

/// A script's key by name: a letter, a digit, F1 to F12, or Enter, Escape, Insert, Delete, Tab, Space, Backspace,
/// Up, Down, Left, Right.
fn script_key(k: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ];
    const DIGITS: [KeyCode; 10] = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    const F: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    Some(match k {
        "Enter" => Enter,
        "Escape" => Escape,
        "Insert" => Insert,
        "Delete" => Delete,
        "Tab" => Tab,
        "Space" => Space,
        "Backspace" => Backspace,
        "Up" => ArrowUp,
        "Down" => ArrowDown,
        "Left" => ArrowLeft,
        "Right" => ArrowRight,
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphabetic() => LETTERS[(k.as_bytes()[0].to_ascii_uppercase() - b'A') as usize],
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_digit() => DIGITS[(k.as_bytes()[0] - b'0') as usize],
        k => *F.get(k.strip_prefix('F')?.parse::<usize>().ok()?.checked_sub(1)?)?,
    })
}

/// NEOPETS_EDITOR_SCRIPT: the level tools' script (`--level-script`, `--level-shot`; docs/LEVEL-AI.md), one command
/// a line, each a moment after the last once the game is up. `wait`, `shot`, `quit`, `log`, `pad`, `key`, `editor`,
/// `world open` and `world warp` are taken here; the rest go to the editor as NEOPETS_EDITOR_TEST's actions (they
/// wait until it is open). After the last line the game ends.
#[allow(clippy::too_many_arguments)]
pub fn editor_script(
    mut commands: Commands,
    time: Res<Time<bevy::time::Real>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    dev: Res<DevMenu>,
    mut exit: MessageWriter<AppExit>,
    mut run: Local<Option<ScriptRun>>,
    mut add_win: ResMut<crate::level_add::AddWindow>,
    mut panel: ResMut<test_panel::TestPanel>,
    ground_textures: Res<crate::ground_tex::GroundTextures>,
    (mut shots, mut menu, art, mut ai): (ResMut<crate::map_shot::MapShot>, Option<ResMut<crate::menu_view::Menu>>, Option<Res<crate::hud_view::HudArt>>, ResMut<crate::ai_pics::AiShot>),
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let run = run.get_or_insert_with(|| match crate::envs::var("NEOPETS_EDITOR_SCRIPT") {
        Ok(text) => ScriptRun { lines: text.lines().map(|l| l.trim().to_string()).collect(), steps: crate::envs::var_os("NEOPETS_SCRIPT_STEPS").is_some(), ..default() },
        Err(_) => ScriptRun { over: true, ..default() },
    });
    if run.over {
        return;
    }
    for k in run.held.drain(..) {
        keys.release(k);
    }
    match run.clicks.pop() {
        Some(true) => mouse.press(MouseButton::Left),
        Some(false) => mouse.release(MouseButton::Left),
        None => {}
    }
    let now = time.elapsed_secs();
    if let Some(t) = run.quit_at {
        if now >= t {
            run.over = true;
            exit.write(AppExit::Success);
        }
        return;
    }
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let next = *run.next.get_or_insert(now + 1.5);
    if now < next {
        return;
    }
    if let Some((pack, since)) = run.load {
        let there = play.edit_pack() == pack && dev.warp.is_none() && play.edit_warp.is_none() && play.edit_go.is_none() && play.land_trip.is_none();
        if !there && now - since < 60.0 {
            return;
        }
        if !there {
            println!("script: world {pack} didn't load");
        }
        run.load = None;
        run.next = Some(now + 1.5);
        return;
    }
    // A map picture being taken (part 51) is waited for, and what came of it printed.
    if run.shooting {
        if shots.busy() {
            return;
        }
        run.shooting = false;
        if let Some(said) = shots.said.take() {
            println!("script: {said}");
        }
    }
    // A picture for AIs being taken (part 69) is waited for, and what came of it printed.
    if run.ai {
        if ai.busy() {
            return;
        }
        run.ai = false;
        for said in ai.said() {
            println!("{said}");
        }
    }
    // After `title`: the title page (the teardown shows the first card).
    if std::mem::take(&mut run.title) {
        if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
            m.flow.set(&a.f, crate::menus::TITLE);
            let offered = m.flow.campaign_name.as_ref().map_or("no campaign offered".to_string(), |n| format!("the campaign \"{}\" offered", String::from_utf8_lossy(n)));
            println!("script: the title ({offered})");
        }
    }
    let Some(line) = run.lines.pop_front() else {
        run.quit_at = Some(now + 1.5);
        return;
    };
    run.taken += 1;
    if run.steps && !line.is_empty() && !line.starts_with('#') {
        println!("script: step {}: {line}", run.taken);
    }
    run.next = Some(now + 0.3);
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        [] => run.next = Some(now),
        [w, ..] if w.starts_with('#') => run.next = Some(now),
        ["wait", s] => run.next = Some(now + s.parse::<f32>().unwrap_or(1.0).clamp(0.0, 600.0)),
        ["shot", ..] => {
            let file = line["shot".len()..].trim().to_string();
            if let Some(dir) = std::path::Path::new(&file).parent().filter(|d| !d.as_os_str().is_empty()) {
                let _ = std::fs::create_dir_all(dir);
            }
            println!("script: picture {file}");
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(file));
            run.next = Some(now + 0.5);
        }
        ["quit"] => run.quit_at = Some(now + 1.5),
        // Pictures for AIs (part 69, ai_pics.rs): `gridshot FILE [X0 Z0 X1 Z1]`, `pieceshot ID FILE`, `pair B A OUT`;
        // part 74's `reachshot FILE [X0 Z0 X1 Z1]`.
        [w, ..] if crate::ai_pics::COMMANDS.contains(w) => match ai.script(&line) {
            crate::ai_pics::Answer::Started => run.ai = true,
            crate::ai_pics::Answer::Said(lines) => {
                for l in lines {
                    println!("{l}");
                }
            }
        },
        ["log", ..] => println!("script: {}", line["log".len()..].trim()),
        // Part 67: a batch of operations (JSON, on the rest of the line) on the world being edited, or the one it
        // names as "world"; an open editor reads the file again at once, the batch one undo step.
        ["op", ..] => {
            for a in crate::level_op::script_op(line["op".len()..].trim(), play) {
                println!("script: op {a}");
            }
            ed.file_check = 0.0;
        }
        // Part 81: a quest of the world being edited read back as an outline, or an outline written into it (JSON on
        // the rest of the line; an open editor reads the file again at once). Part 124: `quest campaign read NAME`,
        // `quest campaign write {JSON}` (or worlds' numbers with commas for campaign), a quest across worlds.
        ["quest", w, ..] if matches!(*w, "read" | "write" | "campaign") || (w.contains(',') && w.split(',').all(|x| x.trim().is_empty() || x.trim().parse::<u32>().is_ok())) => {
            for a in crate::quest_outline::script_quest(line["quest".len()..].trim(), play.edit_pack()) {
                println!("script: quest {a}");
            }
            ed.file_check = 0.0;
        }
        // Part 79: where a placement by relation (words, or an operation's JSON) would put its pieces in the world being
        // played, its ground as the game has it now; nothing written (`op` with a "place" writes it).
        ["place", ..] => {
            for a in crate::level_op::script_place(line["place".len()..].trim(), play) {
                println!("script: place {a}");
            }
        }
        // Part 85: changes to look at first. `propose {JSON}` keeps a batch of operations as the world's proposal
        // instead of writing it (shown over the world at once); `proposal [read]`, `proposal accept N...|all`,
        // `proposal reject N...|all` and `proposal clear` as --level-proposal's (an open editor takes what is accepted
        // as one undo step); `proposal click accept|reject N|all` clicks the panel's button; `proposal shown` says what
        // the editor shows.
        ["propose", ..] => {
            for a in crate::proposal::script_propose(line["propose".len()..].trim(), play) {
                println!("script: propose {a}");
            }
            proposal_view::refresh(&mut ed, true);
        }
        ["proposal", "shown"] => println!("script: proposal {}", proposal_view::shown_json(&ed)),
        ["proposal", "click", act @ ("accept" | "reject"), rest @ ..] => match crate::proposal::Which::of(rest) {
            Ok(w) => {
                println!("script: proposal click {act} {}", rest.join(" "));
                proposal_view::aim(&mut ed, *act == "accept", w);
            }
            Err(e) => println!("script: proposal {}", serde_json::json!({"error": e, "fix": "proposal click accept|reject N or all"})),
        },
        ["proposal", act @ ("accept" | "reject"), rest @ ..] => match crate::proposal::Which::of(rest) {
            Ok(w) => {
                for a in proposal_view::act(&mut ed, play, *act == "accept", &w) {
                    println!("script: proposal {a}");
                }
            }
            Err(e) => println!("script: proposal {}", serde_json::json!({"error": e, "fix": format!("proposal {act} N... or all")})),
        },
        ["proposal", rest @ ..] => {
            let world = if ed.open { ed.pack } else { play.edit_pack() };
            for a in crate::proposal::command_words(world, rest) {
                println!("script: proposal {a}");
            }
            proposal_view::refresh(&mut ed, true);
        }
        // Part 80: the templates listed, or one filled in and put into the world being edited (or the one it names).
        ["template", "list" | "make", ..] => {
            for a in crate::templates::script_template(line["template".len()..].trim(), play.edit_pack()) {
                println!("script: template {a}");
            }
            ed.file_check = 0.0;
        }
        // Part 86: the quest map (quest_map.rs): `graph [campaign|W,W|W] [--quest NAME] [--flag N] [--picture FILE]
        // [--markdown FILE] [--no-solve]`, its JSON lines (no worlds given: the campaign that holds the world being
        // edited, else that world and the user's worlds its ways lead to); `graph open` and `graph close` the editor's
        // Quest map page, `graph click NODE` a node of it clicked where it is, `graph shown` what the page shows.
        ["graph", "open"] => quest_map_view::open(&mut ed),
        ["graph", "close"] => quest_map_view::close(&mut ed),
        ["graph", "shown"] => println!("script: graph {}", quest_map_view::shown_json(&ed)),
        ["graph", "click", ..] => {
            let rest = line["graph".len()..].trim();
            let node = rest["click".len()..].trim().trim_matches('"').to_string();
            quest_map_view::aim(&mut ed, &node);
        }
        ["graph", ..] => {
            for a in crate::quest_map::script(line["graph".len()..].trim(), if ed.open { ed.pack } else { play.edit_pack() }) {
                println!("script: graph {a}");
            }
        }
        // Part 125: the game's own quests from the disc's quest rows (`--level-game-quests`'s answers, one a line).
        ["gamequests", ..] => {
            for a in crate::game_quests::script(line["gamequests".len()..].trim(), &play.design) {
                println!("script: gamequests {a}");
            }
        }
        // Part 84: the story notes the world being edited is in (or a named world's, or the campaign's) read, or an
        // entry changed (`notes set flag 300 "..."`), or a JSON list of changes made, all or none.
        ["notes", ..] => {
            for a in crate::story_notes::script(line["notes".len()..].trim(), play.edit_pack()) {
                println!("script: notes {a}");
            }
        }
        ["talk", "read" | "write", ..] => {
            // Part 82: a character's talk read back as an outline, or one written (and the world read again at once).
            for a in crate::talk_outline::script(line["talk".len()..].trim(), play.edit_pack()) {
                println!("script: talk {a}");
            }
            ed.file_check = 0.0;
        }
        // Part 83: a place laid out in big steps (JSON on the rest of the line) in the world being edited, or the one
        // it names; an open editor reads the file again at once.
        ["layout", ..] => {
            for a in crate::play::layout::script(line["layout".len()..].trim(), play.edit_pack()) {
                println!("script: layout {a}");
            }
            ed.file_check = 0.0;
        }
        // Part 104: an interior made for a door (`interior OUTSIDE DOOR ...`, or `interior DOOR ...` for a door of the
        // world being edited), as `--level-interior` makes it; an open editor reads the file again at once. And where
        // the hero is in a house trip (`interior trip`: its world, whether it runs, the door he came in by).
        ["interior", "trip"] => {
            let came = play.progress.came_in.map_or("none".to_string(), |(w, d, s)| format!("world {w} door {d} {}", if s < 0 { "back" } else { "front" }));
            println!("script: interior trip {} | inside {} | came in {came} | fade {:.0}", if play.house_trip_running() { "running" } else { "none" }, play.world.user_interior(), play.fade.alpha);
        }
        ["interior", ..] => {
            println!("script: interior {}", crate::level_interior::script(line["interior".len()..].trim(), play.edit_pack()));
            ed.file_check = 0.0;
        }
        // Part 126: the world being edited (or the one named) dressed like a world of the game, and how it looks.
        ["dress", ..] => {
            for a in crate::play::style::dress_script(line["dress".len()..].trim(), play.edit_pack()) {
                println!("script: dress {a}");
            }
            ed.file_check = 0.0;
        }
        ["looks", ..] => {
            for a in crate::play::style::looks_script(line["looks".len()..].trim(), play.edit_pack()) {
                println!("script: looks {a}");
            }
        }
        ["hero"] => {
            let p = play.player.loco.position();
            // Part 59: and the world he is in (a land world says whose land it is).
            let land = play.world.land_of.map_or(String::new(), |u| format!(" (the land of user world {u})"));
            println!("script: hero at {:.2} {:.2} {:.2} in world {}{land}", p[0], p[1], p[2], play.world.pack);
        }
        ["haze"] => println!("script: haze {:?} from {} zones", play.atmos_out, play.world.atmos.len()),
        // The sky a user's world takes from a disc world (part 52): its dome and its haze's colour (None until read).
        ["sky"] => match play.user_sky() {
            Some((p, dome, Some(a))) => println!("script: sky world {p} dome {dome} colour ({:.0}, {:.0}, {:.0}, {:.0})", a[0], a[1], a[2], a[3]),
            Some((p, dome, None)) => println!("script: sky world {p} dome {dome} (its haze not read yet)"),
            None => println!("script: sky its own"),
        },
        // The wallet set (for tests of things that cost Neopoints), or shown.
        ["np", rest @ ..] => {
            if let Some(n) = rest.first().and_then(|v| v.parse::<i32>().ok()) {
                play.state.neopoints = n.max(0);
            }
            println!("script: {} NP", play.state.neopoints);
        }
        // Every enemy and boss of the world defeated (the developer menu's), and how a boss fight stands.
        ["defeat"] => println!("script: defeat: {} acted on in world {}", play.dev_kill_enemies(), play.world.pack),
        // The developer menu's god mode (the hero takes no harm), turned over.
        // The story's swap mode (SPEC-0053; the level action's words: tor, roberta, free or locked), for checks that
        // need Roberta with Tor (the Crokabek Shoot's scenario).
        ["swap", word] => match neopets_sim::level_edit::SWAP_WORDS.iter().position(|w| w == word) {
            Some(m) => {
                play.swap_mode = m as u32;
                println!("script: swap mode {m} ({word})");
            }
            None => println!("script: swap: tor, roberta, free or locked"),
        },
        ["god", rest @ ..] => {
            play.cheats.god = match rest.first() {
                Some(&"on") => true,
                Some(&"off") => false,
                _ => !play.cheats.god,
            };
            let line = format!("god mode {}", if play.cheats.god { "on" } else { "off" });
            println!("script: {line}");
            play.test_note(line);
        }
        // The play-test's tools (part 37): fly, an event fired by hand, the level's state reset, the panel shown or
        // hidden and given the mouse, and its log and watch printed.
        ["fly", rest @ ..] => {
            play.cheats.fly = match rest.first() {
                Some(&"on") => true,
                Some(&"off") => false,
                _ => !play.cheats.fly,
            };
            let line = format!("fly {}", if play.cheats.fly { "on" } else { "off" });
            println!("script: {line}");
            play.test_note(line);
        }
        ["fire", id] => match id.parse::<u32>() {
            Ok(n) if play.fire_event(n) => println!("script: event {n} fired"),
            _ => println!("script: there is no event {id} in this world"),
        },
        ["reset", "level"] => {
            panel.reset(play);
            println!("script: level state reset");
        }
        ["test", "panel", on] => panel.hidden = *on != "on",
        ["test", "mouse", on] => panel.mouse = *on == "on",
        ["test", "log"] => {
            for l in panel.log(play, crate::play::TEST_LOG) {
                println!("script: log {}", l.trim_start());
            }
        }
        ["test", "watch"] => {
            for l in panel.watch(play) {
                println!("script: watch {l}");
            }
        }
        // Part 38: the level's effects as they stand, and the particles alive.
        ["effects"] => {
            for l in play.effect_report() {
                println!("script: {l}");
            }
            println!("script: particles {}", play.effects.live_particles());
        }
        ["fight"] => println!("script: {}", play.fight_report()),
        // Part 56: the kits the Project has read so far (it reads the disc's worlds when the editor first opens).
        ["kits"] => {
            let (lines, reading) = add_win.kit_report();
            for l in &lines {
                println!("script: {l}");
            }
            println!("script: {} kits{}", lines.len(), if reading { " so far (the disc is still being read)" } else { "" });
        }
        // Part 45: the hero and what he rides, the movers and the animated added models as they stand.
        ["movers"] => {
            for l in play.mover_report() {
                println!("script: {l}");
            }
        }
        // Part 53: the level's puzzle pieces as they stand.
        ["puzzles"] => {
            for l in play.puzzle_report() {
                println!("script: puzzle {l}");
            }
        }
        // Part 39: the level's minigames as they stand, and the HUD clock.
        ["games"] => {
            for l in play.game_report() {
                println!("script: game {l}");
            }
        }
        // Part 48: the dig sites and the pickups taken for good.
        ["digs"] => {
            for l in play.dig_report() {
                println!("script: {l}");
            }
        }
        // Part 54: the hero's petpet and the world's wild petpets; an item put in the hero's items (a petpet's food).
        ["petpet"] => {
            for l in play.pet_report() {
                println!("script: {l}");
            }
        }
        ["give", id, rest @ ..] => match (id.parse::<u16>(), rest.first().map_or(Ok(1), |n| n.parse::<i32>())) {
            (Ok(id), Ok(n)) if n > 0 => {
                let held = play.script_give(id, n);
                println!("script: gave {n} of item {id} ({held} held)");
            }
            _ => println!("script: give ITEM [N]"),
        },
        ["lights"] => println!("script: hero lights {}{}", play.light_summary(), play.world.user_looks.hero_zone.map_or(String::new(), |id| format!(" (light zone {id})"))),
        // Part 50: the prompts, message, bar, Square caption, clock colour and book stations.
        ["story"] => {
            for l in play.story_report() {
                println!("script: story {l}");
            }
        }
        // Part 76: the open dialogue box's page as it is drawn (its lines), and words measured where the game shows
        // them (`textfit WHERE [BUTTON] WORDS`, as --level-text-fit).
        ["textbox"] => match art.as_deref() {
            Some(a) if play.dialogue_open && play.textbox.open => {
                for l in crate::text_fit::box_report(&a.f, &play.box_words, play.textbox.page()) {
                    println!("script: {l}");
                }
            }
            Some(_) => println!("script: textbox closed"),
            None => println!("script: textbox (no fonts)"),
        },
        ["textfit", place, ..] => match (art.as_deref(), menu.as_deref()) {
            (Some(a), Some(m)) => {
                let after = line.trim_start()["textfit".len()..].trim_start()[place.len()..].trim_start();
                let (button, words) = match after.split_once(' ') {
                    Some((b, rest)) if ["l1", "l2", "r1", "r2", "square", "cross", "circle", "triangle"].contains(&b) => (Some(b), rest),
                    _ => (None, after),
                };
                let measures = crate::text_fit::Measures { fe: &a.f, words: play.box_words, row_wrap: m.flow.rows.wrap, bar_width: m.flow.rows.bar_width, design: Some(&play.design) };
                let mut args = vec![words.to_string(), "--where".to_string(), place.to_string()];
                args.extend(button.map(|b| ["--button".to_string(), b.to_string()]).into_iter().flatten());
                for v in crate::text_fit::answers(&measures, &args) {
                    println!("script: textfit {v}");
                }
            }
            _ => println!("script: textfit (no fonts)"),
        },
        // The hero put on a spot, facing +z (for checks at places he can't walk to quickly).
        // `look X Z`: facing that point with the camera behind him (pictures). A conversation left open is closed.
        ["hero", "to", x, y, z, rest @ ..] => match (x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>(), rest) {
            (Ok(x), Ok(y), Ok(z), []) => {
                if play.script_hero_to([x, y, z], None) {
                    println!("script: hero to: an open conversation was closed with no answer (a question of two is answered with pad CIRCLE or pad TRIANGLE)");
                }
            }
            (Ok(x), Ok(y), Ok(z), ["look", lx, lz]) => match (lx.parse::<f32>(), lz.parse::<f32>()) {
                (Ok(lx), Ok(lz)) if (lx - x).hypot(lz - z) > 0.01 => {
                    let far = (lx - x).hypot(lz - z);
                    if play.script_hero_to([x, y, z], Some([(lx - x) / far, 0.0, (lz - z) / far])) {
                        println!("script: hero to: an open conversation was closed with no answer (a question of two is answered with pad CIRCLE or pad TRIANGLE)");
                    }
                }
                _ => println!("script: hero to X Y Z look X Z: the point to look at must be away from where he stands"),
            },
            _ => println!("script: hero to X Y Z [look X Z]"),
        },
        // The level's collision shapes near the hero.
        ["near", r] => {
            let p = play.player.loco.position();
            for l in play.world.near_report(p, r.parse().unwrap_or(10.0)) {
                println!("script: near: {l}");
            }
        }
        // Where the camera is, and the points' looping sounds: playing or not (a hidden window's sound is off).
        // The Timeline (part 31): shown, its playhead put (the preview on), played, stopped, a key moved, or its keys
        // and the preview's state printed.
        // The Project panel's folder (part 36): `project plants`, `project this world`.
        ["project", rest @ ..] if !rest.is_empty() => {
            let name = rest.join(" ");
            if !add_win.open_folder(&name) {
                println!("script: the Project panel has no folder {name}");
            }
        }
        ["timeline"] => {
            ed.tl.shown = true;
            ed.fl.shown = false;
        }
        ["timeline", "off"] => ed.tl.shown = false,
        ["timeline", "at", s] => {
            ed.tl.shown = true;
            ed.tl.script.push(ui::timeline::TlDo::At(s.parse().unwrap_or(0.0)));
        }
        ["timeline", "play"] => {
            ed.tl.shown = true;
            ed.tl.script.push(ui::timeline::TlDo::Play);
        }
        ["timeline", "stop"] => ed.tl.script.push(ui::timeline::TlDo::Stop),
        ["timeline", "move", i, s] => match (i.parse::<usize>(), s.parse::<f32>()) {
            (Ok(i), Ok(s)) => {
                ed.tl.shown = true;
                ed.tl.script.push(ui::timeline::TlDo::Move(i, s));
            }
            _ => println!("script: timeline move ACTION SECONDS"),
        },
        ["timeline", "keys"] => {
            for l in ui::timeline::report(&ed, play) {
                println!("script: {l}");
            }
        }
        // The flag browser (part 49): its tab in front (or not), which flags it lists (used or noted, on in the game,
        // all) and its page; a note on a flag or a value (kept in the levels folder's flags.txt; no words take it
        // away), and what it lists printed.
        ["flags"] => {
            ed.fl.shown = true;
            ed.tl.shown = false;
        }
        ["flags", "off"] => ed.fl.shown = false,
        ["flags", "show", m] => {
            ed.fl.mode = match *m {
                "used" => 0,
                "on" => 1,
                _ => 2,
            };
            ed.fl.page = 0;
            ed.fl.shown = true;
            ed.tl.shown = false;
        }
        ["flags", "page", n] => {
            if let Ok(n) = n.parse::<usize>() {
                ed.fl.page = n.saturating_sub(1);
            }
        }
        ["flags", "print"] => {
            for l in ui::flags_panel::report(&mut ed, play) {
                println!("script: {l}");
            }
        }
        ["flag", "note", n, rest @ ..] => match n.parse::<u32>() {
            Ok(f) => {
                let said = ui::flags_panel::note(&mut ed, Some(f), None, &rest.join(" "));
                println!("script: {said}");
            }
            Err(_) => println!("script: flag note N WORDS"),
        },
        ["value", "note", name, rest @ ..] => {
            let said = ui::flags_panel::note(&mut ed, None, Some(name), &rest.join(" "));
            println!("script: {said}");
        }
        // The player bot (part 75): on in this game toward goals (in real time; `--level-playtest` runs it headless),
        // its answer so far, or off.
        ["playtest"] => {
            for l in play.playbot_lines() {
                println!("script: playtest {l}");
            }
        }
        ["playtest", "off"] => {
            play.autopilot = None;
            println!("script: playtest off");
        }
        ["playtest", ..] => {
            let words = neopets_sim::playbot::split_words(&line);
            let world = play.edit_pack();
            match neopets_sim::playbot::parse_goals(&words[1..]).and_then(|g| play.playbot_on(world, g)) {
                Ok(()) => println!("script: playtest on in world {world}: {}", words[1..].join(" ")),
                Err(e) => println!("script: playtest: {e}"),
            }
        }
        // The user's quests as the game has them now (part 49): each one's step and state, and the journal's rows.
        ["quests"] => {
            for q in &play.progress.quests {
                println!("script: quest \"{}\" {} step {}", q.name, if q.done { "done" } else { "under way" }, q.step);
            }
            for r in play.journal_quests() {
                println!("script: journal \"{}\"{}{}: {} marker {:?}", r.name, if r.side { " (side)" } else { "" }, if r.done { " (done)" } else { "" }, r.objective.replace('\n', " / "), r.marker);
            }
            // Part 124: a quest whose step is done in another world, and the way there from this one.
            for q in play.progress.quests.iter().filter(|q| !q.done) {
                let Some(d) = play.quest_def(&q.name) else { continue };
                let w = d.quest.steps.get(&q.step).map_or(d.pack, |s| s.world.unwrap_or(d.pack));
                if w == play.edit_pack() {
                    continue;
                }
                match play.way_toward(w) {
                    Some((id, next)) => println!("script: way \"{}\" step {} in world {w}: piece {id} of world {} leads to world {next}", q.name, q.step, play.edit_pack()),
                    None => println!("script: way \"{}\" step {} in world {w}: no way there from world {}", q.name, q.step, play.edit_pack()),
                }
            }
        }
        // Part 70: the live link turned on or off for this run (File > AI live link keeps it for the next), or how it
        // stands.
        ["link", rest @ ..] => println!("script: {}", live_link::script(rest)),
        // Part 73: can the open world be finished, as the editor has it now (`--level-solve`); part 74: with the pieces
        // the hero can't get to in it as it is now.
        ["solve"] => {
            let reach = crate::play::reach::of_play(play, &ed.edits).unreached();
            let atlas = crate::level_tools::SolveAtlas::new().with_reach(ed.pack, &reach);
            let a = neopets_sim::level_solve::solve_world(ed.pack, &ed.edits, &atlas, neopets_sim::level_solve::MOST);
            for l in a.lines() {
                println!("script: {l}");
            }
        }
        // Part 77: fair fights and prices for the open world, as the editor has it now (`--level-balance`).
        ["balance"] => {
            let b = crate::level_balance::world(ed.pack, &ed.edits, &crate::level_tools::SolveAtlas::of(None));
            for l in b.lines() {
                println!("script: {l}");
            }
        }
        // Part 74: where the hero can go in the open world as it is now (`--level-reach`): sentences, or with `json`
        // its JSON lines.
        ["reach", rest @ ..] => {
            let map = crate::play::reach::of_play(play, &ed.edits);
            if rest.first() == Some(&"json") {
                for v in map.answers() {
                    println!("script: reach {v}");
                }
            } else {
                for l in map.said() {
                    println!("script: {l}");
                }
            }
        }
        // Part 78: the level's tests (as an event's `if` has them, `and` between them) looked at in the game as it is
        // now, a JSON line each `{test, holds, now}` (the tests kept with a world end their scripts with it).
        ["holds", ..] => match crate::world_tests::read_tests(line["holds".len()..].trim()) {
            Ok(tests) => {
                for t in &tests {
                    let (holds, now) = play.test_now(t);
                    println!("script: holds {}", serde_json::json!({"test": neopets_sim::level_edit::test_text(t), "holds": holds, "now": now}));
                }
            }
            Err(e) => println!("script: holds {}", serde_json::json!({"error": e, "fix": "holds TEST [and TEST...], as an event's `if` has them: holds flag 300 on and value gongs >= 3"})),
        },
        // Part 78: the open world's level report as the editor has it now (`--level-report`, without its pictures, the
        // player bot or the world's tests run; where the hero can go as part 74's `reach` has it), a JSON line each.
        ["report"] => {
            let reach = crate::level_report::Reach::of(&crate::play::reach::of_play(play, &ed.edits));
            for l in crate::level_report::script_report(ed.pack, &ed.edits, reach) {
                println!("script: report {l}");
            }
        }
        // Sculpting (part 32): on or off, the brush, its size and strength, the terrain's spacing, a stroke held at a
        // place, the sculpted ground taken away; and the land's height and slope at a place.
        ["sculpt", "on" | "off"] => {
            if ed.sculpt.on != (words[1] == "on") {
                sculpt_toggle(&mut ed);
            }
        }
        ["sculpt", "size", r] => ed.sculpt.size = r.parse::<f32>().unwrap_or(8.0).clamp(0.5, 200.0),
        ["sculpt", "strength", s] => ed.sculpt.strength = s.parse::<f32>().unwrap_or(4.0).clamp(0.01, 100.0),
        ["sculpt", "spacing", c] => {
            let c = Terrain::new(c.parse().unwrap_or(2.0)).cell;
            ed.respace(play, c);
        }
        ["sculpt", "clear"] => ed.flatten_all(play),
        ["sculpt", "at", x, z, rest @ ..] => match (x.parse::<f32>(), z.parse::<f32>()) {
            (Ok(x), Ok(z)) => {
                let s = rest.first().and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
                ed.stroke_at(play, x, z, s);
            }
            _ => println!("script: sculpt at X Z [SECONDS]"),
        },
        ["sculpt", b] if Brush::from_name(b).is_some() => ed.sculpt.brush = Brush::from_name(b).unwrap_or(Brush::Raise),
        // The plant brush (part 36): on or off, its plant, size, density, spacing and scales, a stroke held at a place
        // (or taking plants away there).
        ["plants", "on" | "off"] => {
            if ed.planting.on != (words[1] == "on") {
                plant_toggle(&mut ed);
            }
        }
        ["plants", "world", w, "key", k] => match (w.parse::<u32>(), k.parse::<u32>()) {
            (Ok(w), Ok(k)) if neopets_sim::foliage::kind(k).is_some() => plant_pick(&mut ed, w, k, neopets_sim::foliage::key_name(k)),
            _ => println!("script: plants world PACK key KEY (a key that builds plants)"),
        },
        ["plants", "size", r] => ed.planting.brush.radius = r.parse::<f32>().unwrap_or(8.0).clamp(0.25, 200.0),
        ["plants", "density", n] => ed.planting.brush.density = n.parse::<f32>().unwrap_or(2.0).clamp(0.0, 400.0),
        ["plants", "apart", a] => ed.planting.brush.apart = a.parse::<f32>().unwrap_or(4.0).clamp(0.0, 100.0),
        ["plants", "scale", lo, hi] => ed.planting.brush.scale = [lo.parse::<f32>().unwrap_or(1.0).clamp(0.05, 20.0), hi.parse::<f32>().unwrap_or(1.0).clamp(0.05, 20.0)],
        ["plants", "at" | "erase", x, z, rest @ ..] => match (x.parse::<f32>(), z.parse::<f32>()) {
            (Ok(x), Ok(z)) => {
                let s = rest.first().and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
                let n = ed.plants_at(play, x, z, s, words[1] == "erase");
                println!("script: plants {} at {x} {z}: {n} painted plants in the world", if words[1] == "erase" { "taken away" } else { "painted" });
            }
            _ => println!("script: plants at|erase X Z [SECONDS]"),
        },
        // The navigation meshes (part 42): drawn or not, and what they are.
        ["nav", "on" | "off"] => ed.nav_shown = words[1] == "on",
        ["nav", "walkers"] => {
            let lines = play.nav_walkers();
            println!("script: {} walkers in world {}", lines.len(), play.world.pack);
            for l in lines {
                println!("script: {l}");
            }
        }
        ["nav", rest @ ..] => println!("script: {}", script_nav(play, rest)),
        // Where things are (part 68; play/query.rs): `query height X Z`, `query walk ...`, `free`, `near`, `line`, answered
        // from the world as it is now, as `--level-query --json` answers them.
        ["query", rest @ ..] => {
            let q = serde_json::Value::Array(rest.iter().map(|w| serde_json::Value::String(w.to_string())).collect());
            println!("script: query {}", crate::play::query::answer_live(play, &q));
        }
        // The texture brush (part 40): on or off, its look (a floor look, a disc world's ground texture or the floor's
        // own), its repeat, size and strength, a stroke held at a place (or taking its look away there), the layers'
        // weights at a place, and the ground textures read from the disc so far.
        ["texture", "on" | "off"] => {
            if ed.texturing.on != (words[1] == "on") {
                texture_toggle(&mut ed);
            }
        }
        ["texture", "world", w, "group", g, rest @ ..] => match (w.parse::<u32>(), g.parse::<u32>()) {
            (Ok(w), Ok(g)) => {
                let r = match rest {
                    ["repeat", s] => s.parse::<f32>().unwrap_or(neopets_sim::terrain::TEXTURE_REPEAT),
                    _ => neopets_sim::terrain::TEXTURE_REPEAT,
                };
                texture_brush(&mut ed, 0, Some(GroundTexture { pack: w, group: g }), r);
            }
            _ => println!("script: texture world PACK group GROUP [repeat S]"),
        },
        ["texture", "look", l, rest @ ..] => match neopets_sim::level_edit::GROUNDS.iter().position(|g| g == l) {
            Some(look) => {
                let r = match rest {
                    ["repeat", s] => s.parse::<f32>().unwrap_or(neopets_sim::terrain::LOOK_REPEAT),
                    _ => neopets_sim::terrain::LOOK_REPEAT,
                };
                texture_brush(&mut ed, look as u32, None, r);
            }
            None => println!("script: texture look {} [repeat S]", neopets_sim::level_edit::GROUNDS.join("|")),
        },
        ["texture", "floor"] => {
            ed.texturing.floor = true;
            if !ed.texturing.on {
                texture_toggle(&mut ed);
            }
        }
        ["texture", "size", r] => ed.texturing.size = r.parse::<f32>().unwrap_or(4.0).clamp(0.5, 200.0),
        ["texture", "strength", s] => ed.texturing.strength = s.parse::<f32>().unwrap_or(2.0).clamp(0.01, 100.0),
        ["texture", "at" | "erase", x, z, rest @ ..] => match (x.parse::<f32>(), z.parse::<f32>()) {
            (Ok(x), Ok(z)) => {
                let s = rest.first().and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
                let changed = ed.texture_at(play, x, z, s, words[1] == "erase");
                println!("script: texture {} at {x} {z}: {}", if words[1] == "erase" { "taken away" } else { "painted" }, if changed { "the ground's weights changed" } else { "nothing changed" });
            }
            _ => println!("script: texture at|erase X Z [SECONDS]"),
        },
        ["texture", "weights", x, z] => match (x.parse::<f32>(), z.parse::<f32>(), ed.edits.terrain.as_ref()) {
            (Ok(x), Ok(z), Some(t)) => {
                let layers: Vec<String> = t
                    .layers
                    .iter()
                    .map(|(k, l)| format!("layer {k} ({}) {:.2}", neopets_sim::level_edit::layer_text(l), t.weight_at(*k, x, z)))
                    .collect();
                println!("script: texture weights at {x} {z}: {}; {} painted blocks", if layers.is_empty() { "no layers".to_string() } else { layers.join(", ") }, t.painted().count());
            }
            (_, _, None) => println!("script: this world's ground has no terrain"),
            _ => println!("script: texture weights X Z"),
        },
        ["texture", "read"] => println!("script: ground textures: {}", ground_textures.report()),
        ["land", x, z] => match (x.parse::<f32>(), z.parse::<f32>(), play.world.flat_land()) {
            (Ok(x), Ok(z), Some(land)) => {
                let n = land.normal(x, z);
                println!("script: land at {x} {z}: height {:.2}, slope {:.0} degrees{}", land.height(x, z), n[1].clamp(-1.0, 1.0).acos().to_degrees(), if n[1] < neopets_sim::level_edit::LAND_STEEP { " (too steep to walk up)" } else { "" });
            }
            (_, _, None) => println!("script: this world has no land of its own"),
            _ => println!("script: land X Z"),
        },
        ["anims", who] => {
            let who = if who.eq_ignore_ascii_case("hero") { None } else { who.parse::<u32>().ok() };
            println!("script: {}", play.anims_report(who));
        }
        ["eye"] => {
            let (e, f, _, _) = play.camera();
            println!("script: eye at {:.2} {:.2} {:.2} looking {:.2} {:.2} {:.2}", e[0], e[1], e[2], f[0], f[1], f[2]);
        }
        // Part 87: the mode on, or none; a mode turned on or off as an event's mode action does.
        ["mode"] => println!("script: {}", play.mode_report()),
        // Part 88: the HUD's score and lives, the bests this world keeps and the lists' picks.
        ["score"] => println!("script: {}", play.score_report()),
        // Part 89: the things spawned standing.
        ["spawned"] => println!("script: {}", play.spawned_report()),
        // Part 90: the hits counted and the touches standing.
        ["hits"] => println!("script: {}", play.hits_report()),
        // Part 91: the end screen up, and its buttons as the pad's (Circle retries, Triangle closes it).
        ["end"] => println!("script: {}", play.end_report()),
        // Part 91: the game saved into slot N of the test save file (NEOPETS_SAVE_FILE; never the player's own saves) as
        // the save screen saves it: the slot, and beside it the quests, values and bests.
        ["save", n] => match (n.parse::<usize>(), crate::envs::var("NEOPETS_SAVE_FILE")) {
            (Ok(k @ 1..=4), Ok(path)) => {
                let mut file = crate::read_save(&path).unwrap_or_default();
                play.write_slot(file.slot_mut(k - 1), &crate::save_date());
                play.progress.world = play.user_world_place();
                match crate::play::quests::keep_progress(&path, &file.slots[k - 1], &play.progress).and_then(|_| crate::write_save(&path, &file)) {
                    Ok(()) => println!("script: saved slot {k} of {path}"),
                    Err(e) => println!("script: the save failed: {e}"),
                }
            }
            (Ok(1..=4), Err(_)) => println!("script: save writes only a test save file: set NEOPETS_SAVE_FILE"),
            _ => println!("script: save takes a slot, 1 to 4"),
        },
        // Part 91: slot N of the test save file loaded as the Load page loads it (its quests, values and bests with it,
        // and back into the user's world it was saved in), on the next play frame.
        ["load", n] => match (n.parse::<usize>(), crate::envs::var_os("NEOPETS_SAVE_FILE")) {
            (Ok(k @ 1..=4), Some(_)) => {
                if let Ok(mut l) = crate::SCRIPT_LOAD.lock() {
                    *l = Some(k);
                }
                run.next = Some(now + 6.0);
            }
            (Ok(1..=4), None) => println!("script: load reads only a test save file: set NEOPETS_SAVE_FILE"),
            _ => println!("script: load takes a slot, 1 to 4"),
        },
        ["mode", id, w @ ("on" | "off")] => match id.parse::<u32>() {
            Ok(id) if *w == "on" && play.world.user_modes.contains_key(&id) => play.mode_start(id),
            Ok(id) if *w == "off" => {
                if play.world.mode_on.is_some_and(|(m, _)| m == id) {
                    play.mode_end("the script's mode off");
                }
            }
            _ => println!("script: there is no mode {id} here"),
        },
        ["sounds"] => {
            for l in play.sounds_report() {
                println!("script: {l}");
            }
        }
        // Part 41: a sound given the user's own name (nothing after the cue takes it away), the names printed, and a
        // sound played as the Sounds folder plays it (its bank put in a sound slot and read first).
        ["sound", "name", b, c, name @ ..] => match (b.parse::<u32>(), c.parse::<u32>()) {
            (Ok(b), Ok(c)) if (neopets_sim::level_edit::SOUND_BANKS.0..=neopets_sim::level_edit::SOUND_BANKS.1).contains(&b) => {
                let said = name_sound(&mut ed, b, c, &name.join(" "));
                println!("script: {said}");
            }
            _ => println!("script: sound name BANK CUE NAME (a bank is 347 to 490)"),
        },
        // Part 71: the user's names for the disc's things (names.txt, `thing_names`): those whose names and tags hold
        // the words (none: every one), a thing named (checked against the catalogue, as `--level-name` does) and a
        // name taken away. The Project panel reads the file again within a second.
        ["names", "find", rest @ ..] => {
            let (names, problems) = crate::thing_names::load();
            for p in &problems {
                println!("script: {}:{}: {}", crate::thing_names::shown_path(), p.line, p.message);
            }
            let found = names.find(None, &neopets_sim::names::search_words(rest));
            println!("script: {} named things in {}, {} found", names.things.len(), crate::thing_names::shown_path(), found.len());
            for (k, n) in found {
                println!("script: {}", neopets_sim::names::line(k, n));
            }
        }
        ["names", how @ ("set" | "clear"), rest @ ..] => match neopets_sim::names::Key::read(rest) {
            Ok((key, used)) => {
                let after = &rest[used..];
                let answer = if *how == "clear" {
                    crate::thing_names::clear_name(key.kind, &key.numbers)
                } else {
                    let (name, tags) = match after.iter().position(|w| w.eq_ignore_ascii_case("tags")) {
                        Some(at) => (after[..at].join(" "), Some(neopets_sim::names::tags(&after[at + 1..].join(" ")))),
                        None => (after.join(" "), None),
                    };
                    crate::thing_names::set_name(key.kind, &key.numbers, Some(name.as_str()).filter(|n| !n.trim().is_empty()), tags.as_deref())
                };
                match answer {
                    Ok(v) if *how == "clear" => println!("script: {} {}", key, if v["cleared"].as_bool() == Some(true) { "has no name now" } else { "had no name" }),
                    Ok(v) => println!("script: named {}", v["line"].as_str().unwrap_or("")),
                    Err(e) => println!("script: {} ({})", e["error"].as_str().unwrap_or(""), e["fix"].as_str().unwrap_or("")),
                }
            }
            Err(e) => println!("script: names set KIND NUMBERS NAME [tags A, B] or names clear KIND NUMBERS: {e}"),
        },
        ["sound", "names"] => {
            load_sound_names(&mut ed);
            println!("script: {} sound names in {}", ed.sound_names.len(), sound_names_path().display());
            for ((b, c), n) in &ed.sound_names {
                println!("script: sound {b} {c} \"{n}\"");
            }
        }
        ["sound", "play", b, c] => match (b.parse::<u32>(), c.parse::<u32>()) {
            (Ok(b), Ok(c)) if (neopets_sim::level_edit::SOUND_BANKS.0..=neopets_sim::level_edit::SOUND_BANKS.1).contains(&b) => {
                play.preview_sound(b, c);
                println!("script: {} asked for", sound_label(&ed, Some(b), c));
            }
            _ => println!("script: sound play BANK CUE (a bank is 347 to 490)"),
        },
        // Part 47: an item used as the quick panel uses it (`screen`: the item screen's use, its refusal cue with it),
        // and the party as it stands.
        ["use", id, rest @ ..] => match id.parse::<u16>() {
            Ok(id) if rest.first() == Some(&"screen") => {
                play.item_command(&crate::menus::Command::UseItem(id));
                println!("script: used item {id} from the item screen: {} ({:?} held)", play.last_pickup, play.state.items.get(&id));
            }
            Ok(id) => {
                play.diag_use(id);
                println!("script: used item {id}: {} ({:?} held)", play.last_pickup, play.state.items.get(&id));
            }
            Err(_) => println!("script: use ITEM [screen]"),
        },
        ["party"] => println!("script: party: {}", play.party_report()),
        ["characters"] => {
            let all = play.characters_here();
            println!("script: {} characters in world {} ({})", all.len(), play.world.pack, play.added_states());
            for (name, p, added) in all {
                println!("script: character \"{name}\" at {:.1} {:.1} {:.1}{}", p[0], p[1], p[2], if added { " (added)" } else { "" });
            }
        }
        // Part 102: the hero put beside the character of that name here (its own or an added one), facing it, for a
        // talk (`hero by "NAME"`).
        ["hero", "by", ..] => {
            let name = line.trim_start()["hero".len()..].trim_start()["by".len()..].trim().trim_matches('"').to_lowercase();
            let pos = play.player.loco.position();
            let d2 = |p: [f32; 3]| (p[0] - pos[0]).powi(2) + (p[2] - pos[2]).powi(2);
            let found = play.characters_here().into_iter().filter(|(n, _, _)| n.trim().to_lowercase() == name).min_by(|a, b| d2(a.1).total_cmp(&d2(b.1)));
            match found {
                Some((n, p, _)) => {
                    let (dx, dz) = (pos[0] - p[0], pos[2] - p[2]);
                    let len = dx.hypot(dz);
                    let (ux, uz) = if len > 0.01 { (dx / len, dz / len) } else { (0.0, -1.0) };
                    play.player.loco.teleport([p[0] + ux * 1.8, p[1], p[2] + uz * 1.8], [-ux, 0.0, -uz]);
                    println!("script: hero by \"{n}\" at {:.1} {:.1} {:.1}", p[0], p[1], p[2]);
                }
                None => println!("script: no character \"{name}\" here (characters lists them)"),
            }
        }
        // Part 102: the current world's land's script (`--level-script-info`), a line each.
        ["scriptinfo"] => {
            let world = play.world.land_of.unwrap_or(play.world.pack);
            for v in crate::script_info::info(world) {
                println!("script: scriptinfo {}", crate::script_info::said(&v));
            }
        }
        ["townsfolk"] => {
            let folk = play.townsfolk();
            println!("script: {} townsfolk in world {}", folk.len(), play.world.pack);
            for (name, p) in folk {
                println!("script: townsfolk \"{name}\" at {:.1} {:.1} {:.1}", p[0], p[1], p[2]);
            }
        }
        ["pad", b, rest @ ..] => {
            let s = rest.first().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0).clamp(0.0, 600.0);
            if !crate::bindings::script_pad(b, s) {
                println!("script: there is no pad button {b}");
            }
            run.next = Some(now + 0.3 + s);
        }
        ["key", k] => match script_key(k) {
            Some(k) => {
                keys.press(k);
                run.held.push(k);
            }
            None => println!("script: there is no key {k}"),
        },
        // (An editor already open, as `world open` leaves it once the world is there, is asked for nothing: the ask
        // would wait until the next `play` closed it and open it again at once, the game paused under it.)
        ["editor"] => {
            if !ed.open {
                ed.reopen = true;
            }
            run.next = Some(now + 1.0);
        }
        ["world", "open", n] => match n.parse::<u32>() {
            Ok(n) if crate::play::quests::is_user_world(n) => {
                play.enter_user_world(n, None);
                ed.reopen = true;
                run.load = Some((n, now));
            }
            _ => println!("script: {n} isn't one of the user's worlds (91000 and up; world warp goes to the disc's)"),
        },
        ["world", "warp", n, rest @ ..] => match n.parse::<u32>() {
            Ok(n) => {
                play.edit_warp = Some((n, rest.first().and_then(|v| v.parse().ok()).unwrap_or(0)));
                run.load = Some((n, now));
            }
            Err(_) => println!("script: world warp NUMBER [ENTRY]"),
        },
        ["play", ..] | ["world", "new"] | ["world", "import", ..] => {
            ed.test_do.push(line.clone());
            run.next = Some(now + 2.0);
        }
        // Part 51: the title (the game ended as Quit ends it, a new game waiting behind it), the campaign chosen there
        // or started here, how the game stands against it, a map picture of this world, and the front-end pages.
        ["title"] => {
            play.teardown_wanted = true;
            run.title = true;
            run.next = Some(now + 3.0);
            println!("script: the game ended, as Quit ends it");
        }
        ["campaign", "on" | "off"] => match menu.as_deref_mut() {
            Some(m) if m.flow.campaign_name.is_some() => {
                m.flow.campaign_on = words[1] == "on";
                println!("script: the title's New Game starts {}", if m.flow.campaign_on { "the campaign" } else { "the game's own new game" });
            }
            _ => println!("script: there is no campaign (campaign.txt in the levels folder)"),
        },
        ["campaign", "new"] => match crate::play::campaign::read() {
            Some(c) => {
                println!("script: {}", play.start_campaign(&c));
                if let Some((w, _)) = c.start {
                    run.load = Some((w, now));
                }
            }
            None => println!("script: there is no campaign to start"),
        },
        ["campaign"] => match crate::play::campaign::read() {
            Some(c) => println!("script: {}", play.campaign_report(&c)),
            None => println!("script: there is no campaign"),
        },
        ["mapshot", rest @ ..] => {
            let n: Vec<f32> = rest.iter().filter_map(|w| w.parse().ok()).collect();
            let rect = (n.len() == 4).then(|| [n[0], n[1], n[2], n[3]]);
            println!("script: {}", shots.ask(play, rect));
            run.shooting = shots.busy();
        }
        ["page"] => match menu.as_deref() {
            Some(m) => {
                let first = m.flow.credit_rows.iter().find_map(|r| r.0.as_ref()).map(|t| String::from_utf8_lossy(t).into_owned());
                let user = m.flow.user_map.as_ref().map_or(String::new(), |u| format!(", the user's map of world {} with {} icons", u.pack, u.icons.len()));
                println!("script: page {} (map area {}{user}; {} credit rows, the first \"{}\")", m.flow.current, m.flow.map.area, m.flow.credit_rows.len(), first.unwrap_or_default());
            }
            None => println!("script: there are no front-end pages"),
        },
        ["page", p] => match (menu.as_deref_mut(), art.as_deref()) {
            (Some(m), Some(a)) => {
                m.flow.map_view = play.map_view();
                m.flow.set_user_map(play.user_map());
                m.flow.user_quests = play.journal_quests();
                if *p == "play" {
                    m.flow.set(&a.f, crate::menus::PLAY);
                } else if *p == "title" {
                    m.flow.set(&a.f, crate::menus::TITLE);
                } else {
                    m.flow.trace_open(&a.f, p);
                }
                println!("script: page {p}: front-end record {} (map area {})", m.flow.current, m.flow.map.area);
            }
            _ => println!("script: there are no front-end pages"),
        },
        // The mouse, as NEOPETS_EDITOR_TEST's: `at U V` (fractions of the window), and its left button `down` and
        // `up` (with `grab` and `move`, a handle dragged); `down right` and `up right` its right button (report 383).
        ["at", u, v] => {
            if let (Ok(u), Ok(v)) = (u.parse::<f32>(), v.parse::<f32>()) {
                ed.test_cursor = Some(Vec2::new(u, v));
            }
        }
        ["down"] => mouse.press(MouseButton::Left),
        ["up"] => mouse.release(MouseButton::Left),
        ["down", "right"] => mouse.press(MouseButton::Right),
        ["up", "right"] => mouse.release(MouseButton::Right),
        // A double click where the cursor is: down and up now and again over the next frames.
        ["double"] => {
            mouse.press(MouseButton::Left);
            run.clicks = vec![false, true, false];
        }
        _ => ed.test_do.push(line.clone()),
    }
}

/// NEOPETS_EDITOR_TEST="9:at 0.5 0.6;9.2:down;9.6:at 0.55 0.6;10:up;11:wheel 1;12:box" (diagnostic): the editor's
/// mouse and buttons from a script, seconds after the start, for checks in a hidden window. `at u v` puts the cursor
/// at those fractions of the window (the panels are clicked by it too), `down` and `up` press and release the left
/// button, and `box`, `ramp`, `field k v` (number k, 0 to 8: x y z, heading pitch roll, sizes; set to v), `nudge k v`
/// (v added to it), `delete`, `copy`, `active on|off`, `reset`, `floor`, `hidden`, `undo`, `tool hand|move|rotate|
/// scale`, `local`, `pivot`, `focus` and `help` do what the panels and the keys do; `shift` holds Shift down until
/// the next `shift`; `event ...` makes and changes event areas (`event_test`). The camera's (`wheel n`, `orbit dx dy`, `pan dx dy`, `gizmo k`) are `ui::editor_view`'s and the
/// Project's (`add ...`) `level_add::add_input`'s.
pub fn editor_test(time: Res<Time<bevy::time::Real>>, mut mouse: ResMut<ButtonInput<MouseButton>>, mut ed: ResMut<Editor>, mut plan: Local<Option<Vec<(f32, String, bool)>>>) {
    let plan = plan.get_or_insert_with(|| {
        crate::envs::var("NEOPETS_EDITOR_TEST")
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
            ["down", "right"] => mouse.press(MouseButton::Right),
            ["up", "right"] => mouse.release(MouseButton::Right),
            _ => ed.test_do.push(act.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world's edits from a level's text (synthetic).
    fn level(text: &str) -> Edits {
        let (e, errors) = Edits::parse(&format!("neo-rs level 1\n{text}"));
        assert!(errors.is_empty(), "{text}");
        e
    }

    /// Report 406: a world's kept undo and redo steps written to their folder and read back as they were; written
    /// again with fewer, the states no longer named go; with none, the folder goes.
    #[test]
    fn kept_steps_are_written_and_read_back() {
        let dir = std::env::temp_dir().join(format!("neopets-history-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (a, b, c) = (level(""), level("solid 1 box at 0 0 10 size 4 2 4\n"), level("solid 1 box at 0 0 10 size 4 2 4\nsolid 2 box at 5 0 10 size 1 1 1\n"));
        let kept = Kept { undo: vec![a.clone(), b.clone()], redo: vec![a.clone()], now: state_of(&c) };
        write_history_in(&dir, &kept).unwrap();
        assert_eq!(read_history_in(&dir), Some(kept.clone()));
        // a is named twice but written once: three states and the list.
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 4);
        let fewer = Kept { undo: vec![b.clone()], redo: Vec::new(), now: state_of(&c) };
        write_history_in(&dir, &fewer).unwrap();
        assert_eq!(read_history_in(&dir), Some(fewer));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3);
        // A state gone from the folder: the steps are dropped, not guessed at.
        let gone = state_name(&state_of(&b));
        std::fs::remove_file(dir.join(format!("{gone}.txt"))).unwrap();
        assert_eq!(read_history_in(&dir), None);
        write_history_in(&dir, &Kept { now: state_of(&c), ..Kept::default() }).unwrap();
        assert!(!dir.exists());
    }

    /// Report 406: the steps brought back as the editor opens: as they were when the world is as the editor left it; when
    /// its file changed meanwhile, that change is one more undo step and the redo steps go. Past `HISTORY_KEPT` the
    /// oldest undo steps go.
    #[test]
    fn kept_steps_come_back_and_a_change_made_meanwhile_is_one_more() {
        let (a, b, c) = (level(""), level("solid 1 box at 0 0 10 size 4 2 4\n"), level("solid 1 box at 1 0 10 size 4 2 4\n"));
        let mut kept = HashMap::new();
        kept.insert(7, Kept { undo: vec![a.clone()], redo: vec![c.clone()], now: state_of(&b) });
        assert_eq!(history_back(&mut kept, 7, &state_of(&b)), (vec![a.clone()], vec![c.clone()], false));
        assert!(kept.is_empty());
        assert_eq!(history_back(&mut kept, 7, &state_of(&b)), (Vec::new(), Vec::new(), false));
        kept.insert(7, Kept { undo: vec![a.clone()], redo: vec![c.clone()], now: state_of(&b) });
        assert_eq!(history_back(&mut kept, 7, &state_of(&c)), (vec![a.clone(), b.clone()], Vec::new(), true));
        let (mut undo, mut redo) = (vec![a.clone(); HISTORY_KEPT + 3], vec![b.clone(); HISTORY_KEPT + 1]);
        undo.push(c.clone());
        trim_history(&mut undo, &mut redo);
        assert_eq!((undo.len(), redo.len(), undo.last()), (HISTORY_KEPT, HISTORY_KEPT, Some(&c)));
        // A state's name follows what it holds, its land too.
        let land = (String::from("x"), Some(vec![1u8, 2]));
        assert_ne!(state_name(&land), state_name(&(String::from("x"), None)));
        assert_eq!(state_name(&land).len(), 16);
    }

    /// Part 87: the Hierarchy's mode label keeps whole words.
    #[test]
    fn mode_labels_keep_whole_words() {
        use neopets_sim::level_edit::{Mode, ModeCamera, ModeControls, Place};
        let place = Place { at: [0.0; 3], turn: [0.0; 3], size: [1.0; 3] };
        let mut m = Mode::new(place);
        assert_eq!(mode_label(&m), "nothing taken");
        (m.camera, m.controls) = (Some(ModeCamera::Fixed), Some(ModeControls::Still));
        assert_eq!(mode_label(&m), "camera fixed controls none");
        (m.camera, m.distance, m.controls, m.hide) = (Some(ModeCamera::Follow), 10.0, Some(ModeControls::Aim), true);
        assert_eq!(m.settings(), "camera follow 10 controls aim hide");
        assert_eq!(mode_label(&m), "camera follow 10 controls aim...");
    }

    #[test]
    fn versions_are_named_by_time_and_kind_and_times_said_plainly() {
        // Part 64: `<seconds>-saved.txt` and `<seconds>-opened.txt`; anything else in the folder isn't a version.
        assert_eq!(version_name("1796936781-saved.txt"), Some((1_796_936_781, true)));
        assert_eq!(version_name("1796936767-opened.txt"), Some((1_796_936_767, false)));
        for other in ["1796936781-saved.land", "1796936781.txt", "x-saved.txt", "1796936781-kept.txt", "notes.txt"] {
            assert_eq!(version_name(other), None, "{other}");
        }
        let now = 1_000_000;
        assert_eq!(ago(now - 5, now), "just now");
        assert_eq!(ago(now - 600, now), "10 min ago");
        assert_eq!(ago(now - 3 * 3600, now), "3 hours ago");
        assert_eq!(ago(now - 4 * 86_400, now), "4 days ago");
        // A time ahead of the clock (a clock set back) is "just now", not a wrap.
        assert_eq!(ago(now + 50, now), "just now");
        // A version keeps the level text and the land's heights apart: a world with no terrain has none.
        let edits = Edits::parse("name \"Files\"\nstart at 0 0 0\n").0;
        let (text, land) = state_of(&edits);
        assert!(text.contains("name \"Files\"") && land.is_none());
        assert_eq!(Edits::parse(&text).0, edits);
    }

    #[test]
    fn a_move_along_a_world_axis_lands_the_point_on_the_grid() {
        // From x 0.3 a drag of 0.9 along +x lands on 1 (a move of 0.7); along -x a drag of 0.9 lands on -1 (1.3 on).
        assert!((grid_move(Vec3::new(0.3, 0.0, 0.0), Vec3::X, 0.9, 1.0) - 0.7).abs() < 1e-5);
        assert!((grid_move(Vec3::new(0.3, 0.0, 0.0), Vec3::NEG_X, 0.9, 1.0) - 1.3).abs() < 1e-5);
        // A half step grid, and the point's own height along y.
        assert!((grid_move(Vec3::new(0.0, 2.2, 0.0), Vec3::Y, 0.2, 0.5) - 0.3).abs() < 1e-5);
        // A turned axis moves in whole steps from where it was.
        let turned = Vec3::new(1.0, 0.0, 1.0).normalize();
        assert!((grid_move(Vec3::new(0.3, 0.0, 0.0), turned, 1.6, 1.0) - 2.0).abs() < 1e-5);
    }

    #[test]
    fn the_grid_settings_read_and_write_back_keeping_other_lines() {
        let old = "# mine\nfavourite model 3 4\ngrid_step 0.5\ngrid_snap on\n";
        let g = GridSet::read(old);
        assert_eq!(g, GridSet { step: 0.5, angle: 15.0, snap: true, shown: false });
        // Out of range or broken numbers keep the default.
        assert_eq!(GridSet::read("grid_step 0\ngrid_angle x\n"), GridSet::default());
        let text = GridSet { step: 2.0, angle: 45.0, snap: false, shown: true }.into_text(old);
        assert!(text.starts_with("# mine\nfavourite model 3 4\n"), "{text}");
        assert!(!text.contains("grid_step 0.5"), "{text}");
        assert_eq!(GridSet::read(&text), GridSet { step: 2.0, angle: 45.0, snap: false, shown: true });
        // The buttons' steps go round.
        assert_eq!(GridSet::next(&GRID_STEPS, 1.0), 2.0);
        assert_eq!(GridSet::next(&GRID_STEPS, 10.0), 0.1);
        assert_eq!(GridSet::next(&ANGLE_STEPS, 7.0), 15.0);
    }

    #[test]
    fn the_layers_hidden_are_kept_with_the_other_settings() {
        // Part 43: the Layers' line among the grid's and the favourites', each kept by the others.
        let old = "# mine\nfavourite model 3 4\nlayers_hidden lamp solid\ngrid_step 0.5\n";
        assert_eq!(read_layers(old), ["lamp", "solid"].map(String::from).into_iter().collect());
        let text = layers_text(old, &["event".to_string()].into_iter().collect());
        assert_eq!(text, "# mine\nfavourite model 3 4\ngrid_step 0.5\nlayers_hidden event\n");
        assert_eq!(GridSet::read(&text).step, 0.5);
        assert!(GridSet { step: 2.0, ..GridSet::default() }.into_text(&text).contains("layers_hidden event\n"));
        assert!(crate::level_add::favourites_text(&text, &[]).contains("layers_hidden event\n"));
        // Every kind shown: no line.
        assert_eq!(layers_text(&text, &Default::default()), "# mine\nfavourite model 3 4\ngrid_step 0.5\n");
        assert!(read_layers("layers_hiddenx solid\n").is_empty());
    }

    #[test]
    fn a_measured_line_says_its_length_across_and_up() {
        let t = measure_text(Vec3::new(1.0, 0.0, 1.0), Vec3::new(4.0, 4.0, 5.0));
        assert_eq!(t, "Measured 6.4: across the ground 5, up 4 (x 3, y 4, z 4)");
    }

    #[test]
    fn a_ray_finds_the_nearest_point_on_an_axis() {
        // The X axis through (1, 2, 3), and a ray straight down through x = 4 a little in front of it.
        let t = line_param(Vec3::new(1.0, 2.0, 3.0), Vec3::X, Vec3::new(4.0, 10.0, 3.5), Vec3::NEG_Y).unwrap();
        assert!((t - 3.0).abs() < 1e-5, "{t}");
        // A ray along the axis has no nearest point.
        assert_eq!(line_param(Vec3::ZERO, Vec3::X, Vec3::new(0.0, 1.0, 0.0), Vec3::X), None);
    }

    #[test]
    fn the_screen_tests_find_a_line_and_a_square() {
        assert!((segment_distance(Vec2::new(5.0, 3.0), Vec2::ZERO, Vec2::new(10.0, 0.0)) - 3.0).abs() < 1e-5);
        // Past the end the distance is to the end.
        assert!((segment_distance(Vec2::new(13.0, 4.0), Vec2::ZERO, Vec2::new(10.0, 0.0)) - 5.0).abs() < 1e-5);
        let square = [Vec2::ZERO, Vec2::new(4.0, 0.0), Vec2::new(4.0, 4.0), Vec2::new(0.0, 4.0)];
        assert!(in_quad(Vec2::new(2.0, 1.0), square));
        // Either way round.
        let mut back = square;
        back.reverse();
        assert!(in_quad(Vec2::new(2.0, 1.0), back));
        assert!(!in_quad(Vec2::new(5.0, 1.0), square));
    }

    #[test]
    fn the_squares_face_the_camera_and_moves_round_or_snap() {
        let f = Frame { o: Vec3::ZERO, axes: [Vec3::X, Vec3::Y, Vec3::Z], len: 10.0, px: 1.0 };
        // The floor's square (Y's), seen from -X, +Y, -Z: on the camera's sides of Z and X.
        let c = plane_corners(&f, 1, Vec3::new(-5.0, 8.0, -5.0));
        assert!(c.iter().all(|p| p.x < 0.0 && p.z < 0.0 && p.y == 0.0), "{c:?}");
        assert_eq!(tidy(0.337, true, 0.25), 0.25);
        assert_eq!(tidy(0.337, false, 0.25), 0.34);
    }

    #[test]
    fn the_petpet_test_steps_through_none_any_and_the_heros_kinds() {
        use neopets_sim::level_edit::PET_ANY;
        assert_eq!(TEST_KINDS[21], "Petpet");
        assert_eq!(TRIGGERS[25], "Petpet joins");
        assert_eq!(TRIGGERS[26], "One wave cleared");
        assert_eq!(test_kind(&Test::Petpet(None)), 21);
        let mut t = Test::Petpet(None);
        let mut seen = Vec::new();
        for _ in 0..7 {
            test_switch(&mut t, false);
            let Test::Petpet(k) = t else { panic!("{t:?}") };
            seen.push(k);
        }
        assert_eq!(seen, [Some(PET_ANY), Some(0), Some(1), Some(3), Some(6), Some(7), None]);
        test_switch(&mut t, true);
        assert!(matches!(t, Test::Petpet(Some(7))), "{t:?}");
    }

    /// Report 396: the racetrack's World settings alone keep it the code's; a piece changed makes the whole world the
    /// user's copy, which is then what it loads as. The code builds the same racetrack every time, so an unchanged
    /// one is never taken for a copy.
    #[test]
    fn the_racetrack_is_saved_whole_once_its_pieces_change() {
        let code = crate::play::race::world_edits();
        assert_eq!(code, crate::play::race::world_edits());
        let mut renamed = code.clone();
        if let Some(l) = renamed.level.as_mut() {
            l.name = "My track".into();
        }
        assert!(!racetrack_whole(&renamed, &code));
        assert!(!racetrack_own(&Edits { level: renamed.level.clone(), ..Edits::default() }));
        let mut moved = renamed.clone();
        let first = *moved.pieces.keys().next().expect("the racetrack has pieces");
        moved.pieces.remove(&first);
        assert!(racetrack_whole(&moved, &code));
        assert!(racetrack_own(&moved));
        let back = Edits::parse(&moved.write()).0;
        assert!(racetrack_own(&back) && back.pieces.len() == code.pieces.len() - 1);
    }

    /// Part 63: the trigger button's two wave choices, each wave (11) and one wave (26, at first the spawner's last);
    /// the spawner an event named is kept across them.
    #[test]
    fn the_wave_triggers_are_each_wave_and_one_wave_at_first_the_last() {
        let mut ed = Editor { edits: Edits::parse("neo-rs level 1\nspawner 4 character 772 3 waves 3 at 0 0 0\nspawner 6 character 772 3 at 9 0 0\nevent 5 enter do heal\n").0, ..Default::default() };
        let Some(Piece::Event(mut e)) = ed.edits.pieces.get(&5).cloned() else { panic!() };
        assert_eq!(TRIGGERS[11], "Each wave cleared");
        set_trigger(&ed, &mut e, 11);
        assert_eq!(e.trigger, Trigger::Cleared { id: 4, wave: None });
        assert_eq!(trigger_index(&e), 11);
        set_trigger(&ed, &mut e, 26);
        assert_eq!(e.trigger, Trigger::Cleared { id: 4, wave: Some(3) });
        assert_eq!(trigger_index(&e), 26);
        // A wave typed in is still one wave; the spawner named is kept, and a one-wave spawner's last is 1.
        e.trigger = Trigger::Cleared { id: 6, wave: Some(1) };
        assert_eq!(trigger_index(&e), 26);
        set_trigger(&ed, &mut e, 11);
        assert_eq!(e.trigger, Trigger::Cleared { id: 6, wave: None });
        set_trigger(&ed, &mut e, 26);
        assert_eq!(e.trigger, Trigger::Cleared { id: 6, wave: Some(1) });
        // Stepping on from one wave goes to a button pressed (part 87: jump, any time), then a value running out (part
        // 88: the first mode's lives, or `lives` with no mode), then round to the first trigger.
        ed.edits.pieces.insert(5, Piece::Event(e.clone()));
        let next = trigger_index(&e) + 1;
        set_trigger(&ed, &mut e, next);
        assert_eq!(e.trigger, Trigger::Button { button: 0, hold_ms: None, mode: None });
        let next = trigger_index(&e) + 1;
        set_trigger(&ed, &mut e, next);
        assert_eq!(e.trigger, Trigger::Out("lives".into()));
        // Then a copy gone (part 89: the first piece a spawn copies, else the first added thing; none here).
        let next = trigger_index(&e) + 1;
        set_trigger(&ed, &mut e, next);
        assert_eq!(e.trigger, Trigger::Gone(0));
        // Then the hero touching it, and its hits (part 90).
        let next = trigger_index(&e) + 1;
        set_trigger(&ed, &mut e, next);
        assert_eq!(e.trigger, Trigger::Touch { a: neopets_sim::level_edit::Toucher::Hero, b: neopets_sim::level_edit::Toucher::Piece(0), within_cm: None });
        let next = trigger_index(&e) + 1;
        set_trigger(&ed, &mut e, next);
        assert_eq!(e.trigger, Trigger::HitPiece { id: 0, times: 1 });
        assert_eq!(trigger_index(&e), TRIGGERS.len() - 1);
        let next = trigger_index(&e) + 1;
        set_trigger(&ed, &mut e, next);
        assert_eq!(e.trigger, Trigger::Area);
    }
}
