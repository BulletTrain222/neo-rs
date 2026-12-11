//! Where things are (docs/EDITOR-ROADMAP.md part 68; this build's own tool for AIs, not the game's): the questions an
//! AI that can't see a world asks about it, answered as data (a JSON object an answer) from the game's own ground probe
//! (`World::probe`: a disc land's floors, the user's hills, sculpted ground, solids, steps, rocks, added models' floors
//! and water), its walls (the ground grid's frame records and the placed objects'), the solids the hero meets
//! (`RouteSolids`), the autopilot's route search (`Play::route_lattice`, as `route_avoiding` runs it) and the walking
//! meshes.
//!
//! - `height X Z`: the ground at X Z from the top down: each floor's height and what it is (floor, water wading or
//!   deep, deadly ground), its slope; or nothing.
//! - `walk X Y Z X Y Z`: whether the hero can walk from A to B, how far, and the route as points on the ground.
//! - `free X Y Z SIZE [RADIUS]`: the nearest spot where something SIZE across stands on dry ground clear of walls,
//!   solids, pieces and water.
//! - `near X Y Z R`: what is within R: the level's pieces, and a disc world's (or a land's) doors, chests, characters
//!   and placed objects.
//! - `line X Y Z X Y Z`: whether the straight line is clear, else the first thing it meets and where.
//!
//! `load` reads a world once without a window (`Play::load` as the game loads a world, the user's world entered on it as
//! the game enters one, the added models' solid parts read as the play trace reads them); `Scene::answer` answers a
//! query (a line of words, an array of them, or an object with named fields) as a JSON object, or `{"error", "fix"}`.
//! A play session's script asks the same with `query ...` (`answer_live`).

use super::{AddedState, Play, RouteSolids, World};
use neopets_data::ground::{FrameRecord, OwnerPose};
use neopets_data::trigger::ObjectHeader;
use neopets_sim::contact::{self, BoxShape};
use neopets_sim::level_edit::{self as le, Edits, Piece, Thing};
use neopets_sim::motion::HERO_HEIGHT;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

/// A ceiling above everything: the top surface.
pub(super) const TOP: f32 = 1.0e6;
/// The most floors a `height` lists.
const FLOORS_MOST: usize = 16;
/// How close under a floor another is the same ground for `height` (no body stands between them).
const SAME_GROUND: f32 = 0.5;
/// The route search's node limit for `walk`.
const ROUTE_NODES: usize = 120_000;
/// How many times `walk` searches again round the deadly ground and deep water a route crossed.
const ROUTE_TRIES: usize = 8;
/// `free`'s search radius when none is asked (at least; four times the size when that is more).
const FREE_RADIUS: f32 = 20.0;
/// `line`'s ground samples apart.
const LINE_STEP: f32 = 0.25;

type V3 = [f32; 3];

/// One query, parsed.
#[derive(Clone, Debug, PartialEq)]
pub enum Query {
    Height { x: f32, z: f32 },
    Walk { from: V3, to: V3 },
    Free { at: V3, size: f32, radius: Option<f32> },
    Near { at: V3, radius: f32 },
    Line { from: V3, to: V3 },
}

/// The words of each query, for the errors' fixes.
pub const USAGE: &str = "height X Z | walk X Y Z X Y Z | free X Y Z SIZE [RADIUS] | near X Y Z R | line X Y Z X Y Z";

/// A failure as the AI tools answer one: what went wrong and how to fix it.
pub fn error(what: impl Into<String>, fix: impl Into<String>) -> Value {
    json!({"error": what.into(), "fix": fix.into()})
}

/// A query from a line of words (`height 10 20`), an array of words and numbers, or an object (`{"query": "height",
/// "at": [10, 20]}`; `walk` and `line` take `from` and `to`, `free` `at`, `size` and `radius`, `near` `at` and
/// `radius`). Err: the error answer.
pub fn parse(q: &Value) -> Result<Query, Value> {
    match q {
        Value::String(s) => parse_words(&s.split_whitespace().map(str::to_string).collect::<Vec<_>>()),
        Value::Array(a) => parse_words(&a.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string)).collect::<Vec<_>>()),
        Value::Object(o) => {
            let word = o.get("query").and_then(Value::as_str).unwrap_or("");
            let num = |k: &str| o.get(k).and_then(Value::as_f64).map(|v| v as f32);
            let point = |k: &str| -> Option<Vec<f32>> { o.get(k)?.as_array()?.iter().map(|v| v.as_f64().map(|v| v as f32)).collect() };
            let three = |k: &str| point(k).filter(|p| p.len() == 3).map(|p| [p[0], p[1], p[2]]);
            let bad = |want: &str| error(format!("the {word} query wants {want}"), format!("send {{\"query\": \"{word}\", {want}}}"));
            match word {
                "height" => match point("at").as_deref() {
                    Some([x, z]) | Some([x, _, z]) => Ok(Query::Height { x: *x, z: *z }),
                    _ => match (num("x"), num("z")) {
                        (Some(x), Some(z)) => Ok(Query::Height { x, z }),
                        _ => Err(bad("\"at\": [X, Z]")),
                    },
                },
                "walk" | "line" => match (three("from"), three("to")) {
                    (Some(from), Some(to)) if word == "walk" => Ok(Query::Walk { from, to }),
                    (Some(from), Some(to)) => Ok(Query::Line { from, to }),
                    _ => Err(bad("\"from\": [X, Y, Z], \"to\": [X, Y, Z]")),
                },
                "free" => match (three("at"), num("size")) {
                    (Some(at), Some(size)) => Ok(Query::Free { at, size, radius: num("radius") }),
                    _ => Err(bad("\"at\": [X, Y, Z], \"size\": S (and \"radius\": R if you like)")),
                },
                "near" => match (three("at"), num("radius")) {
                    (Some(at), Some(radius)) => Ok(Query::Near { at, radius }),
                    _ => Err(bad("\"at\": [X, Y, Z], \"radius\": R")),
                },
                _ => Err(error(format!("no query \"{word}\""), format!("\"query\" is one of height, walk, free, near, line ({USAGE})"))),
            }
        }
        _ => Err(error("a query is words, an array or an object", USAGE)),
    }
}

/// A query from its words: the query's name, then its numbers.
pub fn parse_words(words: &[String]) -> Result<Query, Value> {
    let Some(word) = words.first() else { return Err(error("an empty query", USAGE)) };
    let n: Vec<f32> = words[1..].iter().filter_map(|w| w.parse::<f32>().ok().filter(|x| x.is_finite())).collect();
    if n.len() != words.len() - 1 {
        return Err(error(format!("{word}: every word after the query's name must be a number"), USAGE));
    }
    let want = |w: &str| error(format!("{word} takes {w}, not {} numbers", n.len()), format!("{word} {w}"));
    match (word.as_str(), n.len()) {
        ("height", 2) => Ok(Query::Height { x: n[0], z: n[1] }),
        // `height X Y Z` too (the Y is passed over: every floor at X Z is listed).
        ("height", 3) => Ok(Query::Height { x: n[0], z: n[2] }),
        ("height", _) => Err(want("X Z")),
        ("walk", 6) => Ok(Query::Walk { from: [n[0], n[1], n[2]], to: [n[3], n[4], n[5]] }),
        ("walk", _) => Err(want("X Y Z X Y Z")),
        ("line", 6) => Ok(Query::Line { from: [n[0], n[1], n[2]], to: [n[3], n[4], n[5]] }),
        ("line", _) => Err(want("X Y Z X Y Z")),
        ("free", 4) => Ok(Query::Free { at: [n[0], n[1], n[2]], size: n[3], radius: None }),
        ("free", 5) => Ok(Query::Free { at: [n[0], n[1], n[2]], size: n[3], radius: Some(n[4]) }),
        ("free", _) => Err(want("X Y Z SIZE [RADIUS]")),
        ("near", 4) => Ok(Query::Near { at: [n[0], n[1], n[2]], radius: n[3] }),
        ("near", _) => Err(want("X Y Z R")),
        _ => Err(error(format!("no query \"{word}\""), USAGE)),
    }
}

/// A number as the answers give it: to a hundredth.
fn r2(v: f32) -> Value {
    json!(((v as f64) * 100.0).round() / 100.0)
}

fn at(p: V3) -> Value {
    Value::Array(p.iter().map(|&v| r2(v)).collect())
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn dist(a: V3, b: V3) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

fn lerp(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])]
}

// --- What the queries read --------------------------------------------------------------------------------------------

/// What the queries read of a loaded game: its current world, the world drawn with it, and the shapes that need the
/// game's poses and plants (the placed objects' and added models' solids, tree trunks), with what each is.
pub struct View<'a> {
    pub world: &'a World,
    other: Option<&'a World>,
    /// The hero's body against the solids, as the route search keeps it clear of them.
    pub(super) solids: RouteSolids,
    /// The placed objects' solid upright cylinders and the tree trunks (base, length, radius), with what each is.
    cylinders: Vec<(V3, f32, f32, Value)>,
    /// The placed objects and added models with solid volumes: pose, what it is, header.
    pub(super) posed: Vec<(OwnerPose, Value, &'a ObjectHeader)>,
    /// The drawn placed objects: index and where they stand (their matrices' origins).
    objects: Vec<(usize, V3)>,
}

