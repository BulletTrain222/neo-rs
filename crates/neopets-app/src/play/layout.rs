//! Laying out a place (docs/EDITOR-ROADMAP.md part 83; this build's own tool for AIs, not the game's): the world's side
//! of `neopets_sim::level_layout`. A layout is a list of big steps on one of the user's worlds (`--level-layout`, the
//! MCP server's `world_layout`, a script's `layout`):
//!
//! - `ground`: the sculpted ground (part 32's heights) made from a description, with water in its rivers and lakes;
//! - `sketch`: rooms of a building kit's walls and floors (part 56), streets (paths) and plots for houses, from a grid
//!   of characters or lists of rectangles and street lines;
//! - `path`: a path from A to B on the ground, round solids and deep water;
//! - `scatter`: N of a thing in an area, by rules.
//!
//! The world is loaded once, as part 68's queries load it (`query::load`), and each step reads it as the steps before
//! left it. Each step's pieces go in through part 67's operations (`level_ops::run_with`, each checked); the layout is
//! all or none: the level file (and its land file) are written only when every step went in.

use super::place::WorldGround;
use super::query::{self, Scene, View};
use crate::level_editor::{keep_version, land_path, path, received};
use neopets_sim::level_edit::{self as le, Edits, Piece, Thing};
use neopets_sim::level_layout::{self as ll, Area, Cell, Lay, Rect};
use neopets_sim::level_ops::{self as ops, Failed, Op, Target, Value as OpValue};
use neopets_sim::level_place::{Ground, V3};
use neopets_sim::terrain::{Terrain, CELLS, HALF};
use serde_json::{json, Value as J};

type Why = (String, String);

fn why(error: impl Into<String>, fix: impl Into<String>) -> Why {
    (error.into(), fix.into())
}

const STEP_FIX: &str = "give each step \"step\": \"ground\", \"sketch\", \"path\" or \"scatter\", with its keys (docs/LEVEL-AI.md, Laying out a place)";
/// The area a ground description is laid out in when none is given (x0, z0, x1, z1).
pub const GROUND_AREA: [f32; 4] = [-150.0, -150.0, 150.0, 150.0];
/// The radius of a solid-trunked tree's trunk at scale 1, as the hero meets it (SPEC-0018 Tree trunks).
pub const TRUNK: f32 = 5.5;
/// How high over the ground a scattered lamp's light is put unless told (`lift`).
pub const LAMP_LIFT: f32 = 3.0;
/// The most plots a rule puts along streets unless told (`most`).
pub const PLOTS_MOST: usize = 40;
/// How far a street's points are apart at most (each on the ground there).
const STREET_STEP: f32 = 8.0;
/// Over how far the ground round a levelled room or plot is blended back into the slope.
const LEVEL_BLEND: f32 = 6.0;

// --- The world a layout reads -----------------------------------------------------------------------------------------

/// `Lay` from a loaded game (part 68's `View`): the floor the game's ground probe finds and what it is (`query::Floor`),
/// the hero's body against walls, solids and placed objects (`query::body_hits`), the ground grid's walls crossed 1.5
/// over the ground (as the route search crosses them), the level's sheets of water (and the disc's, on a disc world's
/// land, by looking round), and part 79's `WorldGround` for whether a thing stands somewhere.
pub struct WorldLay<'a> {
    view: &'a View<'a>,
    ground: WorldGround<'a>,
    waters: Vec<Rect>,
    disc: bool,
}

impl<'a> WorldLay<'a> {
    pub fn new(view: &'a View<'a>, edits: &Edits) -> Self {
        let waters = edits
            .pieces
            .values()
            .filter_map(|p| if let Piece::Water(w) = p { Some(Rect { at: [w.place.at[0], w.place.at[2]], half: [0.5 * w.place.size[0].abs(), 0.5 * w.place.size[2].abs()], yaw: w.place.turn[0] }) } else { None })
            .collect();
        let disc = edits.level.as_ref().and_then(|l| l.base).is_some();
        WorldLay { view, ground: WorldGround::with_catalog(view, Vec::new()), waters, disc }
    }

    fn floor(&self, x: f32, z: f32, near_y: f32) -> Option<query::Floor> {
        query::floor_under(self.view.world, [x, near_y, z])
    }
}

impl Lay for WorldLay<'_> {
    fn cell(&mut self, x: f32, z: f32, near_y: f32) -> Option<Cell> {
        let f = self.floor(x, z, near_y)?;
        Some(Cell { y: f.y, walk: f.walkable() && !f.hurts, wading: matches!(f.water, Some(("wading", _))), slope: f.slope })
    }

    fn clear(&mut self, feet: V3, size: f32) -> bool {
        !query::body_hits(self.view, feet, size)
    }

    fn crossable(&mut self, a: V3, b: V3) -> bool {
        if b[1] - a[1] > ll::STEP_UP {
            return false;
        }
        let w = self.view.world;
        let (p0, p1) = ([a[0], a[1] + 1.5, a[2]], [b[0], b[1] + 1.5, b[2]]);
        !w.ground.as_ref().is_some_and(|g| g.frames_at(p0[0], p0[2]).iter().chain(g.frames_at(p1[0], p1[2]).iter()).any(|f| f.crossed_by(p0, p1)))
    }

    fn water_within(&mut self, x: f32, z: f32, within: f32) -> Option<f32> {
        let mut best = self.waters.iter().map(|r| r.distance(x, z)).filter(|d| *d <= within).min_by(f32::total_cmp);
        if self.disc {
            // The disc's own water: looked for round the point, nearest ring first.
            let rings = (within / 2.0).ceil().clamp(1.0, 8.0) as usize;
            'out: for k in 0..=rings {
                let r = within * k as f32 / rings as f32;
                if best.is_some_and(|b| b <= r) {
                    break;
                }
                for a in 0..if k == 0 { 1 } else { 12 } {
                    let t = a as f32 * std::f32::consts::TAU / 12.0;
                    if self.floor(x + r * t.sin(), z + r * t.cos(), query::TOP).is_some_and(|f| f.water.is_some()) {
                        best = Some(best.map_or(r, |b| b.min(r)));
                        break 'out;
                    }
                }
            }
        }
        best
    }

    fn placing(&mut self) -> &mut dyn Ground {
        &mut self.ground
    }
}

// --- JSON -------------------------------------------------------------------------------------------------------------

fn number(o: &J, k: &str) -> Result<Option<f32>, Why> {
    match o.get(k) {
        None | Some(J::Null) => Ok(None),
        Some(v) => v.as_f64().map(|f| f as f32).filter(|f| f.is_finite()).map(Some).ok_or_else(|| why(format!("\"{k}\": {v} isn't a number"), format!("give \"{k}\" as a number"))),
    }
}

fn numbers(v: &J) -> Option<Vec<f32>> {
    v.as_array()?.iter().map(|x| x.as_f64().map(|f| f as f32).filter(|f| f.is_finite())).collect()
}

fn pair(o: &J, k: &str) -> Result<Option<[f32; 2]>, Why> {
    match o.get(k) {
        None | Some(J::Null) => Ok(None),
        Some(v) => match numbers(v).as_deref() {
            Some([a, b]) => Ok(Some([*a, *b])),
            _ => Err(why(format!("\"{k}\": {v} isn't two numbers"), format!("give \"{k}\": [x, z]"))),
        },
    }
}

fn text<'a>(o: &'a J, k: &str) -> Result<Option<&'a str>, Why> {
    match o.get(k) {
        None | Some(J::Null) => Ok(None),
        Some(J::String(s)) => Ok(Some(s)),
        Some(v) => Err(why(format!("\"{k}\": {v} isn't words"), format!("give \"{k}\" as a string"))),
    }
}

fn flag(o: &J, k: &str) -> Result<Option<bool>, Why> {
    match o.get(k) {
        None | Some(J::Null) => Ok(None),
        Some(J::Bool(b)) => Ok(Some(*b)),
        Some(v) => Err(why(format!("\"{k}\": {v} isn't true or false"), format!("give \"{k}\": true or false"))),
    }
}

/// The keys a step may have; any other is refused (a key misspelt would else be left out without a word).
fn only(o: &J, step: &str, keys: &[&str]) -> Result<(), Why> {
    let J::Object(m) = o else { return Err(why(format!("the {step} step isn't an object"), STEP_FIX)) };
    match m.keys().find(|k| !keys.contains(&k.as_str()) && *k != "step") {
        Some(k) => Err(why(format!("a {step} step has no \"{k}\""), format!("a {step} step takes {}", keys.join(", ")))),
        None => Ok(()),
    }
}

fn at(p: V3) -> J {
    json!([r2(p[0]), r2(p[1]), r2(p[2])])
}

fn r2(v: f32) -> J {
    let x = ((v as f64) * 100.0).round() / 100.0;
    json!(if x == 0.0 { 0.0 } else { x })
}

fn line_with_name(line: &str, name: &str) -> String {
    format!("{line}\nname _ {}", ops::quote(name))
}

fn add_line(text: String) -> Op {
    Op::AddLine { text, id: None }
}

// --- The layout -------------------------------------------------------------------------------------------------------

/// A layout's world as the steps so far left it.
struct State {
    world: u32,
    text: String,
    /// The sculpted ground's heights (with its paint), when the level has a terrain line.
    land: Option<Terrain>,
    land_changed: bool,
    scene: Scene,
    catalog: Option<Result<Vec<String>, String>>,
    /// What scattered things are kept out of: the layout's rooms and plots.
    keep_out: Vec<Rect>,
    /// The plots the layout made: name, its point's id, its middle.
    plots: Vec<(String, u32, V3)>,
    errors: usize,
    warnings: usize,
}

impl State {
    fn edits(&self) -> &Edits {
        &self.scene.edits
    }

    fn catalog(&mut self) -> Result<Vec<String>, String> {
        if self.catalog.is_none() {
            self.catalog = Some(crate::level_tools::Catalog::get(false).map(|c| c.lines));
        }
        self.catalog.clone().unwrap_or_else(|| Err("no catalogue".into()))
    }