impl<'a> View<'a> {
    /// A game as it is now.
    pub fn of(play: &'a Play) -> Self {
        let w = &play.world;
        let objc = play.all_object_cylinders();
        let trees = play.tree_cylinders();
        let mut cylinders: Vec<(V3, f32, f32, Value)> = objc.iter().map(|&(b, l, r)| (b, l, r, json!({"what": "object"}))).collect();
        cylinders.extend(trees.iter().map(|&(b, l, r)| (b, l, r, json!({"what": "tree"}))));
        let mut more = objc;
        more.extend(trees);
        let mut posed = Vec::new();
        let mut objects = Vec::new();
        for (i, o) in w.objects.iter().enumerate() {
            let (Some(o), Some(m)) = (o, play.object_matrix(w.pack, i)) else { continue };
            if o.tree.is_some() {
                objects.push((i, [m[12], m[13], m[14]]));
            }
            if let Some(Some(h)) = w.headers.get(i) {
                posed.push((OwnerPose { current: m, rest: o.rest }, json!({"what": "object", "id": i}), h));
            }
        }
        for (k, (pose, s)) in w.user_models.iter().enumerate() {
            if let Some(h) = &s.header {
                let what = w.user_model_ids.get(k).map_or_else(|| json!({"what": "piece"}), |m| json!({"what": "piece", "id": m.0}));
                posed.push((*pose, what, h));
            }
        }
        View { world: w, other: play.other.as_ref(), solids: RouteSolids::build(w, more), cylinders, posed, objects }
    }

    /// A world alone (no placed objects posed, no plants): the tests' synthetic worlds.
    #[cfg(test)]
    pub fn bare(world: &'a World) -> Self {
        View { world, other: None, solids: RouteSolids::build(world, Vec::new()), cylinders: Vec::new(), posed: Vec::new(), objects: Vec::new() }
    }

    /// The placed objects' and added models' pushing boxes and spheres near `p` (`Play::header_solids`).
    fn object_solids(&self, p: V3) -> Vec<(OwnerPose, Vec<BoxShape>, Vec<(V3, f32)>)> {
        self.posed.iter().filter_map(|(pose, _, h)| Play::header_solids(h, *pose, p, self.world.collis_mask)).collect()
    }
}

// --- What the ground is -----------------------------------------------------------------------------------------------

/// A floor the probe found, and what it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub y: f32,
    /// "floor", "water" or "deadly".
    pub is: &'static str,
    /// Water over it: "wading" or "deep", and the water's surface.
    pub water: Option<(&'static str, f32)>,
    /// A hurting surface (the game's surface word 2: it hurts the hero standing on it).
    pub hurts: bool,
    /// Degrees from level.
    pub slope: f32,
}

impl Floor {
    /// Dry ground that neither kills nor hurts, not too steep to walk up: where a thing can stand.
    pub fn dry(&self) -> bool {
        self.is == "floor" && self.water.is_none() && !self.hurts && !self.steep()
    }

    /// Steeper than the hero walks up (the guide's 25.8 degrees: `level_edit::RAMP_LIMIT_DEGREES`).
    pub fn steep(&self) -> bool {
        self.slope > le::RAMP_LIMIT_DEGREES
    }

    /// Where the hero can stand and walk on: not deadly, not deep water.
    pub(super) fn walkable(&self) -> bool {
        self.is != "deadly" && !matches!(self.water, Some(("deep", _)))
    }

    fn json(&self) -> Value {
        let mut v = json!({"y": r2(self.y), "is": self.is, "slope": r2(self.slope.round()), "steep": self.steep()});
        if let Some((how, surface)) = self.water {
            v["water"] = json!(how);
            v["surface"] = r2(surface);
        }
        if self.hurts {
            v["hurts"] = json!(true);
        }
        v
    }
}

/// What the probe's hit at (x, z) is, by the game's rules for the hero standing there (`Play`'s ground step, SPEC-0055
/// 8A and SPEC-0057 7A): kind-2 ground is deadly (with the deep-water surface word 8 it is deep water); a linked
/// overlay or the level's wading water above the floor is water over it, deep where its surface is more than 2.3 up
/// (`death::deep_overlay_kill`); surface word 2 hurts.
pub fn classify(w: &World, h: &neopets_data::ground::ProbeHit, x: f32, z: f32) -> Floor {
    let slope = h.normal[1].clamp(-1.0, 1.0).acos().to_degrees();
    if h.kind == Some(2) {
        let deep = h.surface == Some(8);
        return Floor { y: h.height, is: if deep { "water" } else { "deadly" }, water: deep.then_some(("deep", h.height)), hurts: false, slope };
    }
    let overlay = h.overlay.and_then(|i| w.overlay_at(i, x, z)).filter(|&(r, _)| r > h.height + 0.3);
    let wade = w.wade_over(x, z).filter(|&r| r > h.height);
    let surface = match (overlay.map(|o| o.0), wade) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let water = surface.map(|r| (if neopets_sim::death::deep_overlay_kill(r, h.height) { "deep" } else { "wading" }, r));
    let hurts = h.surface == Some(2) || overlay.is_some_and(|o| o.1 == 2);
    Floor { y: h.height, is: if water.is_some() { "water" } else { "floor" }, water, hurts, slope }
}

/// Every floor at (x, z), from the top down (the probe again a unit under each one found; the probe takes a floor a
/// little above its ceiling, so one found again is passed and the ceiling lowered). A floor within `SAME_GROUND` under
/// the one above is that ground's (a road laid a little over the land), not one of its own.
pub fn floors(w: &World, x: f32, z: f32) -> Vec<Floor> {
    let mut out: Vec<Floor> = Vec::new();
    let mut c = TOP;
    for _ in 0..4 * FLOORS_MOST {
        if out.len() >= FLOORS_MOST {
            break;
        }
        let h = w.probe(x, z, c);
        if !h.found {
            break;
        }
        if out.last().is_some_and(|f| h.height >= f.y - SAME_GROUND) {
            c -= 1.0;
            continue;
        }
        out.push(classify(w, &h, x, z));
        c = h.height.min(c) - 1.0;
    }
    out
}

/// The floor the hero's feet near `p` take: the highest at or under 2.5 above it (as the route search probes), else the
/// top one.
pub(super) fn floor_under(w: &World, p: V3) -> Option<Floor> {
    let h = w.probe(p[0], p[2], p[1] + 2.5);
    let h = if h.found { h } else { w.probe(p[0], p[2], TOP) };
    h.found.then(|| classify(w, &h, p[0], p[2]))
}

fn height(w: &World, x: f32, z: f32) -> Value {
    let list = floors(w, x, z);
    let mut v = json!({"query": "height", "x": r2(x), "z": r2(z)});
    match list.first() {
        Some(top) => {
            v["at"] = at([x, top.y, z]);
            v["is"] = json!(top.is);
            if let Some((how, surface)) = top.water {
                v["water"] = json!(how);
                v["surface"] = r2(surface);
            }
        }
        None => v["is"] = json!("nothing"),
    }
    v["floors"] = Value::Array(list.iter().map(Floor::json).collect());
    v
}

// --- Walking ----------------------------------------------------------------------------------------------------------

/// The route search's lattice cell of a point (`Play::route_lattice`'s key without its height band).
fn cell(x: f32, z: f32) -> (i32, i32) {
    ((x / 4.0).round() as i32, (z / 4.0).round() as i32)
}

/// Whether the hero walks straight from `a` to `b` (both on the ground) by the route search's own step rules, a unit at a
/// time: ground no more than 1.5 above the last spot, not deadly and not deep water, no wall crossed 1.5 above the
/// ground, the body clear of the solids.
fn straight_walk(v: &View, a: V3, b: V3) -> bool {
    let w = v.world;
    let n = dist(a, b).ceil().max(1.0) as usize;
    let mut last = a;
    for i in 1..=n {
        let q = lerp(a, b, i as f32 / n as f32);
        let h = w.probe(q[0], q[2], last[1] + 2.5);
        if !h.found || h.height > last[1] + 1.5 || !classify(w, &h, q[0], q[2]).walkable() {
            return false;
        }
        let here = [q[0], h.height, q[2]];
        let (p0, p1) = ([last[0], last[1] + 1.5, last[2]], [here[0], here[1] + 1.5, here[2]]);
        if w.ground.as_ref().is_some_and(|g| g.frames_at(p0[0], p0[2]).iter().chain(g.frames_at(p1[0], p1[2]).iter()).any(|f| f.crossed_by(p0, p1))) {
            return false;
        }
        if v.solids.hits(w, here) {
            return false;
        }
        last = here;
    }
    true
}

/// The lattice route's points pulled straight where the hero walks straight between them (`straight_walk`).
fn pull(v: &View, pts: &[V3]) -> Vec<V3> {
    let mut out = vec![pts[0]];
    let mut i = 0;
    while i + 1 < pts.len() {
        let mut j = i + 1;
        while j + 1 < pts.len() && straight_walk(v, pts[i], pts[j + 1]) {
            j += 1;
        }
        out.push(pts[j]);
        i = j;
    }
    out
}

fn walk(v: &View, from: V3, to: V3) -> Value {
    let w = v.world;
    let Some(fa) = floor_under(w, from) else {
        return error(format!("no ground under the start {:.2} {:.2}", from[0], from[2]), "start on the ground: `height X Z` says where there is some");
    };
    let Some(fb) = floor_under(w, to) else {
        return error(format!("no ground under the end {:.2} {:.2}", to[0], to[2]), "end on the ground: `height X Z` says where there is some");
    };
    let (a, b) = ([from[0], fa.y, from[2]], [to[0], fb.y, to[2]]);
    let mut out = json!({"query": "walk", "from": at(a), "to": at(b), "straight": r2(dist(a, b))});
    // The walking meshes (what the world's characters walk by): whether one holds A and reaches B.
    out["walkers"] = mesh_walk(w, a, b);
    if !fb.walkable() {
        out["reachable"] = json!(false);
        out["why"] = json!(format!("the end is {}", if fb.is == "deadly" { "deadly ground" } else { "deep water" }));
        return out;
    }
    // The autopilot's search (`route_avoiding`): first a route the hero's body fits along; failing that, the plain one
    // (said: `tight`). Its goal: a lattice point within 3 of B across and 2.5 up or down (`Goal::PointAt`). Deadly
    // ground and deep water a route crossed are kept out of (the autopilot's cells to avoid) and it searches again.
    let reached = |nx: f32, nz: f32, h: f32, other: bool| !other && (b[0] - nx).hypot(b[2] - nz) <= 3.0 && (h - b[1]).abs() < 2.5;
    let search = |avoid: &HashSet<(i32, i32)>, solids: Option<&RouteSolids>| Play::route_lattice(w, v.other, a, ROUTE_NODES, avoid, solids, &reached, &|_| None).0;
    let mut avoid: HashSet<(i32, i32)> = HashSet::new();
    let mut found: Option<(Vec<V3>, bool)> = None;
    for _ in 0..ROUTE_TRIES {
        let (route, tight) = match search(&avoid, Some(&v.solids)) {
            Some(r) => (r, false),
            None => match search(&avoid, None) {
                Some(r) => (r, true),
                None => break,
            },
        };
        let mut pts = vec![a];
        let mut bad = Vec::new();
        for p in route {
            let last = *pts.last().unwrap_or(&a);
            let h = w.probe(p[0], p[1], last[1] + 2.5);
            let y = if h.found { h.height } else { last[1] };
            if h.found && !classify(w, &h, p[0], p[1]).walkable() {
                bad.push(cell(p[0], p[1]));
            }
            pts.push([p[0], y, p[1]]);
        }
        if bad.is_empty() {
            if dist(*pts.last().unwrap_or(&a), b) > 0.01 {
                pts.push(b);
            }
            found = Some((pts, tight));
            break;
        }
        avoid.extend(bad);
    }
    let Some((pts, tight)) = found else {
        out["reachable"] = json!(false);
        out["why"] = json!(if avoid.is_empty() {
            "the route search found no way on the ground (walls, drops, climbs over 1.5 or solids in between)"
        } else {
            "every way found crosses deadly ground or deep water"
        });
        return out;
    };
    let lattice = pts.len();
    let pts = pull(v, &pts);
    out["reachable"] = json!(true);
    out["distance"] = r2(pts.windows(2).map(|p| dist(p[0], p[1])).sum());
    out["route"] = Value::Array(pts.iter().map(|&p| at(p)).collect());
    out["steps"] = json!(lattice.saturating_sub(1));
    if tight {
        out["tight"] = json!(true);
    }
    out
}

/// The walking mesh that holds `a` (as a walker standing there takes it), and whether it reaches `b`, with about how
/// far by its triangles' middles; null when no mesh holds `a`.
fn mesh_walk(w: &World, a: V3, b: V3) -> Value {
    use neopets_sim::navbuild;
    let Some((i, ta)) = navbuild::pick(&w.navmeshes, a) else { return Value::Null };
    let m = &w.navmeshes[i];
    let path = m.first_holding(b).and_then(|tb| navbuild::route_path(m, ta, tb));
    match path {
        Some(path) => {
            let mut pts: Vec<V3> = vec![a];
            pts.extend(path.iter().skip(1).take(path.len().saturating_sub(2)).map(|&t| m.centroid(t)));
            pts.push(b);
            let long: f32 = pts.windows(2).map(|p| (p[1][0] - p[0][0]).hypot(p[1][2] - p[0][2])).sum();
            json!({"mesh": i, "joined": true, "length": r2(long)})
        }
        None => json!({"mesh": i, "joined": false}),
    }
}

// --- Free spots -------------------------------------------------------------------------------------------------------

fn plane(q: [f32; 4], p: V3) -> f32 {
    q[0] * p[0] + q[1] * p[1] + q[2] * p[2] + q[3]
}

/// Whether a body of radius `r`, `tall` high, with its feet at `p` reaches a wall (a frame record's rectangle: its face
/// plane, its run along it from 0 to its length, its top plane from 0 at its bottom to its height at its top edge) from
/// either side.
fn wall_touches(f: &FrameRecord, p: V3, r: f32, tall: f32) -> bool {
    if f.top[1] == 0.0 || f.length <= 0.0 || f.face[1].abs() > 0.9 {
        return false;
    }
    let mid = [p[0], p[1] + 0.5 * tall, p[2]];
    if plane(f.face, mid).abs() >= r || !(-r..=f.length + r).contains(&plane(f.run, mid)) {
        return false;
    }
    let (u0, u1) = (plane(f.top, p), plane(f.top, [p[0], p[1] + tall, p[2]]));
    u0.max(u1) > 0.0 && u0.min(u1) < f.height
}

/// The ground grid's walls and the placed objects' (in the world, posed) near (x, z) within `r`: the cells every 2
/// units across the square round it, each record once.
fn walls_near(w: &World, x: f32, z: f32, r: f32) -> Vec<FrameRecord> {
    let Some(g) = w.ground.as_ref() else { return Vec::new() };
    let owner = |o: usize| w.owner_poses.get(&o).copied();
    let n = (r / 2.0).ceil().max(1.0) as i32;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for i in -n..=n {
        for j in -n..=n {
            let (qx, qz) = (x + r * i as f32 / n as f32, z + r * j as f32 / n as f32);
            let own = g.frames_at(qx, qz).into_iter().map(|f| (0usize, f));
            for (o, f) in own.chain(g.object_frames_world(qx, qz, &owner).into_iter().map(|(o, f)| (o + 1, f))) {
                if seen.insert((o, f.patch, f.entry, f.own)) {
                    out.push(f);
                }
            }
        }
    }
    out
}

/// Whether a body `size` across (radius r = size / 2, as tall as it is wide or the hero, whichever is more) with its
/// feet at `p` touches what the route search keeps the hero clear of (`RouteSolids` at this radius: the cylinders,
/// spheres and boxes of every grid cell it reaches), a wall from either side (`wall_touches`), or a placed object's or
/// added model's own boxes and spheres. A box is met at the feet, the middle and the top (the game's push takes the
/// feet).
pub(super) fn body_hits(v: &View, p: V3, size: f32) -> bool {
    let w = v.world;
    let s = &v.solids;
    let r = 0.5 * size;
    let tall = size.max(HERO_HEIGHT);
    let levels = [0.0, 0.5 * tall, tall - 0.1];
    let up = |k: f32| [p[0], p[1] + k, p[2]];
    let c = |x: f32| (x / super::ROUTE_CELL).floor() as i32;
    let mut seen = (HashSet::new(), HashSet::new(), HashSet::new());
    for cx in c(p[0] - r)..=c(p[0] + r) {
        for cz in c(p[2] - r)..=c(p[2] + r) {
            let Some((cyl, sph, bxs)) = s.cells.get(&(cx, cz)) else { continue };
            for &i in cyl {
                let (b, l, rad) = s.cylinders[i];
                if seen.0.insert(i) && contact::upright_cylinder_push(p, r, tall, b, l, rad).is_some() {
                    return true;
                }
            }
            for &i in sph {
                let (o, rad) = s.spheres[i];
                if seen.1.insert(i) && segment_sphere(p, up(tall), o, rad + r).is_some() {
                    return true;
                }
            }
            for &i in bxs {
                if seen.2.insert(i) && levels.iter().any(|&k| contact::push(up(k), &s.boxes[i], r).is_some()) {
                    return true;
                }
            }
        }
    }
    if walls_near(w, p[0], p[2], r).iter().any(|f| wall_touches(f, p, r, tall)) {
        return true;
    }
    v.object_solids(p).iter().any(|(pose, boxes, spheres)| {
        let (q, top) = (super::rest_point(pose, p), super::rest_point(pose, up(tall)));
        boxes.iter().any(|b| levels.iter().any(|&k| contact::push(super::rest_point(pose, up(k)), b, r).is_some())) || spheres.iter().any(|&(o, rad)| segment_sphere(q, top, o, rad + r).is_some())
    })
}

/// The level's pieces that stand on the ground taking room that isn't a solid's, each with its middle and the radius
/// of its footprint (this build's own sizes; the file gives none): characters, items, chests, save points,
/// breakables, books, dig sites, signs, lamps and bosses; doors and puzzle pieces by their sizes. Solids, rocks,
/// climbing pieces and added models with solid parts are met as solids; areas, points, paths and cameras take no room.
pub(super) fn occupants(edits: &Edits) -> Vec<(u32, V3, f32)> {
    let half = |p: &le::Place| 0.5 * p.size[0].abs().max(p.size[2].abs());
    edits
        .pieces
        .iter()
        .filter_map(|(&id, p)| {
            let place = p.place();
            let r = match p {
                Piece::Added(a) => match a.thing {
                    Thing::Character { .. } => 1.2,
                    Thing::Item { .. } => 0.5,
                    _ => return None,
                },
                Piece::Chest(_) | Piece::Save(_) => 1.5,
                Piece::Breakable(_) | Piece::Book(_) | Piece::Dig(_) => 1.0,
                Piece::Sign(_) => 0.75,
                Piece::Lamp(_) => 0.5,
                Piece::Boss(_) => 2.0,
                Piece::Door(_) | Piece::Puzzle(_) => half(&place).max(0.5),
                _ => return None,
            };
            Some((id, place.at, r))
        })
        .collect()
}