    /// The operations run on the level as it is; the world set again from what they made. The ids they made and their
    /// warnings, or the failing operation's index and why.
    fn run(&mut self, list: &[Op], more: &dyn Fn(&str, &Edits) -> Vec<le::Problem>) -> Result<(Vec<u32>, Vec<String>), (usize, Failed)> {
        if list.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let out = ops::run_with(&self.text, self.world, true, list, more, None);
        if !out.ok {
            let i = out.answers.len().saturating_sub(1);
            let f = out.answers.into_iter().last().and_then(Result::err).unwrap_or(Failed { error: "the operations didn't go in".into(), fix: "send the layout again".into() });
            return Err((i, f));
        }
        let ids = out.answers.iter().filter_map(|a| a.as_ref().ok()?.id).collect();
        let warnings = out.answers.iter().filter_map(|a| a.as_ref().ok()).flat_map(|d| d.warnings.clone()).collect();
        self.errors = out.problems.iter().filter(|p| p.error).count();
        self.warnings = out.problems.len() - self.errors;
        self.text = out.text;
        self.refresh();
        Ok((ids, warnings))
    }

    /// The loaded world set to the level's text and the land's heights.
    fn refresh(&mut self) {
        let (mut e, _) = Edits::parse(&self.text);
        if let (Some(t), Some(land)) = (e.terrain.as_mut(), &self.land) {
            if t.cell == land.cell {
                let layers = std::mem::take(&mut t.layers);
                *t = land.clone();
                t.layers = layers;
            }
        }
        self.scene.set_edits(e);
    }

    /// The floor at (x, z) from above.
    fn floor_y(&self, x: f32, z: f32) -> Option<f32> {
        query::floor_under(&self.scene.play.world, [x, query::TOP, z]).map(|f| f.y)
    }

    /// The next number of things named `word N` in the level.
    fn next_number(&self, word: &str) -> usize {
        let prefix = format!("{word} ");
        self.edits().names.values().filter_map(|n| n.strip_prefix(&prefix)?.split_whitespace().next()?.parse::<usize>().ok()).max().unwrap_or(0) + 1
    }

    /// A piece by its name (any case).
    fn named(&self, name: &str) -> Option<u32> {
        let n = name.trim().to_lowercase();
        self.edits().names.iter().find(|(_, v)| v.to_lowercase() == n).map(|(&id, _)| id)
    }
}

/// A place a step names: [x, z] (on the ground there), [x, y, z], a piece's id, "start" (the hero's start), or a
/// piece's name ("Plot 3", "Room 1": the layout names its plots and rooms' doors so).
fn place_of(st: &State, k: &str, v: &J) -> Result<V3, Why> {
    let fix = format!("give \"{k}\": [x, z], [x, y, z], a piece's id, \"start\" or a piece's name (\"Plot 2\", \"Room 1\")");
    if let Some(n) = numbers(v) {
        return match n.as_slice() {
            [x, z] => st.floor_y(*x, *z).map(|y| [*x, y, *z]).ok_or_else(|| why(format!("\"{k}\": there is no ground at {x} {z}"), fix)),
            [x, y, z] => Ok([*x, *y, *z]),
            _ => Err(why(format!("\"{k}\": {v} isn't a place"), fix)),
        };
    }
    let id = match v {
        J::Number(n) => n.as_u64().and_then(|i| u32::try_from(i).ok()),
        J::String(s) if s == "start" => return st.edits().start.map(|p| p.at).ok_or_else(|| why("the world has no start", "set one first (\"start\" of --level-op's world settings)")),
        J::String(s) => Some(st.named(s).ok_or_else(|| why(format!("\"{k}\": no piece is named \"{s}\""), fix.clone()))?),
        _ => None,
    };
    let id = id.ok_or_else(|| why(format!("\"{k}\": {v} isn't a place"), fix.clone()))?;
    st.edits().pieces.get(&id).map(|p| p.place().at).ok_or_else(|| why(format!("\"{k}\": there is no piece {id}"), fix))
}

/// What a scatter's rule is kept near or away from: a piece (a path by its curve) or a place.
fn from_of(st: &State, k: &str, v: &J) -> Result<ll::From, Why> {
    if let Some(id) = v.as_u64().and_then(|i| u32::try_from(i).ok()) {
        return Ok(ll::From::Piece(id));
    }
    if let Some(s) = v.as_str().filter(|s| *s != "start") {
        if let Some(id) = st.named(s) {
            return Ok(ll::From::Piece(id));
        }
    }
    let p = place_of(st, k, v)?;
    Ok(ll::From::Point([p[0], p[2]]))
}

/// The layout's answers: one for each step (`{"step": K, "kind", "ok": true, "ids": [...], ...}`), then the summary
/// (`{"summary": true, "ok", "world", "steps", "written", "dry", "file", "land", "version", "ids", "errors",
/// "warnings"}`, with "plots" when the layout made plots: each with whether the hero gets to it, part 74). A step that
/// can't be read or doesn't go in: `{"error", "fix", "step": K}` (and "op", the operation of the step that failed), and
/// nothing is written. `scene`: the world loaded already (the MCP server's), else it is loaded here.
pub fn layout(world: u32, input: &J, dry: bool, scene: Option<Scene>) -> Vec<J> {
    let (steps, dry, reach_wanted) = match split(input, dry) {
        Ok(x) => x,
        Err((error, fix)) => return refused(world, error, fix, 0, dry),
    };
    let n = steps.len();
    if !super::quests::is_user_world(world) {
        return refused(world, format!("world {world} isn't one of the user's (91000 to 91999)"), "lay out one of the user's worlds (--level-new \"NAME\" makes one)", n, dry);
    }
    if world == super::race::RACE_WORLD {
        return refused(world, "the Whinny races' racetrack is built in code", "change it in the editor", n, dry);
    }
    if received().is_some() {
        return refused(world, "this computer is in the host's game, whose levels are the host's", "lay the world out on the host's computer", n, dry);
    }
    // Every step read before the world is loaded: one that can't be read stops the layout.
    for (k, s) in steps.iter().enumerate() {
        if let Err((error, fix)) = read_step(s) {
            let mut out = vec![json!({"error": error, "fix": fix, "step": k})];
            out.push(summary(world, false, n, false, dry));
            return out;
        }
    }
    let file = path(world);
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => return refused(world, format!("world {world} has no level file ({}: {e})", shown(&file)), "--level-new \"NAME\" makes one, and prints its number", n, dry),
    };
    let land_before = std::fs::read(land_path(world)).ok();
    let scene = match scene {
        Some(s) => s,
        None => match query::load(world) {
            Ok(s) => s,
            Err(e) => {
                let said = |k: &str| e[k].as_str().unwrap_or("").to_string();
                return refused(world, said("error"), said("fix"), n, dry);
            }
        },
    };
    let land = scene.edits.terrain.clone();
    let mut st = State { world, text: text.clone(), land, land_changed: false, scene, catalog: None, keep_out: Vec::new(), plots: Vec::new(), errors: 0, warnings: 0 };
    let kept = crate::level_tools::kept_catalog_check();
    let more = |t: &str, e: &Edits| kept.as_ref().map_or_else(Vec::new, |f| f(t, e, world));
    let mut answers = Vec::new();
    let mut all_ids: Vec<u32> = Vec::new();
    for (k, s) in steps.iter().enumerate() {
        let kind = s.get("step").and_then(J::as_str).unwrap_or("");
        let got = match kind {
            "ground" => ground_step(&mut st, s, &more),
            "sketch" => sketch_step(&mut st, s, &more),
            "path" => path_step(&mut st, s, &more),
            _ => scatter_step(&mut st, s, &more),
        };
        match got {
            Ok(mut a) => {
                if let Some(ids) = a.get("ids").and_then(J::as_array) {
                    all_ids.extend(ids.iter().filter_map(|i| i.as_u64().map(|i| i as u32)));
                }
                a["step"] = json!(k);
                a["kind"] = json!(kind);
                a["ok"] = json!(true);
                answers.push(a);
            }
            Err(Stop { error, fix, op }) => {
                for a in &mut answers {
                    a["written"] = json!(false);
                }
                let mut e = json!({"error": error, "fix": fix, "step": k});
                if let Some(i) = op {
                    e["op"] = json!(i);
                }
                answers.push(e);
                for later in k + 1..n {
                    answers.push(json!({"error": format!("not tried: step {k} failed, and a layout is all or none"), "fix": format!("put step {k} right and send the whole layout again"), "step": later}));
                }
                answers.push(summary(world, false, n, false, dry));
                return answers;
            }
        }
    }
    // Part 74: whether the hero gets to each plot made, from where he starts.
    let mut plots = Vec::new();
    if reach_wanted.unwrap_or(!st.plots.is_empty()) && !st.plots.is_empty() {
        let hero = st.edits().start.map_or(st.scene.play.player.loco.position(), |p| p.at);
        let view = View::of(&st.scene.play);
        let mut g = WorldGround::with_catalog(&view, Vec::new()).reach_from(st.scene.play.edit_pack(), hero);
        for (name, id, p) in &st.plots {
            plots.push(json!({"plot": name, "id": id, "at": at(*p), "reached": g.reaches(&st.scene.edits, *p)}));
        }
    }
    let changed = st.text != text || st.land_changed;
    let mut s = summary(world, true, n, false, dry);
    let mut version = None;
    if changed && !dry {
        if std::fs::read_to_string(&file).ok().as_deref() != Some(text.as_str()) {
            return refused(world, "the level file changed while the layout ran (another program writing it); nothing was written", "send the layout again", n, dry);
        }
        match keep_version(world, &(text.clone(), land_before), false) {
            Ok(v) => version = v,
            Err(e) => return refused(world, format!("a version of the world couldn't be kept ({e}), so nothing was written"), "check the levels folder's versions folder", n, dry),
        }
        if let (true, Some(t)) = (st.land_changed, &st.land) {
            let lf = land_path(world);
            let tmp = lf.with_extension("landtmp");
            if let Err(e) = std::fs::write(&tmp, t.to_bytes()).and_then(|_| std::fs::rename(&tmp, &lf)) {
                return refused(world, format!("{}: {e}; nothing was written", shown(&lf)), "try again (another program may hold the file)", n, dry);
            }
            s["land"] = json!(shown(&lf));
        }
        if let Err(e) = crate::level_op::write(&file, &st.text) {
            return refused(world, format!("{}: {e}; the land file may be written already", shown(&file)), "try again (another program may hold the file)", n, dry);
        }
        s["written"] = json!(true);
    }
    if !(changed && !dry) {
        for a in &mut answers {
            a["written"] = json!(false);
        }
    }
    s["file"] = json!(shown(&file));
    if let Some(v) = version {
        s["version"] = json!(shown(&v));
    }
    s["ids"] = json!(all_ids);
    s["errors"] = json!(st.errors);
    s["warnings"] = json!(st.warnings);
    if !plots.is_empty() {
        s["unreached_plots"] = json!(plots.iter().filter(|p| p["reached"] == json!(false)).count());
        s["plots"] = J::Array(plots);
    }
    answers.push(s);
    answers
}

/// Why a step stopped: the error, the fix, and the operation of it that failed.
struct Stop {
    error: String,
    fix: String,
    op: Option<usize>,
}

impl From<Why> for Stop {
    fn from((error, fix): Why) -> Self {
        Stop { error, fix, op: None }
    }
}

impl From<(usize, Failed)> for Stop {
    fn from((i, f): (usize, Failed)) -> Self {
        Stop { error: f.error, fix: f.fix, op: Some(i) }
    }
}

impl From<Failed> for Stop {
    fn from(f: Failed) -> Self {
        Stop { error: f.error, fix: f.fix, op: None }
    }
}

fn shown(f: &std::path::Path) -> String {
    f.display().to_string().replace('\\', "/")
}

fn summary(world: u32, ok: bool, n: usize, written: bool, dry: bool) -> J {
    let mut s = json!({"summary": true, "ok": ok, "world": world, "steps": n, "written": written});
    if dry {
        s["dry"] = json!(true);
    }
    s
}

fn refused(world: u32, error: impl Into<String>, fix: impl Into<String>, n: usize, dry: bool) -> Vec<J> {
    vec![json!({"error": error.into(), "fix": fix.into()}), summary(world, false, n, false, dry)]
}

/// The steps of a layout: `{"steps": [...], "dry": true, "reach": false}`, a list of steps, or one step; whether it is
/// a dry run; whether the plots' reach is asked (None: when there are plots).
fn split(input: &J, dry: bool) -> Result<(Vec<J>, bool, Option<bool>), Why> {
    let (list, outer) = match input {
        J::Array(a) => (a.clone(), None),
        J::Object(o) if o.contains_key("steps") => match &o["steps"] {
            J::Array(a) => (a.clone(), Some(input)),
            _ => return Err(why("\"steps\" isn't a list", "give \"steps\": [ {\"step\": \"ground\", ...}, ... ]")),
        },
        J::Object(_) => (vec![input.clone()], None),
        _ => return Err(why("the layout isn't a step or a list of them", STEP_FIX)),
    };
    if list.is_empty() {
        return Err(why("the layout has no steps", STEP_FIX));
    }
    if let Some(o) = outer {
        only(o, "layout", &["steps", "dry", "reach", "world"])?;
    }
    let dry = dry || outer.and_then(|o| o.get("dry")).and_then(J::as_bool) == Some(true);
    let reach = outer.and_then(|o| o.get("reach")).and_then(J::as_bool);
    Ok((list, dry, reach))
}

/// A step read without the world: its kind and keys (the world is loaded only when every step reads).
fn read_step(s: &J) -> Result<(), Why> {
    match s.get("step").and_then(J::as_str) {
        Some("ground") => only(s, "ground", &GROUND_KEYS).and_then(|_| ground_shapes(s).map(|_| ())),
        Some("sketch") => only(s, "sketch", &SKETCH_KEYS),
        Some("path") => only(s, "path", &PATH_KEYS),
        Some("scatter") => only(s, "scatter", &SCATTER_KEYS),
        Some(other) => Err(why(format!("\"{other}\" isn't a step a layout takes"), STEP_FIX)),
        None => Err(why(format!("{s} has no \"step\""), STEP_FIX)),
    }
}

// --- Ground -----------------------------------------------------------------------------------------------------------

const GROUND_KEYS: [&str; 7] = ["describe", "shapes", "area", "cell", "base", "keep", "names"];
const SHAPE_KEYS: [&str; 13] = ["shape", "run", "where", "at", "in_it", "size", "count", "width", "radius", "length", "height", "depth", "deep"];

/// A ground step's shapes as given: `"describe"` (words) or `"shapes"` (a list of objects), and its area.
fn ground_shapes(s: &J) -> Result<(Vec<ll::ShapeSpec>, [f32; 4]), Why> {
    let area = match s.get("area") {
        None | Some(J::Null) => GROUND_AREA,
        Some(v) => match numbers(v).as_deref() {
            Some([a, b, c, d]) if [a, b, c, d].iter().all(|x| x.abs() <= HALF) => [*a, *b, *c, *d],
            _ => return Err(why(format!("\"area\": {v} isn't an area"), format!("give \"area\": [x0, z0, x1, z1], each from -{HALF} to {HALF}"))),
        },
    };
    let specs = match (text(s, "describe")?, s.get("shapes")) {
        (Some(d), None) => ll::read_words(d).map_err(|f| why(f.error, f.fix))?,
        (None, Some(J::Array(list))) => list.iter().enumerate().map(|(k, o)| shape_spec(k, o)).collect::<Result<_, _>>()?,
        (Some(_), Some(_)) => return Err(why("a ground step has both \"describe\" and \"shapes\"", "give one of them")),
        _ => return Err(why("a ground step needs \"describe\" or \"shapes\"", format!("give \"describe\": \"valley north-south, river in it, hills east\" (the words: {}) or \"shapes\": [{{\"shape\": \"valley\", \"run\": \"north-south\"}}, ...]", ll::VOCABULARY))),
    };
    if specs.is_empty() {
        return Err(why("the ground step has no shapes", "give at least one shape"));
    }
    ll::resolve(&specs, area).map_err(|f| why(f.error, f.fix))?;
    Ok((specs, area))
}

/// One shape of `"shapes"`.
fn shape_spec(k: usize, o: &J) -> Result<ll::ShapeSpec, Why> {
    only(o, &format!("shape {k} of the ground"), &SHAPE_KEYS)?;
    let mut s = ll::ShapeSpec::default();
    let word = text(o, "shape")?.ok_or_else(|| why(format!("shape {k} has no \"shape\""), "give \"shape\": valley, hill, hills, ridge, plateau, river, lake or flat"))?;
    s.kind = Some(ll::ShapeKind::from_word(word).or((word == "hills").then_some(ll::ShapeKind::Hill)).ok_or_else(|| why(format!("\"{word}\" isn't a shape"), "a shape is valley, hill, hills, ridge, plateau, river, lake or flat"))?);
    if word == "hills" {
        s.count = Some(3);
    }
    if let Some(r) = text(o, "run")? {
        let r = r.replace(" to ", "-").replace(' ', "");
        let (_, d) = ll::RUNS.iter().find(|(w, _)| *w == r).ok_or_else(|| why(format!("shape {k}: \"run\": {r} isn't a way a line runs"), "give \"run\": north-south, east-west, northeast-southwest or northwest-southeast"))?;
        s.run = Some((*d, r));
    }
    match text(o, "where")? {
        Some("in it") => s.in_it = true,
        Some(w) => s.part = Some(ll::Part::from_word(w).ok_or_else(|| why(format!("shape {k}: \"where\": {w} isn't a part of the area"), "give \"where\": north, south, east, west, northeast, northwest, southeast, southwest, middle or \"in it\""))?),
        None => {}
    }
    s.in_it |= flag(o, "in_it")?.unwrap_or(false);
    s.at = pair(o, "at")?;
    s.size = match text(o, "size")? {
        None => None,
        Some("small") => Some(0),
        Some("medium") => Some(1),
        Some("large") => Some(2),
        Some(w) => return Err(why(format!("shape {k}: \"size\": {w} isn't small, medium or large"), "give \"size\": small, medium or large (or the numbers: width, radius, length, height, depth)")),
    };
    s.count = match o.get("count") {
        None | Some(J::Null) => s.count,
        Some(v) => Some(v.as_u64().filter(|c| (1..=12).contains(c)).ok_or_else(|| why(format!("shape {k}: \"count\": {v} isn't from 1 to 12"), "give \"count\": how many hills, 1 to 12"))? as usize),
    };
    s.width = number(o, "width")?;
    s.radius = number(o, "radius")?;
    s.length = number(o, "length")?;
    s.height = number(o, "height")?;
    s.depth = number(o, "depth")?;
    s.deep = flag(o, "deep")?;
    for (key, v) in [("width", s.width), ("radius", s.radius), ("length", s.length), ("height", s.height), ("depth", s.depth)] {
        if v.is_some_and(|v| v <= 0.0) {
            return Err(why(format!("shape {k}: \"{key}\" isn't above 0"), format!("give \"{key}\" a number above 0")));
        }
    }
    Ok(s)
}

fn run_word(d: [f32; 2]) -> &'static str {
    ll::RUNS.iter().find(|(_, r)| (r[0] - d[0]).abs() < 1e-4 && (r[1] - d[1]).abs() < 1e-4).map_or("", |(w, _)| w)
}