/// Whether a thing `size` across stands at (x, z) on the floor under `ceiling` (`free`'s test, and part 79's
/// placements'): on dry ground all round (under its rim and halfway in, about as high), clear of `others` (the level's
/// pieces that take room, `occupants`) and of what `body_hits` meets. Its feet, or why not.
pub(super) fn stands(v: &View, others: &[(u32, V3, f32)], x: f32, z: f32, ceiling: f32, size: f32) -> Result<V3, String> {
    let w = v.world;
    let r = 0.5 * size;
    let tolerance = 0.5 + 0.5 * r;
    let h = w.probe(x, z, ceiling);
    if !h.found {
        return Err("there is no ground there".into());
    }
    let floor = classify(w, &h, x, z);
    if !floor.dry() {
        let what = match (floor.is, floor.water) {
            (_, Some((deep, _))) => format!("{deep} water is there"),
            ("deadly", _) => "the ground there is deadly".to_string(),
            _ if floor.hurts => "the ground there hurts".to_string(),
            _ => format!("the ground there is too steep ({:.0} degrees)", floor.slope),
        };
        return Err(what);
    }
    let rim = [r, 0.5 * r].iter().all(|&rr| {
        (0..8).all(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            let (rx, rz) = (x + rr * a.cos(), z + rr * a.sin());
            let g = w.probe(rx, rz, h.height + 1.5);
            g.found && (g.height - h.height).abs() <= tolerance && classify(w, &g, rx, rz).dry()
        })
    });
    if !rim {
        return Err("the ground round it isn't level, dry ground all the way (an edge, a step, water or a slope)".into());
    }
    let feet = [x, h.height, z];
    if let Some(&(id, _, _)) = others.iter().find(|&&(_, o, or)| (o[0] - x).hypot(o[2] - z) < or + r && (o[1] - feet[1]).abs() < HERO_HEIGHT.max(size)) {
        return Err(format!("piece {id} is there"));
    }
    if body_hits(v, feet, size) {
        return Err("a wall, a solid or an object is in the way".into());
    }
    Ok(feet)
}

fn free(v: &View, edits: &Edits, p: V3, size: f32, radius: Option<f32>) -> Value {
    if size.is_nan() || size <= 0.0 {
        return error(format!("free: the size {size} isn't above 0"), "free X Y Z SIZE [RADIUS]: SIZE is how wide the thing is");
    }
    let reach = radius.unwrap_or(FREE_RADIUS.max(4.0 * size)).max(0.0);
    let step = (0.25 * size).clamp(0.25, 1.0);
    let others = occupants(edits);
    let n = (reach / step).ceil() as i32;
    let mut spots: Vec<(f32, f32, f32, f32)> = Vec::new();
    for i in -n..=n {
        for j in -n..=n {
            let (dx, dz) = (i as f32 * step, j as f32 * step);
            let d = dx.hypot(dz);
            if d <= reach + 1e-4 {
                spots.push((d, dz.atan2(dx), dx, dz));
            }
        }
    }
    // The nearest first; at one distance, by angle.
    spots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let ceiling = p[1] + 2.5f32.max(size);
    for &(d, _, dx, dz) in &spots {
        if let Ok(feet) = stands(v, &others, p[0] + dx, p[2] + dz, ceiling, size) {
            return json!({"query": "free", "asked": at(p), "size": r2(size), "at": at(feet), "distance": r2(d)});
        }
    }
    let mut e = error(
        format!("no spot within {reach:.1} of {:.2} {:.2} {:.2} has room for something {size} across on dry ground", p[0], p[1], p[2]),
        "ask with a bigger RADIUS (free X Y Z SIZE RADIUS), a smaller SIZE, or nearer open ground",
    );
    e["query"] = json!("free");
    e
}

// --- What is near -----------------------------------------------------------------------------------------------------

/// A character of the world or of its land: its name, where it stands, and its region and record (the numbers `add ID
/// character REGION RECORD` takes) when known.
#[derive(Clone, Debug, PartialEq)]
pub struct Folk {
    pub name: String,
    pub at: V3,
    pub source: Option<(u32, u32)>,
}

/// What is within `radius` of `p`, the nearest first: the level file's pieces (`edits`; `names` names the added things
/// by their ids), and where the world is one of the disc's or is built on a disc world's land, that land's doors (the
/// ones no `door ... land N` piece stands for), chests, drawn placed objects and characters (`folk`).
fn near(v: &View, edits: &Edits, folk: &[Folk], names: &dyn Fn(u32, &Thing) -> Option<String>, p: V3, radius: f32) -> Value {
    let w = v.world;
    let mut things: Vec<(f32, Value)> = Vec::new();
    let mut put = |q: V3, x: Value| {
        let d = dist(p, q);
        if d <= radius {
            let mut x = x;
            x["at"] = at(q);
            x["distance"] = r2(d);
            things.push((d, x));
        }
    };
    let mut land_doors = HashSet::new();
    let mut imported = HashSet::new();
    let mut pieces = 0;
    for (&id, piece) in &edits.pieces {
        let name = edits.names.get(&id).cloned().or_else(|| match piece {
            Piece::Added(a) => names(id, &a.thing),
            _ => None,
        });
        match piece {
            Piece::Door(d) => {
                if let le::Action::LandDoor { door } = d.to {
                    land_doors.insert(door as usize);
                }
            }
            Piece::Added(le::Added { thing: Thing::Character { region, ordinal }, .. }) => {
                imported.insert((*region, *ordinal));
            }
            _ => {}
        }
        // A piece whose place is only where the editor shows it (an event not of an area, a conversation, a quest) is
        // not in the world.
        if matches!(piece, Piece::Talk(_) | Piece::Quest(_)) || matches!(piece, Piece::Event(e) if !matches!(e.trigger, le::Trigger::Area)) {
            continue;
        }
        let q = piece.place().at;
        if dist(p, q) <= radius {
            pieces += 1;
        }
        put(q, json!({"id": id, "kind": le::piece_word(piece), "name": name, "of": "level"}));
    }
    // The disc world's own things: this world's when it is one of the disc's, its land's when one of the user's is
    // built on it (a user's flat world has none). A land brings its doors, chests and objects; not its characters.
    let land = w.land_of.is_some();
    if !super::quests::is_user_world(w.pack) {
        for (n, pl) in w.planes.iter().enumerate().filter(|(n, _)| !land_doors.contains(n)) {
            let foot = [pl.p[0] + 0.5 * pl.w * pl.d[0], pl.p[1], pl.p[2] + 0.5 * pl.w * pl.d[2]];
            put(foot, json!({"id": n, "kind": "door", "name": format!("Door {n}"), "of": "land"}));
        }
        let origin = |o: usize| v.objects.iter().find(|(i, _)| *i == o).map(|x| x.1);
        let mut in_chests = HashSet::new();
        for (g, group) in w.groups.iter().enumerate().filter(|(_, g)| matches!(g.kind, 1 | 2)) {
            let Some(o) = group.objects.first().and_then(|&o| usize::try_from(o).ok()) else { continue };
            if let Some(q) = origin(o) {
                in_chests.insert(o);
                let mut x = json!({"id": g, "kind": "chest", "name": format!("Chest {g}"), "of": "land"});
                if group.kind == 2 {
                    x["sealed"] = json!(true);
                }
                put(q, x);
            }
        }
        for &(i, q) in v.objects.iter().filter(|(i, _)| !in_chests.contains(i)) {
            put(q, json!({"id": i, "kind": "object", "of": "land"}));
        }
        for f in folk.iter().filter(|f| f.source.is_none_or(|s| !imported.contains(&s))) {
            let mut x = json!({"kind": "character", "name": f.name, "of": "land"});
            if let Some((region, record)) = f.source {
                x["id"] = json!(record);
                x["region"] = json!(region);
            }
            if land {
                // Not in this world until added: `add ID character REGION RECORD`.
                x["here"] = json!(false);
            }
            put(f.at, x);
        }
    }
    things.sort_by(|a, b| a.0.total_cmp(&b.0));
    json!({"query": "near", "at": at(p), "radius": r2(radius), "count": things.len(), "pieces": pieces, "things": things.into_iter().map(|(_, x)| x).collect::<Vec<_>>()})
}

// --- Lines ------------------------------------------------------------------------------------------------------------