/// The ground step: the heights made from the shapes (`level_layout::make_ground`), the terrain line set to its spacing,
/// a sheet of water for each river piece and lake (named "River" and "Lake", or `names`), and the hero's start put on
/// the new ground.
fn ground_step(st: &mut State, s: &J, more: &dyn Fn(&str, &Edits) -> Vec<le::Problem>) -> Result<J, Stop> {
    if st.edits().level.as_ref().and_then(|l| l.base).is_some() {
        return Err(why("the world is built on a disc world's land, which has no sculpted ground", "lay the ground out in one of the user's flat worlds (--level-new)").into());
    }
    let (specs, area) = ground_shapes(s)?;
    let shapes = ll::resolve(&specs, area)?;
    let have = st.edits().terrain.as_ref().map(|t| t.cell);
    let cell = match number(s, "cell")? {
        None => have.unwrap_or(4.0),
        Some(c) if CELLS.contains(&c) => c,
        Some(c) => return Err(why(format!("\"cell\": {c} isn't 1, 2, 4 or 8"), "give \"cell\": how far apart the ground's points are, 1, 2, 4 or 8 (4 when left out)").into()),
    };
    let base = number(s, "base")?.unwrap_or(0.0);
    let keep = flag(s, "keep")?.unwrap_or(false);
    let names: Vec<String> = match s.get("names") {
        None | Some(J::Null) => Vec::new(),
        Some(v) => v.as_array().and_then(|a| a.iter().map(|x| x.as_str().map(str::to_string)).collect()).ok_or_else(|| why("\"names\" isn't a list of words", "give \"names\": [\"Silver River\", ...], one for each river and lake in order"))?,
    };
    let mut t = match st.land.clone() {
        Some(l) if l.cell == cell => l,
        Some(l) => l.respaced(cell),
        None => Terrain::new(cell),
    };
    let water = ll::make_ground(&mut t, &shapes, base, keep);
    let mut list = Vec::new();
    if have != Some(cell) {
        list.push(Op::Set { target: Target::World, field: "terrain".into(), value: OpValue::Words(ll::num(cell)) });
    }
    let mut waters_named = 0;
    let mut named_of: Vec<String> = Vec::new();
    for (i, w) in water.iter().enumerate() {
        let kind = shapes[w.shape].kind;
        if i == 0 || water[i - 1].shape != w.shape {
            waters_named += 1;
        }
        let name = names.get(waters_named - 1).cloned().unwrap_or_else(|| if kind == ll::ShapeKind::River { "River".into() } else { "Lake".into() });
        named_of.push(name.clone());
        list.push(add_line(line_with_name(&w.line(kind == ll::ShapeKind::River), &name)));
    }
    let before = (st.land.clone(), st.land_changed);
    st.land = Some(t);
    st.land_changed = true;
    let (ids, mut warnings) = match st.run(&list, more) {
        Ok(x) => x,
        Err(e) => {
            (st.land, st.land_changed) = before;
            return Err(e.into());
        }
    };
    // The start on the ground as it is now.
    let mut start = None;
    if let Some(p) = st.edits().start {
        if let Some(f) = query::floor_under(&st.scene.play.world, [p.at[0], query::TOP, p.at[2]]) {
            if (f.y - p.at[1]).abs() > 0.01 {
                let words = format!("at {} {} {} turn {} {} {}", ll::num(p.at[0]), ll::num(f.y), ll::num(p.at[2]), ll::num(p.turn[0]), ll::num(p.turn[1]), ll::num(p.turn[2]));
                st.run(&[Op::Set { target: Target::World, field: "start".into(), value: OpValue::Words(words) }], more)?;
            }
            if !f.walkable() || f.water.is_some() {
                warnings.push(format!("the hero's start ({} {} {}) is in water or on deadly ground now: move it (the world's \"start\")", ll::num(p.at[0]), ll::num(f.y), ll::num(p.at[2])));
            }
            start = Some([p.at[0], f.y, p.at[2]]);
        }
    }
    let t = st.land.as_ref().expect("the land was set");
    let (lo, hi) = {
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        let n = 40;
        for j in 0..=n {
            for i in 0..=n {
                let h = t.height(area[0] + (area[2] - area[0]) * i as f32 / n as f32, area[1] + (area[3] - area[1]) * j as f32 / n as f32);
                lo = lo.min(h);
                hi = hi.max(h);
            }
        }
        (lo, hi)
    };
    let shapes_json: Vec<J> = shapes
        .iter()
        .map(|sh| {
            let mut v = json!({"shape": sh.kind.word(), "at": [r2(sh.at[0]), r2(sh.at[1])], "height": r2(sh.height)});
            v[if sh.kind.is_line() { "width" } else { "radius" }] = r2(sh.size);
            if let Some(d) = sh.run {
                v["run"] = json!(run_word(d));
                v["length"] = r2(sh.length);
            }
            if sh.kind.lowers() {
                v["depth"] = v["height"].take();
                v.as_object_mut().map(|m| m.remove("height"));
            }
            if matches!(sh.kind, ll::ShapeKind::River | ll::ShapeKind::Lake) {
                v["deep"] = json!(sh.deep);
            }
            v
        })
        .collect();
    let water_ids: Vec<u32> = ids.iter().copied().filter(|id| matches!(st.edits().pieces.get(id), Some(Piece::Water(_)))).collect();
    let water_json: Vec<J> = water.iter().zip(&water_ids).zip(&named_of).map(|((w, id), name)| json!({"id": id, "name": name, "at": at(w.at), "size": [r2(w.size[0]), r2(w.size[1])], "turn": r2(w.yaw), "deep": w.deep})).collect();
    let mut a = json!({"ids": water_ids, "cell": cell, "area": area, "shapes": shapes_json, "water": water_json, "lowest": r2(lo), "highest": r2(hi)});
    if let Some(p) = start {
        a["start"] = at(p);
    }
    if !warnings.is_empty() {
        a["warnings"] = json!(warnings);
    }
    Ok(a)
}

// --- Sketch -----------------------------------------------------------------------------------------------------------

const SKETCH_KEYS: [&str; 13] = ["grid", "cell", "at", "rooms", "streets", "street", "plots", "kit", "roof", "level", "mark", "look", "names"];

/// A kit's piece given whole: `{"scenery": [PACK, TREE, LEAF, PIECE]}` or `{"model": [PACK, OBJECT]}`, with its
/// `"size": [w, h, d]` at size 1 (as the catalogue's `kit` lines give it).
fn kit_part(o: &J, k: &str) -> Result<Option<ll::KitPart>, Why> {
    let Some(v) = o.get(k).filter(|v| !v.is_null()) else { return Ok(None) };
    let fix = format!("give \"{k}\": {{\"scenery\": [PACK, TREE, LEAF, PIECE], \"size\": [w, h, d]}} or {{\"model\": [PACK, OBJECT], \"size\": [w, h, d]}}");
    only(v, &format!("the kit's {k}"), &["scenery", "model", "size"])?;
    let whole = |key: &str| -> Option<Vec<u32>> { v.get(key)?.as_array()?.iter().map(|x| x.as_u64().and_then(|n| u32::try_from(n).ok())).collect() };
    let thing = match (whole("scenery").as_deref(), whole("model").as_deref()) {
        (Some([pack, tree, leaf, piece]), None) => Thing::Scenery { pack: *pack, tree: *tree, leaf: *leaf, piece: *piece },
        (None, Some([pack, object])) => Thing::Model { pack: *pack, object: *object },
        _ => return Err(why(format!("the kit's {k} isn't a thing"), fix)),
    };
    let size = match v.get("size").and_then(numbers).as_deref() {
        Some([w, h, d]) if *w > 0.0 && *h > 0.0 && *d > 0.0 => [*w, *h, *d],
        _ => return Err(why(format!("the kit's {k} has no \"size\""), fix)),
    };
    Ok(Some(ll::KitPart { thing, size }))
}

/// A building kit from the catalogue's `kit` lines (part 56): `kit` a world's number (its first wall, floor and roof
/// as the catalogue lists them, most used first), `{"pack": P, "wall": N, "floor": N, "roof": N}` (the Nth of each,
/// from 1; roof 0 none), or none (the first world with a wall and a floor). Or given whole (`kit_part`): `{"wall":
/// {...}, "floor": {...}, "roof": {...}}`, the catalogue not read.
fn kit_given(want: Option<&J>) -> Result<Option<ll::Kit>, Why> {
    let Some(o) = want.filter(|o| o.get("wall").is_some_and(J::is_object)) else { return Ok(None) };
    only(o, "kit", &["wall", "floor", "roof"])?;
    let wall = kit_part(o, "wall")?.ok_or_else(|| why("the kit has no wall", "give \"wall\""))?;
    Ok(Some(ll::Kit { wall, floor: kit_part(o, "floor")?, roof: kit_part(o, "roof")? }))
}

pub(crate) fn kit_of(lines: &[String], want: Option<&J>) -> Result<ll::Kit, Why> {
    let (pack, nth): (Option<u32>, [usize; 3]) = match want {
        None | Some(J::Null) => (None, [1, 1, 1]),
        Some(J::Number(n)) => (Some(n.as_u64().and_then(|p| u32::try_from(p).ok()).ok_or_else(|| why(format!("\"kit\": {n} isn't a world"), "give \"kit\": a disc world's number (--level-catalog kits)"))?), [1, 1, 1]),
        Some(o @ J::Object(_)) => {
            only(o, "kit", &["pack", "wall", "floor", "roof"])?;
            let n = |k: &str, d: usize| -> Result<usize, Why> { Ok(o.get(k).map_or(Some(d as u64), J::as_u64).ok_or_else(|| why(format!("\"kit\": \"{k}\" isn't a whole number"), "give which of the kit's walls, floors and roofs, from 1"))? as usize) };
            (Some(o.get("pack").and_then(J::as_u64).and_then(|p| u32::try_from(p).ok()).ok_or_else(|| why("\"kit\" has no \"pack\"", "give \"kit\": {\"pack\": WORLD, \"wall\": 1, \"floor\": 1, \"roof\": 1}"))?), [n("wall", 1)?, n("floor", 1)?, n("roof", 1)?])
        }
        Some(v) => return Err(why(format!("\"kit\": {v} isn't a kit"), "give \"kit\": a disc world's number, or {\"pack\": WORLD, \"wall\": 1, \"floor\": 1, \"roof\": 1}")),
    };
    // (pack, kind, part)
    let mut parts: Vec<(u32, String, ll::KitPart)> = Vec::new();
    for l in lines {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.first() != Some(&"kit") || w.len() < 6 {
            continue;
        }
        let Some(p) = w[1].parse::<u32>().ok() else { continue };
        let Some(i) = w.iter().position(|x| *x == "about") else { continue };
        let nums: Vec<u32> = w[4..i].iter().filter_map(|x| x.parse().ok()).collect();
        let thing = match (w[3], nums.as_slice()) {
            ("scenery", [tree, leaf, piece]) => Thing::Scenery { pack: p, tree: *tree, leaf: *leaf, piece: *piece },
            ("model", [object]) => Thing::Model { pack: p, object: *object },
            _ => continue,
        };
        let n = |k: usize| w.get(i + k).and_then(|x| x.trim_end_matches(',').parse::<f32>().ok());
        let (Some(x), Some(y), Some(z)) = (n(1), n(3), n(5)) else { continue };
        parts.push((p, w[2].to_string(), ll::KitPart { thing, size: [x, y, z] }));
    }
    let pack = match pack {
        Some(p) => p,
        None => parts.iter().map(|x| x.0).find(|p| parts.iter().any(|x| x.0 == *p && x.1 == "wall") && parts.iter().any(|x| x.0 == *p && x.1 == "floor")).ok_or_else(|| why("the catalogue has no kit with a wall and a floor", "give \"kit\": a disc world's number (--level-catalog kits)"))?,
    };
    let nth_of = |kind: &str, n: usize| parts.iter().filter(|x| x.0 == pack && x.1 == kind).nth(n.wrapping_sub(1)).map(|x| x.2.clone());
    let wall = nth_of("wall", nth[0]).ok_or_else(|| why(format!("world {pack}'s kit has no wall {}", nth[0]), "--level-catalog kits lists each world's kit"))?;
    let floor = if nth[1] == 0 { None } else { Some(nth_of("floor", nth[1]).ok_or_else(|| why(format!("world {pack}'s kit has no floor {}", nth[1]), "--level-catalog kits lists each world's kit; \"floor\": 0 for none"))?) };
    let roof = if nth[2] == 0 { None } else { nth_of("roof", nth[2]) };
    Ok(ll::Kit { wall, floor, roof })
}

fn side_of(v: &str) -> Result<ll::Side, Why> {
    ll::Side::from_word(v).ok_or_else(|| why(format!("\"{v}\" isn't a side"), "give a side: north, south, east or west"))
}

/// A sketch's rooms, streets and plots from its JSON (its grid's and its lists').
fn plan_of(s: &J) -> Result<(ll::Plan, Option<&J>), Why> {
    let cell = number(s, "cell")?.unwrap_or(4.0);
    let middle = pair(s, "at")?.unwrap_or([0.0, 0.0]);
    let street = s.get("street").filter(|v| !v.is_null());
    let street_width = street.map(|v| number(v, "width")).transpose()?.flatten();
    let mut plan = match s.get("grid") {
        None | Some(J::Null) => ll::Plan::default(),
        Some(J::Array(rows)) => {
            let rows: Vec<String> = rows.iter().map(|r| r.as_str().map(str::to_string)).collect::<Option<_>>().ok_or_else(|| why("\"grid\" isn't a list of rows", format!("give \"grid\": [\"..P..\", \"-----\", ...] ({})", ll::GRID_WORDS)))?;
            ll::read_grid(&rows, middle, cell, street_width).map_err(|f| why(f.error, f.fix))?
        }
        Some(J::String(g)) => ll::read_grid(&g.lines().map(str::to_string).collect::<Vec<_>>(), middle, cell, street_width).map_err(|f| why(f.error, f.fix))?,
        Some(v) => return Err(why(format!("\"grid\": {v} isn't a grid"), format!("give \"grid\": a list of rows ({})", ll::GRID_WORDS))),
    };
    for (k, r) in s.get("rooms").and_then(J::as_array).cloned().unwrap_or_default().iter().enumerate() {
        only(r, &format!("room {k}"), &["at", "size", "rect", "door"])?;
        let rect = match (pair(r, "at")?, pair(r, "size")?, r.get("rect").and_then(numbers)) {
            (Some(a), Some(z), None) => [a[0] - 0.5 * z[0], a[1] - 0.5 * z[1], a[0] + 0.5 * z[0], a[1] + 0.5 * z[1]],
            (None, None, Some(v)) if v.len() == 4 => [v[0].min(v[2]), v[1].min(v[3]), v[0].max(v[2]), v[1].max(v[3])],
            _ => return Err(why(format!("room {k} has no place"), "give a room \"at\": [x, z] and \"size\": [w, d], or \"rect\": [x0, z0, x1, z1]")),
        };
        if rect[2] - rect[0] < 4.0 || rect[3] - rect[1] < 4.0 {
            return Err(why(format!("room {k} is smaller than 4 across"), "give a room at least 4 by 4"));
        }
        let door = match r.get("door") {
            None | Some(J::Null) => None,
            Some(J::String(w)) => Some((side_of(w)?, None)),
            Some(o @ J::Object(_)) => Some((side_of(text(o, "side")?.unwrap_or(""))?, number(o, "at")?)),
            Some(v) => return Err(why(format!("room {k}: \"door\": {v} isn't a door"), "give \"door\": a side (north, south, east, west) or {\"side\": \"south\", \"at\": X}")),
        };
        plan.rooms.push(ll::Room { rect, door });
    }
    for (k, t) in s.get("streets").and_then(J::as_array).cloned().unwrap_or_default().iter().enumerate() {
        only(t, &format!("street {k}"), &["points", "width", "look"])?;
        let pts: Vec<[f32; 2]> = t.get("points").and_then(J::as_array).map(|a| a.iter().map(|p| numbers(p).filter(|n| n.len() == 2).map(|n| [n[0], n[1]])).collect::<Option<Vec<_>>>()).flatten().filter(|p| p.len() >= 2).ok_or_else(|| why(format!("street {k} has no points"), "give a street \"points\": [[x, z], [x, z], ...], two or more"))?;
        plan.streets.push(ll::Street { points: pts, width: number(t, "width")?.or(street_width).unwrap_or(4.0) });
    }
    let rule = match s.get("plots") {
        None | Some(J::Null) => None,
        Some(J::Array(list)) => {
            for (k, p) in list.iter().enumerate() {
                only(p, &format!("plot {k}"), &["at", "size", "facing"])?;
                let a = pair(p, "at")?.ok_or_else(|| why(format!("plot {k} has no \"at\""), "give a plot \"at\": [x, z] and \"size\": [w, d]"))?;
                let size = pair(p, "size")?.unwrap_or([10.0, 10.0]);
                let yaw = match p.get("facing") {
                    None | Some(J::Null) => None,
                    Some(J::String(w)) => Some(match side_of(w)? {
                        ll::Side::North => 180.0,
                        ll::Side::South => 0.0,
                        ll::Side::East => 90.0,
                        ll::Side::West => -90.0,
                    }),
                    Some(v) => Some(v.as_f64().ok_or_else(|| why(format!("plot {k}: \"facing\": {v} isn't a way"), "give \"facing\": a yaw, or north, south, east or west"))? as f32),
                };
                let (yaw, street) = match yaw {
                    Some(y) => (y, None),
                    None => {
                        let near = plan.streets.iter().enumerate().map(|(k, st)| (k, ll::nearest_point(&st.points, a[0], a[1]))).min_by(|x, y| (x.1[0] - a[0]).hypot(x.1[1] - a[1]).total_cmp(&(y.1[0] - a[0]).hypot(y.1[1] - a[1])));
                        near.map_or((0.0, None), |(k, q)| (ll::yaw_of(q[0] - a[0], q[1] - a[1]), Some(k)))
                    }
                };
                plan.plots.push(ll::Plot { at: a, size, yaw, street });
            }
            None
        }
        Some(r @ J::Object(_)) => Some(r),
        Some(v) => return Err(why(format!("\"plots\": {v} isn't plots"), "give \"plots\": a list [{\"at\": [x, z], \"size\": [w, d]}, ...], or a rule along the streets {\"size\": [w, d], \"gap\": 2}")),
    };
    Ok((plan, rule))
}