/// Where a segment from `a` to `b` first enters a box (`BoxShape`: a low corner and three unit axes with signed
/// extents), as a fraction of the way; 0 when `a` is inside.
fn segment_box(a: V3, b: V3, bx: &BoxShape) -> Option<f32> {
    let d = sub(b, a);
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for k in 0..3 {
        let ax = bx.axes[k];
        let (lo, hi) = (bx.extents[k].min(0.0), bx.extents[k].max(0.0));
        let s = dot(sub(a, bx.origin), ax);
        let u = dot(d, ax);
        if u.abs() < 1e-9 {
            if s < lo || s > hi {
                return None;
            }
            continue;
        }
        let (mut ta, mut tb) = ((lo - s) / u, (hi - s) / u);
        if ta > tb {
            std::mem::swap(&mut ta, &mut tb);
        }
        t0 = t0.max(ta);
        t1 = t1.min(tb);
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

/// Where a segment first meets an upright cylinder (base, length, radius): its side or an end.
fn segment_cylinder(a: V3, b: V3, base: V3, length: f32, radius: f32) -> Option<f32> {
    let (lo, hi) = (base[1].min(base[1] + length), base[1].max(base[1] + length));
    let y = |t: f32| a[1] + t * (b[1] - a[1]);
    let inside_h = |t: f32| (lo..=hi).contains(&y(t));
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let (fx, fz) = (a[0] - base[0], a[2] - base[2]);
    let in_circle = |t: f32| (fx + t * dx).hypot(fz + t * dz) <= radius;
    let mut best: Option<f32> = None;
    let mut take = |t: f32| {
        if (0.0..=1.0).contains(&t) && best.is_none_or(|b| t < b) {
            best = Some(t);
        }
    };
    if in_circle(0.0) && inside_h(0.0) {
        take(0.0);
    }
    let (qa, qb, qc) = (dx * dx + dz * dz, 2.0 * (fx * dx + fz * dz), fx * fx + fz * fz - radius * radius);
    let disc = qb * qb - 4.0 * qa * qc;
    if qa > 1e-12 && disc >= 0.0 {
        let t = (-qb - disc.sqrt()) / (2.0 * qa);
        if inside_h(t) {
            take(t);
        }
    }
    let dy = b[1] - a[1];
    if dy.abs() > 1e-9 {
        for cap in [lo, hi] {
            let t = (cap - a[1]) / dy;
            if in_circle(t) {
                take(t);
            }
        }
    }
    best
}

/// Where a segment first meets a sphere.
fn segment_sphere(a: V3, b: V3, c: V3, radius: f32) -> Option<f32> {
    let d = sub(b, a);
    let f = sub(a, c);
    if dot(f, f) <= radius * radius {
        return Some(0.0);
    }
    let (qa, qb, qc) = (dot(d, d), 2.0 * dot(f, d), dot(f, f) - radius * radius);
    let disc = qb * qb - 4.0 * qa * qc;
    if qa < 1e-12 || disc < 0.0 {
        return None;
    }
    let t = (-qb - disc.sqrt()) / (2.0 * qa);
    (0.0..=1.0).contains(&t).then_some(t)
}

/// Where a segment crosses a frame record (a wall), by the game's own crossing test (`FrameRecord::crossed_by`: the
/// face plane crossed within the run's [-0.25, L + 0.25] and the top plane's [-0.25, H - 0.25]), the crossing on the
/// segment itself (the game's test takes 2% of the step past either end).
fn segment_wall(a: V3, b: V3, f: &FrameRecord) -> Option<f32> {
    let (d0, d1) = (plane(f.face, a), plane(f.face, b));
    if d0 == d1 || f.top[1] == 0.0 {
        return None;
    }
    let t = d0 / (d0 - d1);
    let q = lerp(a, b, t);
    let (s, u) = (plane(f.run, q), plane(f.top, q));
    ((0.0..=1.0).contains(&t) && (-0.25..=f.length + 0.25).contains(&s) && (-0.25..=f.height - 0.25).contains(&u)).then_some(t)
}

/// Whether the straight line from `a` to `b` crosses a wall of the land (its frame records: a house's, a cliff's) or of
/// a placed object, as `line` finds them (part 126: the buildings of a disc world are the ground their walls close in).
pub(crate) fn crosses_wall(w: &World, a: V3, b: V3) -> bool {
    let Some(g) = w.ground.as_ref() else { return false };
    let owner = |o: usize| w.owner_poses.get(&o).copied();
    let steps = (2.0 * dist(a, b)).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let q = lerp(a, b, i as f32 / steps as f32);
        for f in g.frames_at(q[0], q[2]) {
            if segment_wall(a, b, &f).is_some() {
                return true;
            }
        }
        for (_, f) in g.object_frames_world(q[0], q[2], &owner) {
            if segment_wall(a, b, &f).is_some() {
                return true;
            }
        }
    }
    false
}

/// The ground a line can't pass through at (x, z) under ceiling `c`, with what gave it: `World::probe` without the
/// level's water and pits (water doesn't stop a line): the land (its kind: 2 is deadly ground), else a solid's top or an
/// added model's floor (the piece's id).
fn solid_ground(w: &World, x: f32, z: f32, c: f32) -> Option<(f32, Option<u32>, Option<u32>)> {
    let land = w.probe_land(x, z, c);
    let mut best: Option<(f32, Option<u32>, Option<u32>)> = land.found.then_some((land.height, None, land.kind));
    let mut take = |h: f32, id: Option<u32>| {
        if best.is_none_or(|b| h > b.0) {
            best = Some((h, id, None));
        }
    };
    for (k, s) in w.user_solids.iter().enumerate() {
        if let Some((h, _)) = s.top(x, z, c) {
            take(h, w.user_solid_ids.get(k).copied());
        }
    }
    for s in &w.climb_solids {
        if let Some((h, _)) = s.top(x, z, c) {
            take(h, None);
        }
    }
    for (k, (pose, s)) in w.user_models.iter().enumerate() {
        if let Some(h) = s.floor.as_ref().and_then(|f| f.probe(x, z, c, pose)) {
            take(h.height, w.user_model_ids.get(k).map(|m| m.0));
        }
    }
    best
}

pub(super) fn line(v: &View, edits: &Edits, a: V3, b: V3) -> Value {
    let w = v.world;
    let length = dist(a, b);
    let mut hits: Vec<(f32, Value)> = Vec::new();
    // The ground: a quarter unit at a time, the ground within a unit (and the line's rise in a step) above the line; where
    // it was under the line and is over it now, the line went into it (found to a few thousandths by halving). Ground
    // over the line from its start (a bridge, a roof) is passed under.
    let n = (length / LINE_STEP).ceil().max(1.0) as usize;
    let reach = 1.0 + (b[1] - a[1]).abs() / n as f32;
    let over = |t: f32| -> Option<(f32, Option<u32>, Option<u32>)> {
        let q = lerp(a, b, t);
        solid_ground(w, q[0], q[2], q[1] + reach).filter(|g| g.0 > q[1] + 0.02)
    };
    let mut was = over(0.0).is_some();
    for i in 1..=n {
        let (t0, t1) = ((i - 1) as f32 / n as f32, i as f32 / n as f32);
        let now = over(t1);
        if let (Some(mut g), false) = (now, was) {
            let (mut lo, mut hi) = (t0, t1);
            for _ in 0..12 {
                let mid = 0.5 * (lo + hi);
                match over(mid) {
                    Some(h) => {
                        hi = mid;
                        g = h;
                    }
                    None => lo = mid,
                }
            }
            let what = match (g.1, g.2) {
                (Some(id), _) => json!({"what": "piece", "id": id}),
                (None, Some(2)) => json!({"what": "ground", "deadly": true}),
                (None, _) => json!({"what": "ground"}),
            };
            hits.push((hi, what));
            break;
        }
        was = now.is_some();
    }
    // The walls: the frame records of the ground grid's cells along the line (each once), and the placed objects'.
    if let Some(g) = w.ground.as_ref() {
        let owner = |o: usize| w.owner_poses.get(&o).copied();
        let mut seen = HashSet::new();
        let steps = (2.0 * length).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let q = lerp(a, b, i as f32 / steps as f32);
            for f in g.frames_at(q[0], q[2]) {
                if seen.insert((0usize, f.patch, f.entry, f.own)) {
                    if let Some(t) = segment_wall(a, b, &f) {
                        hits.push((t, json!({"what": "wall"})));
                    }
                }
            }
            for (o, f) in g.object_frames_world(q[0], q[2], &owner) {
                if seen.insert((o + 1, f.patch, f.entry, f.own)) {
                    if let Some(t) = segment_wall(a, b, &f) {
                        hits.push((t, json!({"what": "object", "id": o})));
                    }
                }
            }
        }
    }
    // The world's own push boxes; the level file's solids (by their ids), its rocks, its climbing pieces' boxes.
    for bx in &w.boxes {
        if let Some(t) = segment_box(a, b, bx) {
            hits.push((t, json!({"what": "box"})));
        }
    }
    for (k, s) in w.user_solids.iter().enumerate() {
        for bx in s.boxes() {
            if let Some(t) = segment_box(a, b, &bx) {
                hits.push((t, w.user_solid_ids.get(k).map_or_else(|| json!({"what": "solid"}), |&id| json!({"what": "piece", "id": id}))));
            }
        }
    }
    for bx in &w.user_rocks {
        if let Some(t) = segment_box(a, b, bx) {
            hits.push((t, json!({"what": "rock"})));
        }
    }
    for (&id, p) in &edits.pieces {
        if let Piece::Climb(c) = p {
            for bx in c.solid_box().map(|s| s.boxes()).unwrap_or_default() {
                if let Some(t) = segment_box(a, b, &bx) {
                    hits.push((t, json!({"what": "piece", "id": id})));
                }
            }
        }
    }
    // The upright cylinders the hero meets: breakables and the level's chests' bodies, placed objects' own, tree trunks.
    for (base, l, r, number) in w.breakable_cylinders(a, f32::MAX) {
        if let Some(t) = segment_cylinder(a, b, base, l, r) {
            hits.push((t, json!({"what": if number == u16::MAX { "chest" } else { "breakable" }})));
        }
    }
    for (base, l, r, what) in &v.cylinders {
        if let Some(t) = segment_cylinder(a, b, *base, *l, *r) {
            hits.push((t, what.clone()));
        }
    }
    for &(c, r) in &w.push_spheres {
        if let Some(t) = segment_sphere(a, b, c, r) {
            hits.push((t, json!({"what": "rock"})));
        }
    }
    // The placed objects' and added models' own boxes and spheres, in their rest frames (the move keeps the fraction).
    for (pose, what, h) in &v.posed {
        let (ra, rb) = (super::rest_point(pose, a), super::rest_point(pose, b));
        let far = |c: V3| dist(c, ra).min(dist(c, rb)) > length + 60.0;
        for vol in &h.volumes {
            let t = match vol.shape {
                neopets_data::trigger::Shape::Rectangle { origin, axes, extents } if matches!(vol.kind, 4 | 7) => {
                    let pushes = neopets_data::ground::moving_rect_pushes(vol.flags) && (vol.mask == 0 || vol.mask & w.collis_mask != 0) && extents[2] > 0.0;
                    (pushes && !far(origin)).then(|| segment_box(ra, rb, &BoxShape { origin, axes, extents })).flatten()
                }
                neopets_data::trigger::Shape::Sphere { centre, radius } if vol.kind == 1 && contact::sphere_pushes(vol.flags) && !far(centre) => segment_sphere(ra, rb, centre, radius),
                _ => None,
            };
            if let Some(t) = t {
                hits.push((t, what.clone()));
            }
        }
    }
    // The level's pieces that take room (`occupants`), as upright cylinders as tall as the hero; not one the line starts
    // or ends in (a line from a character to something).
    for (id, o, r) in occupants(edits) {
        let inside = |p: V3| (p[0] - o[0]).hypot(p[2] - o[2]) <= r && (o[1]..=o[1] + HERO_HEIGHT).contains(&p[1]);
        if inside(a) || inside(b) {
            continue;
        }
        if let Some(t) = segment_cylinder(a, b, o, HERO_HEIGHT, r) {
            hits.push((t, json!({"what": "piece", "id": id})));
        }
    }
    let mut out = json!({"query": "line", "from": at(a), "to": at(b), "length": r2(length)});
    match hits.into_iter().min_by(|x, y| x.0.total_cmp(&y.0)) {
        None => out["clear"] = json!(true),
        Some((t, mut hit)) => {
            if let Some(id) = hit.get("id").and_then(Value::as_u64).filter(|_| hit["what"] == "piece") {
                hit["kind"] = json!(edits.pieces.get(&(id as u32)).map(le::piece_word));
            }
            hit["at"] = at(lerp(a, b, t));
            hit["distance"] = r2(t * length);
            out["clear"] = json!(false);
            out["hit"] = hit;
        }
    }
    out
}