/// The sketch step: its rooms (a kit's walls round each, a door gap on the side nearest a street, its floor, a roof
/// with `roof`, and a point outside its door named "Room N"), its streets (paths over the ground, named "Street N"),
/// and its plots (each painted and a point at its middle facing its street, named "Plot N"); on sculpted ground the
/// ground under each room and plot made level first (`level`, true there).
fn sketch_step(st: &mut State, s: &J, more: &dyn Fn(&str, &Edits) -> Vec<le::Problem>) -> Result<J, Stop> {
    let (mut plan, rule) = plan_of(s)?;
    if let Some(r) = rule {
        only(r, "plots", &["size", "gap", "every", "side", "most"])?;
        let size = pair(r, "size")?.unwrap_or([10.0, 10.0]);
        let gap = number(r, "gap")?.unwrap_or(2.0).max(0.0);
        let every = number(r, "every")?;
        let side = match text(r, "side")?.unwrap_or("both") {
            "both" => 0,
            "left" => 1,
            "right" => -1,
            w => return Err(why(format!("\"plots\": \"side\": {w} isn't both, left or right"), "give \"side\": both, left or right (of each street as it runs)").into()),
        };
        let most = r.get("most").and_then(J::as_u64).map_or(PLOTS_MOST, |m| m as usize).clamp(1, 200);
        if size[0] < 2.0 || size[1] < 2.0 {
            return Err(why("a plot is smaller than 2 across", "give \"size\": [w, d], each 2 or more").into());
        }
        let more_plots = ll::plots_along(&plan, size, gap, every, side, most);
        plan.plots.extend(more_plots);
    }
    if plan.rooms.is_empty() && plan.streets.is_empty() && plan.plots.is_empty() {
        return Err(why("the sketch has no rooms, streets or plots", format!("give \"grid\" ({}) or \"rooms\", \"streets\" and \"plots\"", ll::GRID_WORDS)).into());
    }
    for st_ in &plan.streets {
        if !(le::PATH_WIDTH.0..=le::PATH_WIDTH.1).contains(&st_.width) {
            return Err(why(format!("a street {} wide is too wide or too narrow", st_.width), format!("give streets {} to {} wide", le::PATH_WIDTH.0, le::PATH_WIDTH.1)).into());
        }
    }
    let look = s.get("street").and_then(|v| v.get("look")).and_then(J::as_str).or(text(s, "look")?).unwrap_or("cobbles");
    if !le::PATH_LOOKS.contains(&look) {
        return Err(why(format!("\"{look}\" isn't a path's look"), format!("give a street's \"look\": {}", le::PATH_LOOKS.join(", "))).into());
    }
    let roof = flag(s, "roof")?.unwrap_or(false);
    let mark = text(s, "mark")?.unwrap_or("paint");
    if !matches!(mark, "paint" | "point") {
        return Err(why(format!("\"mark\": {mark} isn't paint or point"), "give \"mark\": paint (each plot painted dirt and a point at its middle) or point (the point only)").into());
    }
    let kit = match kit_given(s.get("kit"))? {
        Some(k) => Some(k),
        None if plan.rooms.is_empty() => None,
        None => {
            let lines = st.catalog().map_err(|e| why(format!("the catalogue couldn't be read ({e})"), "check the ISO's path in private/iso-path.txt"))?;
            Some(kit_of(&lines, s.get("kit"))?)
        }
    };
    // The ground under the rooms and plots made level (sculpted ground only).
    let rects: Vec<Rect> = plan.rooms.iter().map(|r| Rect::corners(r.rect[0], r.rect[1], r.rect[2], r.rect[3])).chain(plan.plots.iter().map(ll::Plot::rect)).collect();
    let level = flag(s, "level")?.unwrap_or(st.land.is_some()) && st.land.is_some() && st.edits().terrain.is_some();
    let before = (st.land.clone(), st.land_changed);
    if level {
        if let Some(t) = st.land.as_mut() {
            let grown: Vec<Rect> = rects.iter().map(|r| Rect { half: [r.half[0] + 1.0, r.half[1] + 1.0], ..*r }).collect();
            ll::level_under(t, &grown, LEVEL_BLEND);
            st.land_changed = true;
            st.refresh();
        }
    }
    let mut list: Vec<Op> = Vec::new();
    let mut what: Vec<(&'static str, usize)> = Vec::new();
    let (room0, street0, plot0) = (st.next_number("Room"), st.next_number("Street"), st.next_number("Plot"));
    let mut rooms_json = Vec::new();
    for (k, room) in plan.rooms.iter().enumerate() {
        let Some(kit) = &kit else { break };
        let door = ll::door_side(room, &plan.streets);
        let mid = [0.5 * (room.rect[0] + room.rect[2]), 0.5 * (room.rect[1] + room.rect[3])];
        let y = st.floor_y(mid[0], mid[1]).unwrap_or(0.0);
        let name = format!("Room {}", room0 + k);
        let lines = ll::room_lines(room, door, kit, y, roof);
        let mut door_at = None;
        for (role, l) in &lines {
            let n = match role {
                ll::Role::Door => {
                    door_at = l.split_whitespace().skip(3).take(3).map(|x| x.parse::<f32>().ok()).collect::<Option<Vec<_>>>();
                    name.clone()
                }
                r => format!("{name} {}", r.word()),
            };
            list.push(add_line(line_with_name(l, &n)));
            what.push(("room", k));
        }
        rooms_json.push(json!({"room": name, "rect": room.rect.map(r2), "door": door.0.word(), "door_at": door_at.map(|d| at([d[0], d[1], d[2]])), "y": r2(y)}));
    }
    let mut streets_json = Vec::new();
    for (k, street) in plan.streets.iter().enumerate() {
        let mut pts: Vec<V3> = Vec::new();
        for w in street.points.windows(2) {
            let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            let n = (l / STREET_STEP).ceil().max(1.0) as usize;
            for q in 0..n {
                let t = q as f32 / n as f32;
                let (x, z) = (w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t);
                pts.push([x, st.floor_y(x, z).unwrap_or(0.0), z]);
            }
        }
        let e = *street.points.last().unwrap_or(&[0.0, 0.0]);
        pts.push([e[0], st.floor_y(e[0], e[1]).unwrap_or(0.0), e[1]]);
        if pts.len() > le::PATH_POINTS {
            let keep = pts.len().div_ceil(le::PATH_POINTS - 1);
            let last = *pts.last().unwrap_or(&[0.0; 3]);
            pts = pts.iter().step_by(keep.max(1)).copied().collect();
            if pts.last() != Some(&last) {
                pts.push(last);
            }
        }
        let name = format!("Street {}", street0 + k);
        list.push(add_line(line_with_name(&ll::path_line(&pts, look, street.width), &name)));
        what.push(("street", k));
        let length: f32 = street.points.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
        streets_json.push(json!({"street": name, "from": at(pts[0]), "to": at(*pts.last().unwrap_or(&pts[0])), "width": r2(street.width), "length": r2(length)}));
    }
    let mut plots_json = Vec::new();
    let mut plot_points = Vec::new();
    for (k, p) in plan.plots.iter().enumerate() {
        let y = st.floor_y(p.at[0], p.at[1]).unwrap_or(0.0);
        let name = format!("Plot {}", plot0 + k);
        if mark == "paint" {
            list.push(add_line(line_with_name(&format!("paint _ dirt square at {} {} {} turn {} 0 0 size {} 2 {}", ll::num(p.at[0]), ll::num(y), ll::num(p.at[1]), ll::num(p.yaw), ll::num(p.size[0]), ll::num(p.size[1])), &format!("{name} ground"))));
            what.push(("plot", k));
        }
        list.push(add_line(line_with_name(&format!("point _ at {} {} {} turn {} 0 0", ll::num(p.at[0]), ll::num(y), ll::num(p.at[1]), ll::num(p.yaw)), &name)));
        what.push(("plot point", k));
        plot_points.push((name.clone(), [p.at[0], y, p.at[1]]));
        plots_json.push(json!({"plot": name, "at": at([p.at[0], y, p.at[1]]), "size": [r2(p.size[0]), r2(p.size[1])], "facing": r2(p.yaw), "street": p.street.map(|s| format!("Street {}", street0 + s))}));
    }
    let (ids, warnings) = match st.run(&list, more) {
        Ok(x) => x,
        Err(e) => {
            (st.land, st.land_changed) = before;
            st.refresh();
            return Err(e.into());
        }
    };
    // Each made thing's id by what it is.
    let mut room_ids: Vec<Vec<u32>> = vec![Vec::new(); plan.rooms.len()];
    let mut street_ids = vec![0u32; plan.streets.len()];
    let mut plot_ids: Vec<(Option<u32>, u32)> = vec![(None, 0); plan.plots.len()];
    for (id, (kind, k)) in ids.iter().zip(&what) {
        match *kind {
            "room" => room_ids[*k].push(*id),
            "street" => street_ids[*k] = *id,
            "plot" => plot_ids[*k].0 = Some(*id),
            _ => plot_ids[*k].1 = *id,
        }
    }
    for (j, r) in rooms_json.iter_mut().enumerate() {
        r["ids"] = json!(room_ids[j]);
    }
    for (j, r) in streets_json.iter_mut().enumerate() {
        r["id"] = json!(street_ids[j]);
    }
    for (j, r) in plots_json.iter_mut().enumerate() {
        r["id"] = json!(plot_ids[j].1);
        if let Some(g) = plot_ids[j].0 {
            r["ground"] = json!(g);
        }
    }
    st.keep_out.extend(rects);
    for ((name, p), (_, id)) in plot_points.into_iter().zip(&plot_ids) {
        st.plots.push((name, *id, p));
    }
    let mut a = json!({"ids": ids, "rooms": rooms_json, "streets": streets_json, "plots": plots_json, "levelled": level});
    if !warnings.is_empty() {
        a["warnings"] = json!(warnings);
    }
    Ok(a)
}

// --- Paths ------------------------------------------------------------------------------------------------------------

const PATH_KEYS: [&str; 7] = ["from", "to", "via", "width", "look", "name", "fine"];

/// The path step: a path from `from` through `via` to `to` on the ground (`level_layout::route` for each leg).
fn path_step(st: &mut State, s: &J, more: &dyn Fn(&str, &Edits) -> Vec<le::Problem>) -> Result<J, Stop> {
    let width = number(s, "width")?.unwrap_or(2.0);
    if !(le::PATH_WIDTH.0..=le::PATH_WIDTH.1).contains(&width) {
        return Err(why(format!("a path {width} wide is too wide or too narrow"), format!("give \"width\" from {} to {}", le::PATH_WIDTH.0, le::PATH_WIDTH.1)).into());
    }
    let look = text(s, "look")?.unwrap_or("dirt");
    if !le::PATH_LOOKS.contains(&look) {
        return Err(why(format!("\"{look}\" isn't a path's look"), format!("give \"look\": {}", le::PATH_LOOKS.join(", "))).into());
    }
    let step = number(s, "fine")?.unwrap_or(1.0);
    let mut ends = vec![place_of(st, "from", s.get("from").ok_or_else(|| why("a path step needs \"from\"", "give \"from\" and \"to\": [x, z], [x, y, z], a piece's id, \"start\" or a piece's name"))?)?];
    for v in s.get("via").and_then(J::as_array).cloned().unwrap_or_default() {
        ends.push(place_of(st, "via", &v)?);
    }
    ends.push(place_of(st, "to", s.get("to").ok_or_else(|| why("a path step needs \"to\"", "give \"to\": [x, z], [x, y, z], a piece's id, \"start\" or a piece's name"))?)?);
    let view = View::of(&st.scene.play);
    let mut lay = WorldLay::new(&view, &st.scene.edits);
    let mut pts: Vec<V3> = Vec::new();
    let (mut length, mut tight, mut steepest, mut wading) = (0.0, false, 0.0f32, 0.0);
    let mut moved = Vec::new();
    for (k, w) in ends.windows(2).enumerate() {
        let r = ll::route(&mut lay, w[0], w[1], width, step).map_err(|f| why(format!("leg {k} of the path: {}", f.error), f.fix))?;
        length += r.length;
        tight |= r.tight;
        steepest = steepest.max(r.steepest);
        wading += r.wading;
        if let Some(p) = r.from_moved {
            moved.push(json!({"end": k, "asked": at(w[0]), "to": at(p)}));
        }
        if let Some(p) = r.to_moved {
            moved.push(json!({"end": k + 1, "asked": at(w[1]), "to": at(p)}));
        }
        let skip = usize::from(!pts.is_empty());
        pts.extend(r.points.into_iter().skip(skip));
    }
    drop(lay);
    drop(view);
    if pts.len() > le::PATH_POINTS {
        return Err(why(format!("the path bends too much: {} points, the most a path has is {}", pts.len(), le::PATH_POINTS), "lay it in two steps (\"via\" a point between them), or with fewer \"via\" places").into());
    }
    let mut line = ll::path_line(&pts, look, width);
    if let Some(name) = text(s, "name")? {
        line = line_with_name(&line, name);
    }
    let (ids, warnings) = st.run(&[add_line(line)], more)?;
    let mut a = json!({"ids": ids, "id": ids.first(), "points": pts.len(), "ends": [at(pts[0]), at(*pts.last().unwrap_or(&pts[0]))], "length": r2(length), "steepest": r2(steepest.round()), "wading": r2(wading), "tight": tight});
    if !moved.is_empty() {
        a["moved"] = J::Array(moved);
    }
    let mut warnings = warnings;
    if tight {
        warnings.push(format!("only a way the hero fits along was found, narrower than the path ({width}): somewhere on it, it passes closer than half its width to a wall or a solid"));
    }
    if !warnings.is_empty() {
        a["warnings"] = json!(warnings);
    }
    Ok(a)
}

// --- Scatter ----------------------------------------------------------------------------------------------------------

const SCATTER_KEYS: [&str; 17] = ["thing", "count", "area", "seed", "apart", "size", "paths", "path_gap", "water", "slope", "near", "away", "turn", "scale", "lift", "tries", "keep_out"];

/// A rule's list of `[what, distance]` pairs.
fn rule_list(st: &State, s: &J, k: &str) -> Result<Vec<(ll::From, f32)>, Why> {
    let mut out = Vec::new();
    for v in s.get(k).and_then(J::as_array).cloned().unwrap_or_default() {
        let pair = v.as_array().filter(|a| a.len() == 2).ok_or_else(|| why(format!("\"{k}\": {v} isn't [what, distance]"), format!("give \"{k}\": [[a piece's id, a name or [x, z], a distance], ...]")))?;
        let d = pair[1].as_f64().filter(|d| *d >= 0.0).ok_or_else(|| why(format!("\"{k}\": {} isn't a distance", pair[1]), "give the distance as a number, 0 or more"))? as f32;
        out.push((from_of(st, k, &pair[0])?, d));
    }
    Ok(out)
}

/// The scatter step: N of `thing` in `area` by the rules (`level_layout::scatter`); foliage (`"kind": "plants"`) one
/// plants piece with a spot for each, anything else one piece each (the add operation's own keys, with "at", "turn" and
/// "size" from the scatter).
fn scatter_step(st: &mut State, s: &J, more: &dyn Fn(&str, &Edits) -> Vec<le::Problem>) -> Result<J, Stop> {
    let thing = s.get("thing").filter(|t| t.is_object()).ok_or_else(|| why("a scatter step needs \"thing\"", "give \"thing\": an add operation's keys without its place, e.g. {\"kind\": \"lamp\"}, {\"kind\": \"scenery\", \"scenery\": [PACK, TREE, LEAF, PIECE], \"solid\": \"box\"}, {\"kind\": \"plants\", \"world\": PACK, \"key\": KEY}"))?;
    let kind = thing.get("kind").and_then(J::as_str).ok_or_else(|| why("the scatter's \"thing\" has no \"kind\"", "give \"thing\": {\"kind\": \"lamp\"}, {\"kind\": \"scenery\", ...}, {\"kind\": \"model\", ...} or {\"kind\": \"plants\", ...}"))?.to_string();
    if ["at", "turn", "size", "id", "op"].iter().any(|k| thing.get(*k).is_some()) {
        return Err(why("the scatter's \"thing\" has a place of its own (\"at\", \"turn\", \"size\") or an \"id\"", "leave them out: the scatter gives each its place, turn and scale").into());
    }
    let count = s.get("count").and_then(J::as_u64).ok_or_else(|| why("a scatter step needs \"count\"", format!("give \"count\": how many, 1 to {}", ll::SCATTER_MOST)))? as usize;
    let area = match s.get("area") {
        Some(o @ J::Object(_)) => {
            let c = pair(o, "round")?.ok_or_else(|| why("\"area\" has no \"round\"", "give \"area\": [x0, z0, x1, z1] or {\"round\": [x, z], \"radius\": R}"))?;
            let r = number(o, "radius")?.filter(|r| *r > 0.0).ok_or_else(|| why("\"area\" has no \"radius\"", "give \"area\": {\"round\": [x, z], \"radius\": R}"))?;
            Area::Round { x: c[0], z: c[1], r }
        }
        Some(v) => match numbers(v).as_deref() {
            Some([a, b, c, d]) => Area::Box([*a, *b, *c, *d]),
            _ => return Err(why(format!("\"area\": {v} isn't an area"), "give \"area\": [x0, z0, x1, z1] or {\"round\": [x, z], \"radius\": R}").into()),
        },
        None => return Err(why("a scatter step needs \"area\"", "give \"area\": [x0, z0, x1, z1] or {\"round\": [x, z], \"radius\": R}").into()),
    };
    let mut rules = ll::Scatter::new(count, area);
    rules.seed = s.get("seed").and_then(J::as_u64).unwrap_or(1);
    rules.size = number(s, "size")?.unwrap_or(1.0).max(0.1);
    let apart = number(s, "apart")?;
    rules.off_paths = match s.get("paths") {
        None | Some(J::Null) => true,
        Some(J::String(w)) if w == "off" => true,
        Some(J::String(w)) if w == "any" => false,
        Some(v) => return Err(why(format!("\"paths\": {v} isn't off or any"), "give \"paths\": \"off\" (kept off paths, as when left out) or \"any\"").into()),
    };
    rules.path_gap = number(s, "path_gap")?.unwrap_or(1.0).max(0.0);
    rules.water = match s.get("water") {
        None | Some(J::Null) => None,
        Some(o) => match (number(o, "near")?, number(o, "away")?) {
            (Some(d), None) => Some(ll::WaterRule::Near(d)),
            (None, Some(d)) => Some(ll::WaterRule::Away(d)),
            _ => return Err(why("\"water\" isn't near or away", "give \"water\": {\"near\": D} (within D of water) or {\"away\": D} (no water within D)").into()),
        },
    };
    rules.slope = number(s, "slope")?;
    rules.near = rule_list(st, s, "near")?;
    rules.away = rule_list(st, s, "away")?;
    rules.turn = match s.get("turn") {
        None | Some(J::Null) => ll::Turn::Keep,
        Some(J::String(w)) if w == "random" => ll::Turn::Random,
        Some(v) => ll::Turn::Yaw(v.as_f64().ok_or_else(|| why(format!("\"turn\": {v} isn't a yaw"), "give \"turn\": \"random\" or a yaw in degrees"))? as f32),
    };
    rules.scale = match s.get("scale") {
        None | Some(J::Null) => None,
        Some(v) => match numbers(v).as_deref() {
            Some([a, b]) if *a > 0.0 && *b >= *a => Some((*a, *b)),
            _ => return Err(why(format!("\"scale\": {v} isn't [least, most]"), "give \"scale\": [least, most], each above 0").into()),
        },
    };
    rules.tries = s.get("tries").and_then(J::as_u64).map(|t| (t as usize).min(100_000));
    if flag(s, "keep_out")?.unwrap_or(true) {
        rules.keep_out = st.keep_out.clone();
        // And the plots and rooms of earlier layouts: a plot's painted ground, a room's box round its walls' middles.
        let mut rooms: std::collections::BTreeMap<&str, [f32; 4]> = Default::default();
        for (id, p) in &st.edits().pieces {
            let Some(n) = st.edits().names.get(id) else { continue };
            match p {
                Piece::Paint(x) if n.starts_with("Plot ") => {
                    rules.keep_out.push(Rect { at: [x.place.at[0], x.place.at[2]], half: [0.5 * x.place.size[0].abs(), 0.5 * x.place.size[2].abs()], yaw: x.place.turn[0] });
                }
                _ if n.starts_with("Room ") && n.ends_with(" wall") => {
                    let a = p.place().at;
                    let b = rooms.entry(n.as_str()).or_insert([a[0], a[2], a[0], a[2]]);
                    *b = [b[0].min(a[0]), b[1].min(a[2]), b[2].max(a[0]), b[3].max(a[2])];
                }
                _ => {}
            }
        }
        rules.keep_out.extend(rooms.values().map(|b| Rect::corners(b[0], b[1], b[2], b[3])));
    }
    let plants = kind == "plants";
    rules.stand = !plants;
    // A tree with a solid trunk (foliage key 4's kind; SPEC-0018 Tree trunks) keeps the hero 5.5 times its scale and
    // his own radius from its middle: its footprint is at least that wide, so the paths, rooms and plots it is kept
    // off stay walkable.
    let solid_trunk = plants
        && thing.get("key").and_then(J::as_u64).and_then(|k| u32::try_from(k).ok()).and_then(neopets_sim::foliage::kind).is_some_and(|k| {
            k.family == neopets_sim::foliage::Family::Tree && k.near == Some(200) && k.far.is_none()
        });
    if solid_trunk {
        let most = rules.scale.map_or(1.0, |s| s.1);
        rules.size = rules.size.max(2.0 * (TRUNK * most + neopets_sim::contact::HERO_RADIUS));
    }
    rules.apart = apart.unwrap_or(rules.size).max(0.0);
    let lift = number(s, "lift")?.unwrap_or(if kind == "lamp" { LAMP_LIFT } else { 0.0 });
    let got = {
        let view = View::of(&st.scene.play);
        let mut lay = WorldLay::new(&view, &st.scene.edits);
        ll::scatter(&rules, &st.scene.edits, &mut lay)?
    };
    if got.spots.is_empty() {
        return Err(why(format!("no place in the area keeps to the rules (tried {}; turned away: {})", got.tried, refused_words(&got.refused)), "make the area bigger, the rules looser (\"apart\", \"slope\", \"water\", \"near\"), or give more \"tries\"").into());
    }
    let mut list = Vec::new();
    if plants {
        let only_keys = ["kind", "world", "key", "shade"];
        if let Some(k) = thing.as_object().and_then(|m| m.keys().find(|k| !only_keys.contains(&k.as_str()))) {
            return Err(why(format!("scattered plants take no \"{k}\""), "give \"thing\": {\"kind\": \"plants\", \"world\": PACK, \"key\": KEY} (--level-catalog foliage)").into());
        }
        let pack = thing.get("world").and_then(J::as_u64).ok_or_else(|| why("scattered plants need \"world\"", "give \"world\": the disc world whose foliage it is, and \"key\" (--level-catalog foliage)"))?;
        let key = thing.get("key").and_then(J::as_u64).ok_or_else(|| why("scattered plants need \"key\"", "give \"key\": the foliage key (--level-catalog foliage)"))?;
        let c = area.bounds();
        let o = [0.5 * (c[0] + c[2]), got.spots.iter().map(|p| p.at[1]).fold(f32::INFINITY, f32::min), 0.5 * (c[1] + c[3])];
        let shade = thing.get("shade").and_then(numbers).filter(|n| n.len() == 4).map(|n| format!(" shade {} {} {} {}", n[0], n[1], n[2], n[3])).unwrap_or_default();
        let spots: Vec<String> = got.spots.iter().map(|p| format!("{} {} {} {} {}", ll::num(p.at[0] - o[0]), ll::num(p.at[1] - o[1]), ll::num(p.at[2] - o[2]), ll::num(p.yaw), ll::num(p.scale))).collect();
        list.push(add_line(format!("plants _ world {pack} key {key}{shade} at {} {} {} spots {}", ll::num(o[0]), ll::num(o[1]), ll::num(o[2]), spots.join(" "))));
    } else {
        for p in &got.spots {
            let mut o = thing.clone();
            o["op"] = json!("add");
            o["at"] = json!([r2(p.at[0]), r2(p.at[1] + lift), r2(p.at[2])]);
            if rules.turn != ll::Turn::Keep {
                o["turn"] = json!([r2(p.yaw), 0, 0]);
            }
            if rules.scale.is_some() {
                o["size"] = json!([r2(p.scale), r2(p.scale), r2(p.scale)]);
            }
            let (_, op) = crate::level_op::to_op(&o).map_err(|(error, fix)| why(format!("the scatter's \"thing\": {error}"), fix))?;
            list.push(op);
        }
    }
    let (ids, mut warnings) = st.run(&list, more)?;
    if got.spots.len() < count {
        warnings.push(format!("only {} of {count} found room by the rules (tried {}; turned away: {})", got.spots.len(), got.tried, refused_words(&got.refused)));
    }
    let mut a = json!({"ids": ids, "placed": got.spots.len(), "asked": count, "tried": got.tried, "refused": got.refused, "footprint": r2(rules.size), "apart": r2(rules.apart), "at": got.spots.iter().map(|p| at(p.at)).collect::<Vec<_>>()});
    if !warnings.is_empty() {
        a["warnings"] = json!(warnings);
    }
    Ok(a)
}

fn refused_words(r: &std::collections::BTreeMap<&'static str, usize>) -> String {
    if r.is_empty() {
        return "none".into();
    }
    r.iter().map(|(k, n)| format!("{n} by {k}")).collect::<Vec<_>>().join(", ")
}

// --- Where it shows ---------------------------------------------------------------------------------------------------

/// `--level-layout WORLD FILE.json|- [--dry]`: a layout from a file (or standard input) on one of the user's worlds; one
/// JSON line for each step, then the summary. Exit code 0 when it went in (or would, `--dry`), 1 when it didn't, 2 when
/// it can't be read.
pub(crate) fn cli(rest: &[String]) -> i32 {
    use std::io::{Read as _, Write as _};
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{v}");
    };
    let dry = rest.iter().any(|a| a == "--dry");
    let words: Vec<&String> = rest.iter().filter(|a| *a != "--dry" && *a != "--json").collect();
    let usage = "--level-layout WORLD FILE.json|- [--dry] (docs/LEVEL-AI.md, Laying out a place)";
    let Some(world) = words.first().and_then(|w| w.parse::<u32>().ok()) else {
        say(&json!({"error": "--level-layout needs a world's number", "fix": usage}));
        return 2;
    };
    let text = match words.get(1).map(|w| w.as_str()) {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).map(|_| s).map_err(|e| format!("standard input: {e}"))
        }
        Some(f) => std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}")),
    };
    let input = match text.and_then(|t| serde_json::from_str::<J>(&t).map_err(|e| format!("the layout isn't JSON: {e}"))) {
        Ok(v) => v,
        Err(e) => {
            say(&json!({"error": e, "fix": usage}));
            return 2;
        }
    };
    let answers = layout(world, &input, dry, None);
    for a in &answers {
        say(a);
    }
    i32::from(answers.last().and_then(|s| s.get("ok")).and_then(J::as_bool) != Some(true))
}