// --- Asking -----------------------------------------------------------------------------------------------------------

/// A query answered against a game (`view`), the level file's pieces (`edits`), the characters of the world or its land
/// (`folk`) and a namer of the added things (by id).
pub fn answer_with(v: &View, edits: &Edits, folk: &[Folk], names: &dyn Fn(u32, &Thing) -> Option<String>, q: &Query) -> Value {
    match *q {
        Query::Height { x, z } => height(v.world, x, z),
        Query::Walk { from, to } => walk(v, from, to),
        Query::Free { at, size, radius } => free(v, edits, at, size, radius),
        Query::Near { at, radius } => near(v, edits, folk, names, at, radius),
        Query::Line { from, to } => line(v, edits, from, to),
    }
}

/// A play session's `query ...` (a level script's command): the world the hero is in as it is now, its file's pieces,
/// and the characters standing in it that the file didn't add.
pub fn answer_live(play: &Play, q: &Value) -> Value {
    let query = match parse(q) {
        Ok(q) => q,
        Err(e) => return e,
    };
    let edits = crate::level_editor::stored(play.edit_pack());
    let folk: Vec<Folk> = play.characters_here().into_iter().filter(|c| !c.2).map(|(name, at, _)| Folk { name: name.trim().to_string(), at, source: None }).collect();
    let pack = play.world.pack;
    let names = |id: u32, t: &Thing| -> Option<String> {
        let (Thing::Character { .. }, Some(AddedState::Here(_, h, _))) = (t, play.added_here.get(&(pack, id))) else { return None };
        play.characters.iter().find(|c| c.id == *h).map(|c| c.name.trim().to_string()).filter(|n| !n.is_empty())
    };
    answer_with(&View::of(play), &edits, &folk, &names, &query)
}

/// A world loaded once, without a window, to answer queries about (`load`).
pub struct Scene {
    pub play: Play,
    pub edits: Edits,
    archive: crate::Archive,
    /// The characters of the world or its land (read when first asked: `near`).
    folk: Option<Vec<Folk>>,
    /// Character regions' records, by region (read when first asked).
    regions: BTreeMap<u32, Vec<neopets_data::region::Placement>>,
}

/// World `world` loaded as the game loads it, without a window: a disc world as a warp loads it (its Init run with a new
/// game's flags); one of the user's flat worlds entered from the game's first world as a door enters it; one of the
/// user's worlds built on a disc world's land on that land (`Play::load_land`, `enter_land`). Then what the game's
/// frames would do before the hero moves: the added models' solid parts read from the disc
/// (`added_view::read_added_solids`) and set (`user_models_step`), the placed objects posed, the plants built and a flat
/// world's walking meshes made. Not done: the level's own chests' and breakables' bodies (the game's windowed systems
/// read them; the queries take those pieces by their footprints), the characters' regions streamed in (`near` reads their
/// records itself).
pub fn load(world: u32) -> Result<Scene, Value> {
    let fail = |e: String| {
        error(
            format!("world {world} couldn't be loaded: {e}"),
            "check the ISO's path in private/iso-path.txt and the world's number (a disc world's, or one of your worlds 91000 and up)",
        )
    };
    let root = std::env::current_dir().map_err(|e| fail(e.to_string()))?;
    let iso = neopets_data::iso_path(&root, None).map_err(fail)?;
    let mut disc = neopets_data::Disc::open(&iso).map_err(fail)?;
    disc.verify_neopets().map_err(fail)?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc).map_err(fail)?;
    let mut archive = crate::Archive { disc, index };
    let user = super::quests::is_user_world(world);
    if user && !crate::level_editor::has_level(world) {
        return Err(error(
            format!("world {world} has no level file ({})", crate::level_editor::path(world).display()),
            "make it first (--level-new or --level-import), or set NEOPETS_LEVELS_DIR to the folder it is in",
        ));
    }
    let edits = crate::level_editor::stored(world);
    let crate::Archive { disc, index } = &mut archive;
    let mut play = match edits.level.as_ref().and_then(|l| l.base).filter(|_| user) {
        Some(base) => {
            let mut p = Play::load_land(disc, index, base, crate::PLAY_OUTFIT, &[], world).map_err(fail)?;
            p.enter_land(world, None, None);
            p
        }
        None if user => {
            let mut p = Play::load(disc, index, crate::PLAY_PACK, crate::PLAY_OUTFIT).map_err(fail)?;
            p.enter_user_world(world, None);
            p
        }
        None => Play::load(disc, index, world, crate::PLAY_OUTFIT).map_err(fail)?,
    };
    let mut store = crate::added_view::AddedModels::default();
    crate::added_view::read_added_solids(&mut archive, &mut play, &mut store);
    play.user_models_step();
    play.refresh_owner_poses();
    play.foliage_build();
    play.user_nav_step(Some(std::time::Duration::from_secs(60)));
    Ok(Scene { play, edits, archive, folk: None, regions: BTreeMap::new() })
}

impl Scene {
    /// The world as `edits` has it now (part 83's layouts, step after step): its pieces set again, the added things'
    /// solid parts read from the disc and set, the placed objects posed and the plants built, as `load` does.
    pub fn set_edits(&mut self, edits: Edits) {
        self.play.world.apply_edits(&edits);
        let mut store = crate::added_view::AddedModels::default();
        crate::added_view::read_added_solids(&mut self.archive, &mut self.play, &mut store);
        self.play.user_models_step();
        self.play.refresh_owner_poses();
        self.play.foliage_build();
        self.edits = edits;
    }

    /// One query (words, an array or an object: `parse`) answered as a JSON object, or `{"error", "fix"}`.
    pub fn answer(&mut self, q: &Value) -> Value {
        let query = match parse(q) {
            Ok(q) => q,
            Err(e) => return e,
        };
        if matches!(query, Query::Near { .. }) {
            self.read_folk();
            let wanted: Vec<u32> = self.edits.pieces.values().filter_map(|p| if let Piece::Added(le::Added { thing: Thing::Character { region, .. }, .. }) = p { Some(*region) } else { None }).collect();
            for region in wanted {
                if !self.regions.contains_key(&region) {
                    let list = region_placements(&mut self.archive, region).unwrap_or_default();
                    self.regions.insert(region, list);
                }
            }
        }
        let regions = &self.regions;
        let names = |_: u32, t: &Thing| -> Option<String> {
            let Thing::Character { region, ordinal } = *t else { return None };
            regions.get(&region)?.iter().find(|p| p.ordinal == ordinal as usize).map(|p| p.name.trim().to_string()).filter(|n| !n.is_empty())
        };
        answer_with(&View::of(&self.play), &self.edits, self.folk.as_deref().unwrap_or(&[]), &names, &query)
    }

    /// The characters the world's own script puts there as it starts (a new game's flags): the records with a place in
    /// the regions its load asks for. For one of the user's worlds on a land, the land loaded again as the game loads it
    /// (a land world brings none of its own); a flat world has none.
    fn read_folk(&mut self) {
        if self.folk.is_some() {
            return;
        }
        let pack = self.play.world.pack;
        let mut folk = Vec::new();
        if !super::quests::is_user_world(pack) {
            let wanted: Vec<(u32, u8, u32)> = if self.play.world.land_of.is_some() {
                let crate::Archive { disc, index } = &mut self.archive;
                Play::load(disc, index, pack, crate::PLAY_OUTFIT).map(|p| p.region_wanted.clone()).unwrap_or_default()
            } else {
                self.play.region_wanted.clone()
            };
            let mut done = HashSet::new();
            for (p, _, region) in wanted {
                if p != pack || !done.insert(region) {
                    continue;
                }
                for pl in region_placements(&mut self.archive, region).unwrap_or_default() {
                    if pl.summon || pl.position == [0.0; 3] {
                        continue;
                    }
                    folk.push(Folk { name: pl.name.trim().to_string(), at: pl.position, source: Some((region, pl.ordinal as u32)) });
                }
            }
        }
        self.folk = Some(folk);
    }
}