/// A level script's `layout {JSON}`: the layout on the world given in it as "world", or on the one being edited; the
/// world loaded headless as `--level-layout` loads it (the game's own is left as it is: the editor reads the file
/// again). Its answers, each a line of JSON.
pub(crate) fn script(text: &str, editing: u32) -> Vec<String> {
    let answers = match serde_json::from_str::<J>(text) {
        Ok(v) => {
            let world = v.get("world").and_then(J::as_u64).and_then(|w| u32::try_from(w).ok()).unwrap_or(editing);
            layout(world, &v, false, None)
        }
        Err(e) => vec![json!({"error": format!("the layout isn't JSON: {e}"), "fix": "write layout then the steps as JSON on one line: {\"steps\": [...]}"})],
    };
    answers.iter().map(J::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::World;

    /// A flat stage with a box, a wall of boxes with a gap, and a sheet of deep water.
    const LEVEL: &str = "neo-rs level 1
start at 0 0 -30 turn 0 0 0
solid 1 box at 0 0 0 size 10 3 10
solid 2 box at 30 0 -20 size 2 4 36
solid 3 box at 30 0 23 size 2 4 30
water 4 deep at -30 1 20 size 12 2 12
";

    fn world() -> (World, Edits) {
        let (edits, errors) = Edits::parse(LEVEL);
        assert!(errors.is_empty(), "{errors:?}");
        let mut w = World::test_stage(91000);
        w.apply_edits(&edits);
        (w, edits)
    }

    #[test]
    fn a_path_on_the_stage_goes_round_the_box_and_through_the_gap() {
        let (w, e) = world();
        let v = View::bare(&w);
        let mut lay = WorldLay::new(&v, &e);
        let r = ll::route(&mut lay, [-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], 2.0, 1.0).unwrap();
        for p in &r.points {
            assert!(Rect::corners(-5.0, -5.0, 5.0, 5.0).distance(p[0], p[2]) >= 1.0 - 1e-3, "{r:?}");
        }
        // Through the gap in the wall at x = 30 (z from -2 to 8).
        let r = ll::route(&mut lay, [20.0, 0.0, -30.0], [40.0, 0.0, -30.0], 2.0, 1.0).unwrap();
        assert!(r.points.iter().any(|p| (p[0] - 30.0).abs() < 3.0 && (-2.0..=8.0).contains(&p[2])), "{r:?}");
        // Round the deep water.
        let r = ll::route(&mut lay, [-45.0, 0.0, 20.0], [-15.0, 0.0, 20.0], 2.0, 1.0).unwrap();
        assert!(r.points.iter().all(|p| Rect::corners(-36.0, 14.0, -24.0, 26.0).distance(p[0], p[2]) > 0.0), "{r:?}");
    }

    #[test]
    fn the_water_and_the_ground_are_read_from_the_stage() {
        let (w, e) = world();
        let v = View::bare(&w);
        let mut lay = WorldLay::new(&v, &e);
        assert!(lay.water_within(-30.0, 30.0, 5.0).is_some_and(|d| (d - 4.0).abs() < 1e-3));
        assert!(lay.water_within(0.0, 30.0, 5.0).is_none());
        let c = lay.cell(-30.0, 20.0, query::TOP).unwrap();
        assert!(!c.walk, "{c:?}");
        assert!(lay.cell(-10.0, -20.0, query::TOP).unwrap().walk);
        assert!(!lay.clear([0.0, 0.0, 0.0], 1.0) && lay.clear([-10.0, 0.0, -20.0], 1.0));
    }

    #[test]
    fn layouts_are_read_and_bad_steps_refused_before_the_world_is_loaded() {
        assert!(split(&json!({"steps": []}), false).is_err());
        assert!(split(&json!({"steps": [{"step": "path"}], "dry": true}), false).unwrap().1);
        assert!(split(&json!({"steps": [{"step": "path"}], "colour": 1}), false).is_err());
        assert!(read_step(&json!({"step": "dig"})).is_err());
        assert!(read_step(&json!({"step": "path", "form": [0, 0]})).unwrap_err().1.contains("from"));
        assert!(read_step(&json!({"step": "ground", "describe": "valley north-south, river in it"})).is_ok());
        assert!(read_step(&json!({"step": "ground", "describe": "a mountain"})).is_err());
        assert!(read_step(&json!({"step": "ground", "shapes": [{"shape": "valley", "run": "north to south", "size": "large"}, {"shape": "river", "where": "in it"}]})).is_ok());
        assert!(read_step(&json!({"step": "ground", "shapes": [{"shape": "valley", "size": "huge"}]})).is_err());
        // A layout of a disc world is refused whole.
        let a = layout(1023, &json!({"steps": [{"step": "path", "from": [0, 0], "to": [1, 1]}]}), true, None);
        assert!(a[0]["error"].as_str().unwrap().contains("isn't one of the user's") && a[1]["ok"] == json!(false));
    }

    #[test]
    fn a_kit_is_read_from_the_catalogues_kit_lines() {
        let lines: Vec<String> = [
            "kit 700 wall scenery 0 5 0 about 4.0 x 3.0 x 0.5, 2 there (Somewhere)",
            "kit 684 wall scenery 0 2095760 0 about 9.2 x 9.0 x 0.8, 40 there (Town)",
            "kit 684 floor model 12 about 16.1 x 0.4 x 16.1, 9 there (Town)",
            "kit 684 roof scenery 0 909728 0 about 23.2 x 5.8 x 23.2, 9 there (Town)",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let k = kit_of(&lines, None).unwrap();
        assert_eq!(k.wall.thing, Thing::Scenery { pack: 684, tree: 0, leaf: 2095760, piece: 0 });
        assert_eq!(k.floor.unwrap().thing, Thing::Model { pack: 684, object: 12 });
        assert!(k.roof.unwrap().size == [23.2, 5.8, 23.2]);
        assert!(kit_of(&lines, Some(&json!(700))).is_err());
        assert!(kit_of(&lines, Some(&json!({"pack": 700, "floor": 0}))).unwrap().floor.is_none());
        // Given whole, the catalogue not read.
        let k = kit_given(Some(&json!({"wall": {"scenery": [684, 0, 2095760, 0], "size": [9.2, 9, 0.8]}, "floor": {"model": [684, 12], "size": [16.1, 0.4, 16.1]}}))).unwrap().unwrap();
        assert!(k.wall.size == [9.2, 9.0, 0.8] && k.floor.unwrap().thing == Thing::Model { pack: 684, object: 12 } && k.roof.is_none());
        assert!(kit_given(Some(&json!({"wall": {"scenery": [684, 0, 1]}}))).is_err());
        assert!(kit_given(Some(&json!(684))).unwrap().is_none());
    }
}