/// A region's character records (a world pack's own: its embedded type-32 region), as the game's region load reads
/// them (main.rs `load_region`).
pub(crate) fn region_placements(archive: &mut crate::Archive, region: u32) -> Result<Vec<neopets_data::region::Placement>, String> {
    let file = archive.index.read(&mut archive.disc, region)?;
    let chain = neopets_data::resource::walk_chunks(&file, None)?;
    let first_is_world = chain.chunks.first().is_some_and(|f| f.kind == 31);
    let (bytes, chunks) = match chain.chunks.iter().find(|c| c.kind == neopets_data::region::EMBEDDED) {
        Some(c) if first_is_world => {
            let payload = file[c.payload.clone()].to_vec();
            let nested = neopets_data::resource::walk_chunks(&payload, None)?;
            (payload, nested.chunks)
        }
        _ if first_is_world => return Ok(Vec::new()),
        _ => (file, chain.chunks),
    };
    Ok(neopets_data::region::Region::of(&bytes, &chunks).records.placements)
}

/// An answer in a line for people (`--level-query` without `--json`).
pub fn said(v: &Value) -> String {
    let n = |v: &Value| v.as_f64().map_or("?".to_string(), |x| format!("{x}"));
    let p = |v: &Value| v.as_array().map_or("?".to_string(), |a| a.iter().map(n).collect::<Vec<_>>().join(" "));
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        return format!("error: {e} (fix: {})", v.get("fix").and_then(Value::as_str).unwrap_or(""));
    }
    match v.get("query").and_then(Value::as_str).unwrap_or("") {
        "height" => {
            let floors = v["floors"].as_array().cloned().unwrap_or_default();
            if floors.is_empty() {
                return format!("height at {} {}: nothing there", n(&v["x"]), n(&v["z"]));
            }
            let one = |f: &Value| {
                let water = f.get("water").map_or(String::new(), |w| format!(" ({} water, surface {})", w.as_str().unwrap_or(""), n(&f["surface"])));
                let hurts = if f.get("hurts").is_some() { ", hurts" } else { "" };
                let steep = if f["steep"] == json!(true) { " (too steep to walk up)" } else { "" };
                format!("{} at {}{water}{hurts}, slope {}{steep}", f["is"].as_str().unwrap_or(""), n(&f["y"]), n(&f["slope"]))
            };
            let below: Vec<String> = floors[1..].iter().map(one).collect();
            let under = if below.is_empty() { String::new() } else { format!("; under it: {}", below.join("; ")) };
            format!("height at {} {}: {}{under}", n(&v["x"]), n(&v["z"]), one(&floors[0]))
        }
        "walk" => {
            let walkers = match v.get("walkers") {
                Some(w) if w.get("joined") == Some(&json!(true)) => format!("; walking mesh {} joins them, about {} long", n(&w["mesh"]), n(&w["length"])),
                Some(w) if w.get("mesh").is_some() => format!("; walking mesh {} doesn't reach the end", n(&w["mesh"])),
                _ => "; no walking mesh holds the start".to_string(),
            };
            if v["reachable"] == json!(true) {
                let route: Vec<String> = v["route"].as_array().map(|r| r.iter().map(|q| format!("({})", p(q))).collect()).unwrap_or_default();
                let tight = if v.get("tight").is_some() { ", a tight way" } else { "" };
                format!("walk from {} to {}: {} walking (straight {}){tight} by {}{walkers}", p(&v["from"]), p(&v["to"]), n(&v["distance"]), n(&v["straight"]), route.join(" "))
            } else {
                format!("walk from {} to {}: no way ({}){walkers}", p(&v["from"]), p(&v["to"]), v["why"].as_str().unwrap_or(""))
            }
        }
        "free" => format!("free spot for something {} across near {}: at {}, {} from it", n(&v["size"]), p(&v["asked"]), p(&v["at"]), n(&v["distance"])),
        "near" => {
            let things: Vec<String> = v["things"]
                .as_array()
                .map(|t| {
                    t.iter()
                        .map(|x| {
                            let name = x.get("name").and_then(Value::as_str).map_or(String::new(), |s| format!(" \"{s}\""));
                            let id = x.get("id").map_or(String::new(), |i| format!(" {}", n(i)));
                            let of = if x.get("of") == Some(&json!("land")) { " (the land's)" } else { "" };
                            format!("\n  {}{id}{name}{of} at {}, {} away", x["kind"].as_str().unwrap_or(""), p(&x["at"]), n(&x["distance"]))
                        })
                        .collect()
                })
                .unwrap_or_default();
            format!("near {} within {}: {} things, {} of them the level's pieces{}", p(&v["at"]), n(&v["radius"]), n(&v["count"]), n(&v["pieces"]), things.concat())
        }
        "line" => {
            if v["clear"] == json!(true) {
                format!("line from {} to {}: clear ({} long)", p(&v["from"]), p(&v["to"]), n(&v["length"]))
            } else {
                let h = &v["hit"];
                let id = h.get("id").map_or(String::new(), |i| format!(" {}", n(i)));
                let kind = h.get("kind").and_then(Value::as_str).map_or(String::new(), |k| format!(" ({k})"));
                format!("line from {} to {}: blocked by {}{id}{kind} at {}, {} along", p(&v["from"]), p(&v["to"]), h["what"].as_str().unwrap_or(""), p(&h["at"]), n(&h["distance"]))
            }
        }
        _ => v.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Value {
        Value::String(v.to_string())
    }

    fn f(v: &Value) -> f32 {
        v.as_f64().unwrap_or(f64::NAN) as f32
    }

    #[test]
    fn queries_are_read_from_words_arrays_and_objects() {
        assert_eq!(parse(&s("height 10 -20")), Ok(Query::Height { x: 10.0, z: -20.0 }));
        assert_eq!(parse(&s("height 10 5 -20")), Ok(Query::Height { x: 10.0, z: -20.0 }));
        assert_eq!(parse(&json!(["walk", 1, 2, 3, "4", 5, 6])), Ok(Query::Walk { from: [1.0, 2.0, 3.0], to: [4.0, 5.0, 6.0] }));
        assert_eq!(parse(&s("free 1 2 3 4")), Ok(Query::Free { at: [1.0, 2.0, 3.0], size: 4.0, radius: None }));
        assert_eq!(parse(&s("free 1 2 3 4 9")), Ok(Query::Free { at: [1.0, 2.0, 3.0], size: 4.0, radius: Some(9.0) }));
        assert_eq!(parse(&json!({"query": "near", "at": [1, 2, 3], "radius": 7})), Ok(Query::Near { at: [1.0, 2.0, 3.0], radius: 7.0 }));
        assert_eq!(parse(&json!({"query": "line", "from": [0, 1, 0], "to": [5, 1, 0]})), Ok(Query::Line { from: [0.0, 1.0, 0.0], to: [5.0, 1.0, 0.0] }));
        assert_eq!(parse(&json!({"query": "height", "x": 3, "z": 4})), Ok(Query::Height { x: 3.0, z: 4.0 }));
        for bad in [s("height 1"), s("fly 1 2"), s("walk 1 2 3 x 5 6"), s(""), json!({"query": "free", "at": [1, 2]}), json!(7)] {
            let e = parse(&bad).expect_err("not a query");
            assert!(e["error"].is_string() && e["fix"].is_string(), "{e}");
        }
    }

    #[test]
    fn segments_meet_boxes_cylinders_and_spheres_where_they_go_in() {
        let bx = BoxShape { origin: [4.0, 0.0, -1.0], axes: [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], extents: [2.0, 2.0, 2.0] };
        let t = segment_box([0.0, 1.0, 0.0], [10.0, 1.0, 0.0], &bx).unwrap();
        assert!((t - 0.4).abs() < 1e-5, "{t}");
        assert_eq!(segment_box([0.0, 3.0, 0.0], [10.0, 3.0, 0.0], &bx), None);
        assert_eq!(segment_box([5.0, 1.0, 0.0], [10.0, 1.0, 0.0], &bx), Some(0.0));
        let t = segment_cylinder([0.0, 1.0, 0.0], [10.0, 1.0, 0.0], [5.0, 0.0, 0.0], 3.0, 1.0).unwrap();
        assert!((t - 0.4).abs() < 1e-5, "{t}");
        assert_eq!(segment_cylinder([0.0, 4.0, 0.0], [10.0, 4.0, 0.0], [5.0, 0.0, 0.0], 3.0, 1.0), None);
        // Down onto its top.
        let t = segment_cylinder([5.0, 10.0, 0.0], [5.0, 0.0, 0.0], [5.0, 0.0, 0.0], 3.0, 1.0).unwrap();
        assert!((t - 0.7).abs() < 1e-5, "{t}");
        let t = segment_sphere([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [5.0, 0.0, 0.0], 1.0).unwrap();
        assert!((t - 0.4).abs() < 1e-5, "{t}");
    }

    #[test]
    fn a_wall_stops_a_line_on_it_and_a_body_on_either_side() {
        // A wall in the plane x = 10, along z from -5 to 5, from y 0 up to 4.
        let f = FrameRecord { kind: 0, gate: 0, start: [10.0, 4.0, -5.0], face: [1.0, 0.0, 0.0, -10.0], run: [0.0, 0.0, 1.0, 5.0], top: [0.0, 1.0, 0.0, 0.0], length: 10.0, height: 4.0, surface: 0, patch: 0, entry: 0, own: 0, next: 0, prev: 0 };
        let t = segment_wall([0.0, 2.0, 0.0], [20.0, 2.0, 0.0], &f).unwrap();
        assert!((t - 0.5).abs() < 1e-6, "{t}");
        assert_eq!(segment_wall([0.0, 5.0, 0.0], [20.0, 5.0, 0.0], &f), None, "over it");
        assert_eq!(segment_wall([0.0, 2.0, 8.0], [20.0, 2.0, 8.0], &f), None, "past its end");
        assert_eq!(segment_wall([0.0, 2.0, 0.0], [9.9, 2.0, 0.0], &f), None, "short of it");
        assert_eq!(segment_wall([10.1, 2.0, 0.0], [20.0, 2.0, 0.0], &f), None, "from just behind it");
        assert!(wall_touches(&f, [9.5, 0.0, 0.0], 1.0, 3.5));
        assert!(wall_touches(&f, [10.5, 0.0, 0.0], 1.0, 3.5), "from behind too");
        assert!(!wall_touches(&f, [8.5, 0.0, 0.0], 1.0, 3.5));
        assert!(!wall_touches(&f, [9.5, 0.0, 7.0], 1.0, 3.5), "past its end");
        assert!(!wall_touches(&f, [9.5, 4.5, 0.0], 1.0, 3.5), "on top of it");
    }

    /// A synthetic world of the user's (this build's flat test stage, no disc): a flat floor at 0, a solid box 4 on each
    /// side at x 20, a round hill at x -40, a sheet of deep water at z 40 and one of wading water at z -40, and a
    /// character.
    fn world() -> (World, Edits) {
        let text = "neo-rs level 1
name \"Test\"
start at 0 0 0
solid 1 box at 20 0 0 size 4 4 4
hill 2 round at -40 0 0 size 20 6 20
water 3 deep at 0 1 40 size 10 2 10
water 4 wade at 0 0.5 -40 size 10 1 10
add 5 character 1026 3 at 6 0 6
event 6 enter at 5 0 5 do text \"Hello\"
event 7 box at 5 0 -5 size 2 2 2 do text \"Hi\"
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let mut w = World::test_stage(91000);
        w.apply_edits(&edits);
        (w, edits)
    }

    #[test]
    fn the_ground_is_floor_hill_solid_or_water() {
        let (w, _) = world();
        let fl = floors(&w, 0.0, 0.0);
        assert_eq!(fl.len(), 1, "{fl:?}");
        assert!(fl[0].dry() && fl[0].y.abs() < 1e-4, "{fl:?}");
        // The box: its top, then the floor under it.
        let fl = floors(&w, 20.0, 0.0);
        assert_eq!(fl.len(), 2, "{fl:?}");
        assert!((fl[0].y - 4.0).abs() < 1e-3 && fl[0].is == "floor", "{fl:?}");
        assert!(fl[1].y.abs() < 1e-3, "{fl:?}");
        // The hill: higher in its middle than near its edge.
        let mid = floors(&w, -40.0, 0.0)[0];
        let edge = floors(&w, -48.0, 0.0)[0];
        assert!(mid.y > 5.0 && edge.y < mid.y && edge.y > 0.0, "{mid:?} {edge:?}");
        // The deep water: deep water at its surface, the floor under it.
        let fl = floors(&w, 0.0, 40.0);
        assert_eq!(fl[0].is, "water", "{fl:?}");
        assert_eq!(fl[0].water.map(|x| x.0), Some("deep"));
        assert!((fl[0].y - 1.0).abs() < 1e-3, "{fl:?}");
        assert!(fl.get(1).is_some_and(|g| g.y.abs() < 1e-3), "{fl:?}");
        // The wading water: the floor, with wading water over it.
        let fl = floors(&w, 0.0, -40.0);
        assert_eq!(fl[0].is, "water", "{fl:?}");
        assert_eq!(fl[0].water.map(|x| x.0), Some("wading"));
        let v = height(&w, 0.0, 40.0);
        assert_eq!(v["is"], "water");
        assert_eq!(v["water"], "deep");
        assert_eq!(v["at"], json!([0.0, 1.0, 40.0]));
        // A flat stage has floor everywhere.
        assert_eq!(height(&w, 500.0, 500.0)["is"], "floor");
    }

    #[test]
    fn a_line_through_the_box_is_blocked_and_one_over_it_is_clear() {
        let (w, edits) = world();
        let v = View::bare(&w);
        let l = line(&v, &edits, [10.0, 1.5, 0.0], [30.0, 1.5, 0.0]);
        assert_eq!(l["clear"], false, "{l}");
        assert_eq!(l["hit"]["what"], "piece", "{l}");
        assert_eq!(l["hit"]["id"], 1, "{l}");
        assert_eq!(l["hit"]["kind"], "box", "{l}");
        assert_eq!(l["hit"]["at"], json!([18.0, 1.5, 0.0]), "{l}");
        assert_eq!(l["hit"]["distance"], json!(8.0), "{l}");
        let l = line(&v, &edits, [10.0, 6.0, 0.0], [30.0, 6.0, 0.0]);
        assert_eq!(l["clear"], true, "{l}");
        // Into the hill's side.
        let l = line(&v, &edits, [-20.0, 1.0, 0.0], [-40.0, 1.0, 0.0]);
        assert_eq!(l["clear"], false, "{l}");
        assert_eq!(l["hit"]["what"], "ground", "{l}");
        let x = f(&l["hit"]["at"][0]);
        assert!(x < -30.0 && x > -40.0, "{l}");
        // Over the water: water doesn't stop a line (up to the stage's own wall at z 50, which does).
        let l = line(&v, &edits, [0.0, 1.5, 30.0], [0.0, 1.5, 48.0]);
        assert_eq!(l["clear"], true, "{l}");
        let l = line(&v, &edits, [0.0, 1.5, 30.0], [0.0, 1.5, 60.0]);
        assert_eq!(l["hit"]["what"], "box", "{l}");
        assert_eq!(l["hit"]["distance"], json!(20.0), "{l}");
        // Through the character: blocked by it; from it: not.
        let l = line(&v, &edits, [0.0, 1.0, 6.0], [12.0, 1.0, 6.0]);
        assert_eq!(l["hit"]["id"], 5, "{l}");
        let l = line(&v, &edits, [6.0, 1.0, 6.0], [12.0, 1.0, 6.0]);
        assert_eq!(l["clear"], true, "{l}");
    }

    #[test]
    fn the_walk_goes_round_the_box_and_not_into_the_water() {
        let (w, _) = world();
        let v = View::bare(&w);
        let r = walk(&v, [12.0, 0.0, 0.0], [28.0, 0.0, 0.0]);
        assert_eq!(r["reachable"], true, "{r}");
        assert!(r.get("tight").is_none(), "{r}");
        assert!(f(&r["distance"]) > 16.5, "{r}");
        let route = r["route"].as_array().unwrap();
        for q in route {
            assert!(f(&q[1]).abs() < 1e-3, "on the floor: {r}");
        }
        // No leg of the route passes through the box (sampled along each).
        for leg in route.windows(2) {
            let (a, b) = ([f(&leg[0][0]), f(&leg[0][2])], [f(&leg[1][0]), f(&leg[1][2])]);
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                let (x, z) = (a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]));
                assert!(!((18.0..=22.0).contains(&x) && (-2.0..=2.0).contains(&z)), "through the box: {r}");
            }
        }
        // Into the deep water: no way.
        let r = walk(&v, [0.0, 0.0, 25.0], [0.0, 0.0, 40.0]);
        assert_eq!(r["reachable"], false, "{r}");
        // Past the deep water to its far side: round it.
        let r = walk(&v, [0.0, 0.0, 30.0], [0.0, 0.0, 50.0]);
        assert_eq!(r["reachable"], true, "{r}");
        assert!(f(&r["distance"]) > 20.5, "{r}");
        for q in r["route"].as_array().unwrap() {
            assert!(floors(&w, f(&q[0]), f(&q[2]))[0].walkable(), "into the water: {r}");
        }
    }

    #[test]
    fn a_free_spot_is_clear_of_the_box_the_character_and_the_water() {
        let (w, edits) = world();
        let v = View::bare(&w);
        // Asked inside the box: the nearest spot outside it, half the size and more off its side.
        let r = free(&v, &edits, [20.0, 0.0, 0.0], 2.0, None);
        let (x, z) = (f(&r["at"][0]), f(&r["at"][2]));
        assert!(!((17.0 - 1e-3..=23.0 + 1e-3).contains(&x) && (-3.0 + 1e-3..=3.0 - 1e-3).contains(&z)), "{r}");
        assert!(f(&r["at"][1]).abs() < 1e-3, "on the floor: {r}");
        // Asked on the character: off it.
        let r = free(&v, &edits, [6.0, 0.0, 6.0], 1.0, None);
        assert!((f(&r["at"][0]) - 6.0).hypot(f(&r["at"][2]) - 6.0) >= 1.7 - 1e-3, "{r}");
        // In the deep water's middle: out past its edge.
        let r = free(&v, &edits, [0.0, 0.0, 40.0], 1.0, None);
        let (x, z) = (f(&r["at"][0]), f(&r["at"][2]));
        assert!(!((-5.5..=5.5).contains(&x) && (34.5..=45.5).contains(&z)), "{r}");
        // Nothing within a small radius in the water: an error with its fix.
        let r = free(&v, &edits, [0.0, 0.0, 40.0], 1.0, Some(2.0));
        assert!(r["error"].is_string() && r["fix"].is_string(), "{r}");
    }

    #[test]
    fn near_lists_the_pieces_nearest_first() {
        let (w, edits) = world();
        let v = View::bare(&w);
        let r = near(&v, &edits, &[], &|_, _| None, [5.0, 0.0, 5.0], 20.0);
        let ids: Vec<i64> = r["things"].as_array().unwrap().iter().map(|t| t["id"].as_i64().unwrap()).collect();
        // The enter event (its place only the editor's) isn't listed; the area event is.
        assert_eq!(ids, vec![5, 7, 1], "{r}");
        assert_eq!(r["pieces"], 3);
        assert_eq!(r["things"][0]["kind"], "character");
        assert_eq!(r["things"][0]["of"], "level");
        assert_eq!(r["things"][2]["distance"], json!(15.81), "{r}");
    }
}
