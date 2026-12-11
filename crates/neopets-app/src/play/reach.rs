//! Where the hero can go (docs/EDITOR-ROADMAP.md part 74; this build's own tool for AIs, not the game's): a map of the
//! places the hero can get to in a world from where he comes into it, the pieces he has to get to but can't, and the
//! places he gets into but can't get back out of.
//!
//! The map is a lattice of places `STEP` apart on the ground, keyed by height too (so floors one over another are
//! apart), flooded from the world's ways in (its start, the points other worlds' doors and `go`s lead to) by what the
//! hero does:
//!
//! - walking: part 68's walk (query.rs, the route search's own rules): ground the game's probe finds no more than 1.5
//!   above his feet (its ceiling 2.5 over them, SPEC-0018), not deadly and not deep water, no wall crossed 1.5 above
//!   the ground, his body clear of the solids, the placed objects and the added models; any drop off an edge;
//! - jumping: the running jump as the game's hero flies it (`hero::running_jump_arc`, SPEC-0033 Behavior 50: 3.2 high,
//!   14 forward to land at the height he left), and every shorter one drawn in, tried where a walk stops or drops (a
//!   wall, a step too high, water, a gap): landing on ground under its flight with nothing in its way;
//! - climbing (part 46's rules, the guide's): the world's ladders and climbing walls (its type-10 records: the disc's
//!   and the level's pieces'), climbing ceilings, grab lines, the level's ledges, and with the Rope Gun the anchors;
//! - riding: a mover's slide carrying a solid, from its start to its end (and back, unless it goes `once`);
//! - doors and `go`/`exit` actions to a point of the same world: from where he sets them off to the point.
//!
//! Then each piece he has to get to (an item, a character he talks to or defeats, a chest, a dig site, a door, an
//! event's area he walks into, a boss, a breakable or a spawner the story waits on) is looked for among the places, and
//! the places he gets into but can't get back out of (nothing leads from them to the biggest part he can go round
//! freely, or out of the world) are found as traps. This build's own, as no spec gives it (R-0362): how near a piece
//! he must be, that his hands reach his height over his feet, that any drop is safe, how a ledge, ladder or mover is
//! taken, and that the jump's distance holds onto higher and lower ground.

use super::query::{self, classify, View};
use super::World;
use neopets_data::ground::OwnerPose;
use neopets_sim::contact::{self, BoxShape};
use neopets_sim::level_edit::{self as le, Action, ClimbKind, Edits, GameKind, MoverCycle, MoverMotion, Piece, Place, Reward, TalkWho, Thing, Trigger};
use neopets_sim::motion::HERO_HEIGHT;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

type V3 = [f32; 3];

/// The lattice's step: the places looked at are this far apart.
pub const STEP: f32 = 2.0;
/// The height bands places are kept apart by.
const BAND: f32 = 2.0;
/// The most a walk steps up (the route search's).
const STEP_UP: f32 = 1.5;
/// The ground probe's ceiling over the feet (SPEC-0018's ground step).
const CEILING: f32 = neopets_sim::motion::PROBE_CEILING;
/// The height above the ground a wall is met at (the route search's).
const WALL_AT: f32 = 1.5;
/// The most places the map holds (more: it stops and says so).
pub const NODES_MOST: usize = 400_000;
/// How far the map goes past the level's pieces and its ways in (a world's floor can go on for hundreds of units).
pub const MARGIN: f32 = 120.0;
/// How far under its take-off a jump's flight is followed.
const JUMP_LOWEST: f32 = 40.0;
/// The deepest landing a jump is looked for under its take-off (deeper, he walks off the edge).
const JUMP_DOWN: f32 = 12.0;
/// How far a jump is looked along at most.
const JUMP_FAR: f32 = 22.0;
/// How high over his feet the hero's hands take hold of a ledge, a line or an item: his height (this build's own,
/// R-0362).
const HANDS: f32 = HERO_HEIGHT;
/// The hero's body radius against the added models' and placed objects' solid parts.
const BODY: f32 = contact::HERO_RADIUS;
/// How far a lattice place may be from where he would stand.
const SLACK: f32 = STEP * 0.75;
/// How far across from a piece too high to reach the ground under it is looked for (a solid under it keeps him a body
/// and a step off its middle).
const UNDER_ACROSS: f32 = 8.0;
/// The fewest places a trap has to be reported, and the most traps reported.
const TRAP_LEAST: usize = 4;
const TRAPS_MOST: usize = 20;
/// A ladder is taken from the ground up to this far under its top (the guide's 4.75: the grab test's H + 1.25).
const LADDER_UNDER_TOP: f32 = HERO_HEIGHT + 1.25;
/// A climbing ceiling is hung from when it is this far or less above the ground under it (the guide's).
const CEILING_HANG: f32 = 4.5;
/// The Rope Gun (its item) and how far an anchor is fired at (SPEC-0033 State 27).
const ROPE_GUN: u32 = 36;
const ROPE_RANGE: f32 = 110.0;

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

fn flat(a: V3, b: V3) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn r2(v: f32) -> f64 {
    ((v as f64) * 100.0).round() / 100.0
}

fn at(p: V3) -> Value {
    json!([r2(p[0]), r2(p[1]), r2(p[2])])
}

/// A number as the sentences write it.
fn num(v: f32) -> String {
    let r = (v * 100.0).round() / 100.0;
    if (r - r.round()).abs() < 1e-4 { format!("{}", r.round() as i64) } else { format!("{r}") }
}

fn words(p: V3) -> String {
    format!("{} {} {}", num(p[0]), num(p[1]), num(p[2]))
}

// --- The jump -------------------------------------------------------------------------------------------------------

/// The hero's running jump as this build's hero flies it (`neopets_sim::hero::running_jump_arc`, SPEC-0033 Behavior 50):
/// how high it is at each distance forward. A shorter jump (less run or less stick) is the same flight drawn in
/// (this build's own reading of the air steering: the spec's 2.85 with the stick centred, 14.0 held forward).
#[derive(Clone, Debug)]
pub struct Jump {
    arc: Vec<[f32; 2]>,
    top: usize,
    /// Its highest point over the take-off, and how far forward it comes down to the take-off's height.
    pub height: f32,
    pub distance: f32,
}

impl Default for Jump {
    fn default() -> Self {
        Jump::new()
    }
}

impl Jump {
    pub fn new() -> Jump {
        let mut arc = neopets_sim::hero::running_jump_arc(JUMP_LOWEST);
        for k in 1..arc.len() {
            if arc[k][0] < arc[k - 1][0] {
                arc[k][0] = arc[k - 1][0];
            }
        }
        let top = (0..arc.len()).max_by(|&a, &b| arc[a][1].total_cmp(&arc[b][1])).unwrap_or(0);
        let height = arc.get(top).map_or(0.0, |p| p[1]);
        let mut j = Jump { arc, top, height, distance: 0.0 };
        j.distance = j.down_to(0.0).unwrap_or(0.0);
        j
    }

    /// How high the flight is `u` forward (None past its end).
    fn at(&self, u: f32) -> Option<f32> {
        let a = &self.arc;
        if u <= 0.0 {
            return Some(0.0);
        }
        let i = a.partition_point(|p| p[0] < u);
        if i >= a.len() {
            return None;
        }
        if i == 0 {
            return Some(a[0][1]);
        }
        let (p, q) = (a[i - 1], a[i]);
        let t = if q[0] - p[0] > 1e-6 { (u - p[0]) / (q[0] - p[0]) } else { 1.0 };
        Some(p[1] + t * (q[1] - p[1]))
    }

    /// The highest any jump is `s` forward (the whole flight's top up to where it is reached, then its way down).
    fn envelope(&self, s: f32) -> Option<f32> {
        if s <= self.arc[self.top][0] { Some(self.height) } else { self.at(s) }
    }

    /// How far forward the flight comes down through height `h` (None: above its top or below its end).
    fn down_to(&self, h: f32) -> Option<f32> {
        if h > self.height + 1e-4 {
            return None;
        }
        let a = &self.arc;
        for k in self.top..a.len().saturating_sub(1) {
            let (p, q) = (a[k], a[k + 1]);
            if p[1] >= h && q[1] < h {
                let t = (p[1] - h) / (p[1] - q[1]).max(1e-6);
                return Some(p[0] + t * (q[0] - p[0]));
            }
        }
        None
    }
}

// --- What stops him that the route search doesn't keep --------------------------------------------------------------

/// The added models' and placed objects' pushing boxes and spheres (their type-11 volumes, as `Play::header_solids`
/// reads them, all of them), by the cells of the ground they stand over.
struct Shapes {
    posed: Vec<(OwnerPose, Vec<BoxShape>, Vec<(V3, f32)>)>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

const SHAPE_CELL: f32 = 8.0;

fn shape_cell(x: f32, z: f32) -> (i32, i32) {
    ((x / SHAPE_CELL).floor() as i32, (z / SHAPE_CELL).floor() as i32)
}

impl Shapes {
    fn of(v: &View) -> Shapes {
        use neopets_data::trigger::Shape;
        let mask = v.world.collis_mask;
        let mut posed = Vec::new();
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (pose, _, h) in &v.posed {
            let mut boxes = Vec::new();
            let mut spheres = Vec::new();
            for vol in &h.volumes {
                match vol.shape {
                    Shape::Rectangle { origin, axes, extents } if matches!(vol.kind, 4 | 7) => {
                        if neopets_data::ground::moving_rect_pushes(vol.flags) && (vol.mask == 0 || vol.mask & mask != 0) && extents[2] > 0.0 {
                            boxes.push(BoxShape { origin, axes, extents });
                        }
                    }
                    Shape::Sphere { centre, radius } if vol.kind == 1 && contact::sphere_pushes(vol.flags) => spheres.push((centre, radius)),
                    _ => {}
                }
            }
            if boxes.is_empty() && spheres.is_empty() {
                continue;
            }
            // Where they are on the ground: their corners (a sphere's box) in the world.
            let mut lo = [f32::MAX; 2];
            let mut hi = [f32::MIN; 2];
            let mut put = |p: V3| {
                let w = pose.point_to_world(p);
                lo = [lo[0].min(w[0]), lo[1].min(w[2])];
                hi = [hi[0].max(w[0]), hi[1].max(w[2])];
            };
            for b in &boxes {
                for m in 0..8 {
                    let mut p = b.origin;
                    for k in 0..3 {
                        if m & (1 << k) != 0 {
                            for c in 0..3 {
                                p[c] += b.axes[k][c] * b.extents[k];
                            }
                        }
                    }
                    put(p);
                }
            }
            for (c, r) in &spheres {
                for p in [[c[0] - r, c[1], c[2] - r], [c[0] + r, c[1], c[2] + r], [c[0] - r, c[1], c[2] + r], [c[0] + r, c[1], c[2] - r]] {
                    put(p);
                }
            }
            let k = posed.len();
            posed.push((*pose, boxes, spheres));
            let grow = BODY + 0.5;
            let (a, b) = (shape_cell(lo[0] - grow, lo[1] - grow), shape_cell(hi[0] + grow, hi[1] + grow));
            if (b.0 - a.0) as i64 * (b.1 - a.1) as i64 > 40_000 {
                continue;
            }
            for x in a.0..=b.0 {
                for z in a.1..=b.1 {
                    cells.entry((x, z)).or_default().push(k);
                }
            }
        }
        Shapes { posed, cells }
    }

    /// Whether the hero's body with its feet at `p` meets one of them (his feet, middle and head: a box under his
    /// feet that he stands on doesn't count).
    fn hit(&self, p: V3) -> bool {
        let Some(list) = self.cells.get(&shape_cell(p[0], p[2])) else { return false };
        list.iter().any(|&k| {
            let (pose, boxes, spheres) = &self.posed[k];
            [0.0, 1.75, HERO_HEIGHT - 0.6].iter().any(|&up| {
                let q = super::rest_point(pose, [p[0], p[1] + up, p[2]]);
                boxes.iter().any(|b| contact::push(q, b, BODY).is_some()) || spheres.iter().any(|&(o, r)| dist(q, o) < r + BODY)
            })
        })
    }
}

// --- The map --------------------------------------------------------------------------------------------------------

/// How the hero gets from one place to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Way {
    /// Where he comes into the world.
    Start,
    Walk,
    /// Off an edge, more than a step down.
    Drop,
    Jump,
    Climb,
    Ride,
    /// A door or a `go` to a point of the world.
    Door,
    /// The Rope Gun.
    Rope,
}

impl Way {
    pub fn word(self) -> &'static str {
        match self {
            Way::Start => "start",
            Way::Walk => "walk",
            Way::Drop => "drop",
            Way::Jump => "jump",
            Way::Climb => "climb",
            Way::Ride => "ride",
            Way::Door => "door",
            Way::Rope => "rope",
        }
    }
}

/// A place the hero gets to: his feet there, how he first got there, and from where.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub at: V3,
    pub way: Way,
    pub from: Option<u32>,
}

/// A way somewhere that isn't a walk or a jump: from the places its `from` holds (near `centre`, within `radius`) to
/// each of `to`.
struct Link {
    way: Way,
    centre: [f32; 2],
    radius: f32,
    from: Box<dyn Fn(V3) -> bool>,
    to: Vec<V3>,
}

/// What a piece asks of the hero: where he has to be for it, in words and in numbers.
#[derive(Clone, Debug)]
pub struct Need {
    pub id: u32,
    /// The piece's word (the level file's), and what he does with it ("an item to pick up").
    pub kind: &'static str,
    pub what: String,
    pub at: V3,
    /// Within `radius` across, and from `below` under to `above` over his feet; or in its area.
    radius: f32,
    below: f32,
    above: f32,
    area: Option<Area>,
}

#[derive(Clone, Copy, Debug)]
enum Area {
    /// An event's box or cylinder (`level_edit::in_area`).
    Event(bool, Place),
    /// A door's rectangle standing on its place: within its width, a little in front or behind.
    Door(Place),
}

impl Need {
    /// Whether he does it standing at `p` (a lattice place: `SLACK` nearer to it counts).
    pub fn holds(&self, p: V3) -> bool {
        match self.area {
            Some(Area::Event(cyl, place)) => {
                let c = place.at;
                let d = flat(p, c);
                let toward = if d > 1e-4 { (SLACK.min(d)) / d } else { 0.0 };
                let q = [p[0] + (c[0] - p[0]) * toward, p[1], p[2] + (c[2] - p[2]) * toward];
                le::in_area(cyl, &place, p) || le::in_area(cyl, &place, q) || le::in_area(cyl, &place, [q[0], q[1] + 0.5, q[2]])
            }
            Some(Area::Door(place)) => {
                let l = place.local(p);
                let [w, h, d] = place.size;
                l[0].abs() <= w * 0.5 + 0.5 + SLACK * 0.5 && l[2].abs() <= d.max(1.0) * 0.5 + 1.5 + SLACK * 0.5 && (-1.5..=h.max(2.0)).contains(&l[1])
            }
            None => flat(p, self.at) <= self.radius + SLACK && (-self.below..=self.above).contains(&(self.at[1] - p[1])),
        }
    }

    /// How far round its place the lattice is looked at.
    fn span(&self) -> f32 {
        match self.area {
            Some(Area::Event(_, p)) | Some(Area::Door(p)) => 0.5 * p.size[0].hypot(p.size[2]) + 2.0 + SLACK,
            None => self.radius + SLACK + 0.5,
        }
    }
}

/// A trap: places the hero gets into and can't get back out of.
#[derive(Clone, Debug)]
pub struct Trap {
    pub nodes: Vec<u32>,
    pub lo: [f32; 2],
    pub hi: [f32; 2],
    /// The way in: from a place outside to one in it.
    pub way_in: Option<(u32, u32, Way)>,
    /// The pieces he gets to only in it.
    pub pieces: Vec<u32>,
}

/// A piece he can't get to: why, the fix, where to move it, the nearest place he gets to, and the ways he takes from
/// where he comes in to that place (walk, jump, climb, ... in order, each once a run).
#[derive(Clone, Debug)]
pub struct Lost {
    pub need: Need,
    pub why: String,
    pub fix: String,
    pub to: Option<V3>,
    pub nearest: Option<(V3, f32)>,
    pub via: Vec<&'static str>,
}

/// The map: every place the hero gets to and how, where he comes in, the pieces he has to get to and which he does,
/// and the traps.
pub struct Map {
    pub world: u32,
    pub nodes: Vec<Node>,
    keys: HashMap<(i32, i32, i32), u32>,
    cols: HashMap<(i32, i32), Vec<u32>>,
    out: Vec<Vec<(u32, Way)>>,
    /// Where he comes in: its name, the place asked and the place it is on the map.
    pub seeds: Vec<(String, V3, Option<u32>)>,
    /// The map stopped at `NODES_MOST`.
    pub bounded: bool,
    /// The box (x0 z0 x1 z1) the map stays in.
    pub bounds: [f32; 4],
    pub jump: Jump,
    /// The Rope Gun's anchors count (the level gives him the gun, or the world is the disc's).
    pub rope: bool,
    pub needs: Vec<(Need, Option<u32>)>,
    pub lost: Vec<Lost>,
    pub trapped: Vec<bool>,
    pub traps: Vec<Trap>,
    /// The ways that aren't walks or jumps, by their kind: how many were found.
    pub links: BTreeMap<&'static str, usize>,
    pub notes: Vec<String>,
}

fn key(p: V3) -> (i32, i32, i32) {
    ((p[0] / STEP).round() as i32, (p[2] / STEP).round() as i32, (p[1] / BAND).round() as i32)
}

const DIRS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// How many places back from where a walk stops a jump that way is also tried from: the run-up he needs to be high
/// enough by the time he meets what stopped him (the arc is 3.2 up about 7 forward).
const RUN_UP: i32 = 3;

/// What the flood works with.
struct Flood<'a, 'v> {
    v: &'a View<'v>,
    shapes: Shapes,
    map: Map,
    queue: VecDeque<u32>,
    /// The ways already put in (from, to), so a link found again isn't put in twice.
    linked: HashSet<(u32, u32)>,
    /// The jumps already tried: from which place, which way.
    jumped: HashSet<(u32, i32, i32)>,
}

impl<'a, 'v> Flood<'a, 'v> {
    fn w(&self) -> &World {
        self.v.world
    }

    fn inside(&self, p: V3) -> bool {
        let b = self.map.bounds;
        (b[0]..=b[2]).contains(&p[0]) && (b[1]..=b[3]).contains(&p[2])
    }

    /// Whether the hero's body with its feet at `p` meets a solid, a wall, a placed object or an added model.
    fn blocked(&self, p: V3) -> bool {
        self.v.solids.hits(self.v.world, p) || self.shapes.hit(p)
    }

    /// The place at `p` (on the map already, or put on it: then flooded from).
    fn node(&mut self, p: V3, way: Way, from: Option<u32>) -> Option<u32> {
        let k = key(p);
        if let Some(&n) = self.map.keys.get(&k) {
            return Some(n);
        }
        if self.map.nodes.len() >= NODES_MOST {
            self.map.bounded = true;
            return None;
        }
        let n = self.map.nodes.len() as u32;
        self.map.nodes.push(Node { at: p, way, from });
        self.map.out.push(Vec::new());
        self.map.keys.insert(k, n);
        self.map.cols.entry((k.0, k.1)).or_default().push(n);
        self.queue.push_back(n);
        Some(n)
    }

    /// A way from place `a` to the place at `p`.
    fn edge(&mut self, a: u32, p: V3, way: Way) {
        if let Some(b) = self.node(p, way, Some(a)) {
            if b != a && self.linked.insert((a, b)) {
                self.map.out[a as usize].push((b, way));
            }
        }
    }

    /// One step of a walk from `a` to the lattice place at x z: where he stands there, or None.
    fn step(&self, a: V3, x: f32, z: f32) -> Option<V3> {
        let w = self.w();
        let h = w.probe(x, z, a[1] + CEILING);
        if !h.found || h.height > a[1] + STEP_UP || !classify(w, &h, x, z).walkable() {
            return None;
        }
        let b = [x, h.height, z];
        let (p0, p1) = ([a[0], a[1] + WALL_AT, a[2]], [b[0], b[1].max(a[1]) + WALL_AT, b[2]]);
        if w.ground.as_ref().is_some_and(|g| g.frames_at(p0[0], p0[2]).iter().chain(g.frames_at(p1[0], p1[2]).iter()).any(|f| f.crossed_by(p0, p1))) {
            return None;
        }
        // Its middle at the higher end's height: a step up onto a box, or off one, isn't met by the box's side.
        let mid = [0.5 * (a[0] + b[0]), a[1].max(b[1]), 0.5 * (a[2] + b[2])];
        if self.blocked(b) || self.v.solids.hits_shapes(mid) {
            return None;
        }
        Some(b)
    }

    /// The jumps from place `n` along lattice direction (di, dj): every landing on the lattice that line crosses.
    fn jumps(&mut self, n: u32, di: i32, dj: i32) {
        let a = self.map.nodes[n as usize].at;
        let (k0, k1) = ((a[0] / STEP).round() as i32, (a[2] / STEP).round() as i32);
        let len = (di as f32).hypot(dj as f32) * STEP;
        let dir = [di as f32 * STEP / len, dj as f32 * STEP / len];
        let far = self.map.jump.down_to(-JUMP_DOWN).unwrap_or(self.map.jump.distance).min(JUMP_FAR);
        let kmost = (far / len).floor() as i32;
        if kmost < 1 {
            return;
        }
        let w = self.v.world;
        // The ground under the way, a unit at a time: its height over the take-off (None: none there).
        let samples = (kmost as f32 * len).ceil() as usize;
        let mut ground: Vec<Option<f32>> = Vec::with_capacity(samples + 1);
        ground.push(Some(0.0));
        for s in 1..=samples {
            let s = s as f32;
            let (x, z) = (a[0] + dir[0] * s, a[2] + dir[1] * s);
            let env = self.map.jump.envelope(s).unwrap_or(-JUMP_LOWEST);
            let h = w.probe(x, z, a[1] + env + 0.05);
            ground.push(if h.found {
                Some(h.height - a[1])
            } else {
                // Nothing under the flight's top there: anything higher stands in its way.
                let over = w.probe(x, z, query::TOP);
                over.found.then(|| over.height - a[1]).filter(|&g| g > env)
            });
        }
        for k in 1..=kmost {
            let s = k as f32 * len;
            let (tx, tz) = ((k0 + k * di) as f32 * STEP, (k1 + k * dj) as f32 * STEP);
            let Some(env) = self.map.jump.envelope(s) else { break };
            let h = w.probe(tx, tz, a[1] + env + 0.05);
            if !h.found || !classify(w, &h, tx, tz).walkable() {
                continue;
            }
            let dh = h.height - a[1];
            let Some(d) = self.map.jump.down_to(dh) else { continue };
            if s > d + 1e-3 {
                continue;
            }
            // The flight that lands here: the whole one drawn in to come down here.
            let scale = (s / d.max(1e-3)).min(1.0);
            let mut clear = true;
            for (i, g) in ground.iter().enumerate().skip(1) {
                let si = i as f32;
                if si >= s - 0.5 {
                    break;
                }
                let t = self.map.jump.at(si / scale.max(1e-3)).unwrap_or(-JUMP_LOWEST);
                if g.is_some_and(|g| g > t + 0.05) {
                    clear = false;
                    break;
                }
                let p = [a[0] + dir[0] * si, a[1] + t, a[2] + dir[1] * si];
                if self.blocked(p) {
                    clear = false;
                    break;
                }
            }
            let b = [tx, h.height, tz];
            if clear && self.inside(b) && !self.blocked(b) {
                self.edge(n, b, Way::Jump);
            }
        }
    }

    /// Walks and jumps from every place waiting, until none waits.
    fn spread(&mut self) {
        while let Some(n) = self.queue.pop_front() {
            let a = self.map.nodes[n as usize].at;
            let (i, j) = ((a[0] / STEP).round() as i32, (a[2] / STEP).round() as i32);
            let mut tried = Vec::new();
            for (di, dj) in DIRS {
                let (x, z) = ((i + di) as f32 * STEP, (j + dj) as f32 * STEP);
                if !self.inside([x, 0.0, z]) {
                    continue;
                }
                match self.step(a, x, z) {
                    Some(b) => {
                        let way = if b[1] < a[1] - STEP_UP { Way::Drop } else { Way::Walk };
                        if way == Way::Drop {
                            tried.push((di, dj));
                        }
                        self.edge(n, b, way);
                    }
                    None => tried.push((di, dj)),
                }
            }
            // Jumps that way from here, and from the places behind (a run-up): the first that get there.
            for (di, dj) in tried {
                for back in 0..=RUN_UP {
                    let Some(m) = self.at_lattice(i - back * di, j - back * dj, a[1]) else { break };
                    if self.jumped.insert((m, di, dj)) {
                        self.jumps(m, di, dj);
                    }
                }
            }
        }
    }

    /// The place on the map at lattice column i j nearest height `y` (no more than a step up or down from it).
    fn at_lattice(&self, i: i32, j: i32, y: f32) -> Option<u32> {
        let list = self.map.cols.get(&(i, j))?;
        list.iter()
            .copied()
            .filter(|&n| (self.map.nodes[n as usize].at[1] - y).abs() <= STEP_UP)
            .min_by(|&a, &b| (self.map.nodes[a as usize].at[1] - y).abs().total_cmp(&(self.map.nodes[b as usize].at[1] - y).abs()))
    }

    /// The links' ways from the places on the map now; whether any place was put on.
    fn link(&mut self, links: &[Link]) -> bool {
        let before = self.map.nodes.len();
        for l in links {
            let r = l.radius + STEP;
            let (lo, hi) = (((l.centre[0] - r) / STEP).floor() as i32, ((l.centre[0] + r) / STEP).ceil() as i32);
            let (zlo, zhi) = (((l.centre[1] - r) / STEP).floor() as i32, ((l.centre[1] + r) / STEP).ceil() as i32);
            let mut from = Vec::new();
            for i in lo..=hi {
                for j in zlo..=zhi {
                    if let Some(list) = self.map.cols.get(&(i, j)) {
                        from.extend(list.iter().copied().filter(|&n| (l.from)(self.map.nodes[n as usize].at)));
                    }
                }
            }
            if from.is_empty() {
                continue;
            }
            for n in from {
                for &t in &l.to {
                    self.edge(n, t, l.way);
                }
            }
        }
        self.map.nodes.len() > before
    }
}

/// The world's own and the level's climbing: ladders, climbing walls and ceilings (type-10 records), grab lines,
/// anchors, and the level's ledges; then its movers, doors and `go`s within it. Also the points of `go`s set off
/// with nowhere to stand (entering, a test coming true), which he gets to from where he comes in.
fn links(f: &Flood<'_, '_>, edits: &Edits, pack: u32, jump: &Jump, rope: bool) -> (Vec<Link>, Vec<V3>) {
    let w = f.v.world;
    let mut out = Vec::new();
    let mut anywhere = Vec::new();
    let solve = |n: [f32; 4], u: [f32; 4], v: [f32; 4], a: f32, x: f32, y: f32| -> Option<V3> {
        // The point whose plane values are (a, x, y): three planes met.
        let m = [[n[0], n[1], n[2]], [u[0], u[1], u[2]], [v[0], v[1], v[2]]];
        let r = [a - n[3], x - u[3], y - v[3]];
        let det = |m: [[f32; 3]; 3]| m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
        let d = det(m);
        if d.abs() < 1e-6 {
            return None;
        }
        Some(std::array::from_fn(|c| {
            let mut mc = m;
            for row in 0..3 {
                mc[row][c] = r[row];
            }
            det(mc) / d
        }))
    };
    let plane = |q: [f32; 4], p: V3| q[0] * p[0] + q[1] * p[1] + q[2] * p[2] + q[3];
    // Where he lands under or behind a point: the floor the probe finds at or under it.
    let land = |p: V3| -> Option<V3> {
        let h = w.probe(p[0], p[2], p[1]);
        (h.found && classify(w, &h, p[0], p[2]).walkable()).then_some([p[0], h.height, p[2]])
    };
    let reach_up = jump.height;
    // Ladders: taken from the ground in front, from below its foot (with a jump) to 4.75 under its top; climbed off
    // its top onto what is behind it.
    for r in &w.rails {
        let (n, u, v) = (r.normal, r.u, r.v);
        if v[1].abs() < 0.7 {
            continue;
        }
        let top = r.lv - LADDER_UNDER_TOP;
        if top < -1.0 - reach_up {
            continue;
        }
        let Some(foot) = solve(n, u, v, 0.0, 0.5 * r.lu, 0.0) else { continue };
        let Some(off) = solve(n, u, v, -1.2, (0.8f32).min(r.lu), r.lv) else { continue };
        let to: Vec<V3> = land([off[0], off[1] + 1.0, off[2]]).into_iter().collect();
        let (lu, rad) = (r.lu, contact::HERO_RADIUS);
        out.push(Link {
            way: Way::Climb,
            centre: [foot[0], foot[2]],
            radius: 0.5 * r.lu + 4.0,
            from: Box::new(move |p| {
                let d = plane(n, p);
                -rad < d && d < 1.25 * rad + STEP && (-1.0..=lu + 1.0).contains(&plane(u, p)) && (-1.0 - reach_up..=top).contains(&plane(v, p))
            }),
            to,
        });
    }
    // Climbing walls and ceilings (type -2 records), each with the ones joined to it.
    let panels: Vec<usize> = (0..w.panels.len()).filter(|&i| w.panels[i].kind == -2).collect();
    let mut group: HashMap<usize, usize> = HashMap::new();
    for &i in &panels {
        if group.contains_key(&i) {
            continue;
        }
        let mut stack = vec![i];
        group.insert(i, i);
        while let Some(k) = stack.pop() {
            for l in w.panels[k].links.iter().flatten() {
                if w.panels.get(*l).is_some_and(|p| p.kind == -2) && !group.contains_key(l) {
                    group.insert(*l, i);
                    stack.push(*l);
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (&k, &g) in &group {
        groups.entry(g).or_default().push(k);
    }
    for list in groups.values() {
        let mut exits = Vec::new();
        let mut grabs: Vec<(bool, [f32; 4], [f32; 4], [f32; 4], f32, f32)> = Vec::new();
        let mut centre = [0.0f32; 2];
        let mut count = 0.0;
        let mut radius: f32 = 0.0;
        for &k in list {
            let p = &w.panels[k];
            let (n, u, v) = (p.normal, p.u, p.v);
            let ceiling = n[1] < -0.7;
            if !ceiling && n[1].abs() > 0.3 {
                continue;
            }
            let Some(mid) = solve(n, u, v, 0.0, 0.5 * p.lu, 0.5 * p.lv) else { continue };
            centre = [centre[0] + mid[0], centre[1] + mid[2]];
            count += 1.0;
            radius = radius.max(0.5 * p.lu.hypot(p.lv));
            grabs.push((ceiling, n, u, v, p.lu, p.lv));
            let steps = |l: f32| (0..=((l / STEP).ceil() as usize).max(1)).map(move |s| (s as f32 * STEP).min(l));
            if ceiling {
                // Hand over hand anywhere under it, then down onto the floor under him.
                for x in steps(p.lu) {
                    for y in steps(p.lv) {
                        if let Some(c) = solve(n, u, v, 0.0, x, y) {
                            exits.extend(land([c[0], c[1] - 0.5, c[2]]));
                        }
                    }
                }
            } else {
                // Over its top onto what is behind it.
                for x in steps(p.lu) {
                    if let Some(t) = solve(n, u, v, -1.2, x.clamp(1.0, (p.lu - 1.0).max(1.0)), p.lv) {
                        exits.extend(land([t[0], t[1] + 1.0, t[2]]));
                    }
                }
            }
        }
        if grabs.is_empty() || exits.is_empty() {
            continue;
        }
        let rad = contact::HERO_RADIUS;
        out.push(Link {
            way: Way::Climb,
            centre: [centre[0] / count, centre[1] / count],
            radius: radius * count.sqrt() + 6.0,
            from: Box::new(move |p| {
                grabs.iter().any(|&(ceiling, n, u, v, lu, lv)| {
                    let (d, x, y) = (plane(n, p), plane(u, p), plane(v, p));
                    if ceiling {
                        // Under it, 4.5 or less below it (d: how far below its face his feet are).
                        (-1.0..=lu + 1.0).contains(&x) && (-1.0..=lv + 1.0).contains(&y) && (0.5..=CEILING_HANG + 0.25).contains(&d)
                    } else {
                        -rad < d && d < 1.25 * rad + STEP && (0.0..=lu).contains(&x) && (-1.0 - reach_up..=lv - 1.0).contains(&y)
                    }
                })
            }),
            to: exits,
        });
    }
    // Grab lines: a jump that brings his hands to its first half (1.5 to 4 over his feet, the guide's) takes it; he
    // slides to its end and lets go.
    for l in &w.grab_lines {
        let end = [l.a[0] + l.u[0] * l.length, l.a[1] + l.u[1] * l.length, l.a[2] + l.u[2] * l.length];
        let to: Vec<V3> = land([end[0], end[1] - 0.5, end[2]]).into_iter().collect();
        if to.is_empty() {
            continue;
        }
        let half: Vec<V3> = (0..=((0.5 * l.length).ceil() as usize)).map(|t| {
            let t = (t as f32).min(0.5 * l.length);
            [l.a[0] + l.u[0] * t, l.a[1] + l.u[1] * t, l.a[2] + l.u[2] * t]
        }).collect();
        let mid = half[half.len() / 2];
        out.push(Link {
            way: Way::Climb,
            centre: [mid[0], mid[2]],
            radius: 0.25 * l.length + 4.0,
            from: Box::new(move |p| half.iter().any(|q| flat(p, *q) <= 2.5 && (1.5..=4.0 + reach_up).contains(&(q[1] - p[1])))),
            to,
        });
    }
    // Anchors: with the Rope Gun, from within 110 he reels up to one, hangs and lets go onto the floor under it.
    if rope {
        for t in &w.aim_targets {
            let a = t.point;
            let to: Vec<V3> = land([a[0], a[1] - 0.5, a[2]]).into_iter().collect();
            if to.is_empty() {
                continue;
            }
            out.push(Link { way: Way::Rope, centre: [a[0], a[2]], radius: ROPE_RANGE, from: Box::new(move |p| dist(p, a) <= ROPE_RANGE && a[1] > p[1] + 1.0), to });
        }
    }
    for p in edits.pieces.values() {
        match p {
            // The level's ledges: a jump at one hangs from it (its top no higher than his hands with the jump), and
            // he climbs onto it, or over it onto what is behind.
            Piece::Climb(c) if c.kind == ClimbKind::Ledge => {
                let pl = c.place;
                let [wd, ht, dp] = pl.size;
                let edge = pl.point([0.0, ht, 0.5 * dp]);
                let mut to = Vec::new();
                let n = ((wd / STEP).ceil() as usize).max(1);
                for s in 0..=n {
                    let x = -0.5 * wd + wd * s as f32 / n as f32;
                    let x = x.clamp(-0.5 * wd + 0.5, (0.5 * wd - 0.5).max(-0.5 * wd + 0.5));
                    let on = pl.point([x, ht, 0.0]);
                    let h = w.probe(on[0], on[2], on[1] + 0.5);
                    if h.found && (h.height - on[1]).abs() <= 0.6 && classify(w, &h, on[0], on[2]).walkable() {
                        to.push([on[0], h.height, on[2]]);
                    } else {
                        let back = pl.point([x, ht, -0.5 * dp - 1.5]);
                        to.extend(land([back[0], back[1] + 0.5, back[2]]));
                    }
                }
                if to.is_empty() {
                    continue;
                }
                let top = edge[1];
                out.push(Link {
                    way: Way::Climb,
                    centre: [edge[0], edge[2]],
                    radius: 0.5 * wd + 4.0,
                    from: Box::new(move |p| {
                        let l = pl.local(p);
                        l[0].abs() <= 0.5 * wd + 0.5 && (0.5 * dp - 0.3..=0.5 * dp + 3.0).contains(&l[2]) && (0.0..=HANDS + reach_up).contains(&(top - p[1]))
                    }),
                    to,
                });
            }
            // A mover sliding a solid: on it at its start, off it at its end; back again unless it goes once.
            Piece::Mover(m) => {
                let MoverMotion::Slide(by) = m.motion else { continue };
                for t in &m.things {
                    let Some(Piece::Solid(s)) = edits.pieces.get(t) else { continue };
                    let pl = s.place;
                    let h = w.probe(pl.at[0], pl.at[2], pl.at[1] + pl.size[1] + 0.5);
                    if !h.found {
                        continue;
                    }
                    let top = [pl.at[0], h.height, pl.at[2]];
                    let end = [top[0] + by[0], top[1] + by[1], top[2] + by[2]];
                    let reach = 0.5 * pl.size[0].hypot(pl.size[2]);
                    let on = move |p: V3| {
                        let l = pl.local(p);
                        l[0].abs() <= 0.5 * pl.size[0] + 0.5 && l[2].abs() <= 0.5 * pl.size[2] + 0.5 && (p[1] - top[1]).abs() <= 1.0
                    };
                    out.push(Link { way: Way::Ride, centre: [top[0], top[2]], radius: reach + 1.0, from: Box::new(on), to: vec![end] });
                    if m.cycle != MoverCycle::Once {
                        let jh = jump.height;
                        out.push(Link {
                            way: Way::Ride,
                            centre: [end[0], end[2]],
                            radius: reach + 3.0,
                            from: Box::new(move |p| flat(p, end) <= reach + 3.0 && (end[1] - p[1]) <= jh && p[1] - end[1] <= 12.0),
                            to: vec![top],
                        });
                    }
                }
            }
            _ => {}
        }
    }
    // Doors, events and conversations that take him to a point of this world.
    for (src, to) in ways_within(edits, pack) {
        let Some(dest) = point_of(edits, to) else { continue };
        let Some(land) = land([dest[0], dest[1] + CEILING, dest[2]]) else { continue };
        match src.and_then(|s| zone(edits, s)) {
            Some(z) => {
                let span = z.span();
                out.push(Link { way: Way::Door, centre: [z.at[0], z.at[2]], radius: span, from: Box::new(move |p| z.holds(p)), to: vec![land] });
            }
            // Set off with nowhere to stand (entering, a test coming true): from where he comes in.
            None => anywhere.push(land),
        }
    }
    (out, anywhere)
}

/// The point a `go` or `exit` names in a level: its point piece's place, or the start for point 0.
fn point_of(edits: &Edits, point: u32) -> Option<V3> {
    if point == 0 {
        return Some(edits.start.map_or([0.0; 3], |s| s.at));
    }
    match edits.pieces.get(&point) {
        Some(Piece::Point(p)) => Some(p.place.at),
        _ => None,
    }
}

/// Every action of a level with the piece that runs it (a door, an event, a conversation).
fn actions(edits: &Edits) -> Vec<(u32, &Action)> {
    let mut out = Vec::new();
    for (&id, p) in &edits.pieces {
        match p {
            Piece::Door(d) => out.push((id, &d.to)),
            Piece::Event(e) => out.extend(e.actions.iter().map(|a| (id, a))),
            Piece::Talk(t) => out.extend(t.nodes.values().flat_map(|n| n.actions.iter()).map(|a| (id, a))),
            _ => {}
        }
    }
    out
}

/// The doors, events and conversations of a level that take the hero to a point of world `pack` itself: the piece
/// whose place sets it off (None: nothing he stands at, as entering or a test coming true), and the point.
fn ways_within(edits: &Edits, pack: u32) -> Vec<(Option<u32>, u32)> {
    let mut out = Vec::new();
    for (id, a) in actions(edits) {
        let point = match *a {
            Action::Go { pack: p, point } | Action::Exit { pack: p, point } if p == pack => point,
            Action::Warp { pack: p, .. } if p == pack => 0,
            _ => continue,
        };
        out.push((source(edits, id), point));
    }
    out
}

/// Where the hero has to be for a door, an event or a conversation to run: the piece he stands at or by.
fn source(edits: &Edits, id: u32) -> Option<u32> {
    match edits.pieces.get(&id)? {
        Piece::Door(_) => Some(id),
        Piece::Talk(t) => match t.who {
            TalkWho::Added(c) => Some(c),
            TalkWho::Town(_) => None,
        },
        Piece::Event(e) => match &e.trigger {
            Trigger::Area | Trigger::Leave | Trigger::Press(_) => Some(id),
            Trigger::Talk(c) | Trigger::Pickup(c) | Trigger::Defeat(c) | Trigger::Locked(c) | Trigger::Broken(c) | Trigger::Dug(c) => Some(*c),
            Trigger::Cleared { id: s, .. } => Some(*s),
            Trigger::Bought(Some(b)) => Some(*b),
            _ => None,
        },
        _ => None,
    }
}

/// The ways out of world `pack` a level has (to another world, or the land's own doors): the pieces whose places set
/// them off.
fn ways_out(edits: &Edits, pack: u32) -> Vec<u32> {
    actions(edits)
        .into_iter()
        .filter(|(_, a)| match **a {
            Action::Go { pack: p, .. } | Action::Exit { pack: p, .. } | Action::Warp { pack: p, .. } => p != pack,
            Action::LandDoor { .. } => true,
            _ => false,
        })
        .filter_map(|(id, _)| source(edits, id))
        .collect()
}

/// Where the hero has to be for piece `id` (whatever it is): its `Need`, or None for a piece with no place he goes to.
fn zone(edits: &Edits, id: u32) -> Option<Need> {
    let p = edits.pieces.get(&id)?;
    let place = p.place();
    let at = place.at;
    let need = |kind: &'static str, what: &str, radius: f32, below: f32, above: f32| Some(Need { id, kind, what: what.to_string(), at, radius, below, above, area: None });
    let talked = talked_to(edits);
    let fought = fought(edits);
    match p {
        Piece::Added(a) => match a.thing {
            Thing::Item { .. } if a.sale.is_some() => need("item", "an item for sale", 2.5, 1.5, 3.0),
            Thing::Item { .. } => need("item", "an item to pick up", 1.5, 1.5, HANDS + jump_height()),
            Thing::Character { .. } if fought.contains(&id) && !talked.contains(&id) => need("character", "a character to defeat", 3.0, 2.5, 4.5),
            Thing::Character { .. } => need("character", "a character to talk to", 3.0, 2.5, 3.0),
            _ => need("add", "an added thing", 2.0, 2.0, 4.0),
        },
        Piece::Chest(_) => need("chest", "a chest to open", 2.5, 1.5, 2.0),
        Piece::Dig(_) => need("dig", "a dig site", 2.0, 1.5, 1.5),
        Piece::Boss(_) => need("boss", "a boss to fight", 5.0, 3.0, 6.0),
        Piece::Breakable(_) => need("breakable", "a breakable to break", 2.5, 2.0, 4.0),
        Piece::Spawner(s) => need("spawner", "a spawner's enemies to defeat", 0.5 * s.place.size[0].max(s.place.size[2]) + 4.0, 3.0, 4.0),
        Piece::Point(_) => need("point", "a point", 1.5, 2.0, 2.0),
        Piece::Save(_) => need("savepoint", "a save point", 2.0, 1.5, 2.0),
        Piece::Door(d) => Some(Need {
            id,
            kind: "door",
            what: if d.exit || !matches!(d.to, Action::Go { .. } | Action::Exit { .. }) { "an exit".to_string() } else { "a door".to_string() },
            at,
            radius: 0.0,
            below: 0.0,
            above: 0.0,
            area: Some(Area::Door(place)),
        }),
        Piece::Event(e) if matches!(e.trigger, Trigger::Area | Trigger::Leave | Trigger::Press(_)) => Some(Need {
            id,
            kind: "event",
            what: if matches!(e.trigger, Trigger::Press(_)) { "an event's area to press Square in".to_string() } else { "an event's area to walk into".to_string() },
            at,
            radius: 0.0,
            below: 0.0,
            above: 0.0,
            area: Some(Area::Event(e.shape == le::Shape::Cylinder, place)),
        }),
        _ => None,
    }
}

fn jump_height() -> f32 {
    thread_local! { static H: f32 = Jump::new().height; }
    H.with(|h| *h)
}

/// The added characters a level has the hero talk to.
fn talked_to(edits: &Edits) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    for p in edits.pieces.values() {
        match p {
            Piece::Talk(t) => {
                if let TalkWho::Added(c) = t.who {
                    out.insert(c);
                }
            }
            Piece::Event(e) => {
                if let Trigger::Talk(c) = e.trigger {
                    out.insert(c);
                }
            }
            Piece::Game(g) => {
                if let GameKind::Delivery { from, to, .. } = &g.kind {
                    out.extend(from.iter().copied());
                    out.insert(*to);
                }
            }
            _ => {}
        }
    }
    out
}

/// The added characters, breakables and spawners a level waits on being defeated, broken or cleared.
fn fought(edits: &Edits) -> BTreeSet<u32> {
    edits
        .pieces
        .values()
        .filter_map(|p| match p {
            Piece::Event(e) => match e.trigger {
                Trigger::Defeat(c) | Trigger::Broken(c) => Some(c),
                Trigger::Cleared { id, .. } => Some(id),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The hidden added things a level only copies somewhere else (part 89's `spawn ID at ...`, never `show ID`, nor
/// copied where ID stands by a `spawn ID` with no `at`): kept out of the way, they are never got to, their copies are,
/// and those come where the spawns put them as he plays.
fn copied_only(edits: &Edits) -> BTreeSet<u32> {
    let (mut elsewhere, mut here) = (BTreeSet::new(), BTreeSet::new());
    for (_, a) in actions(edits) {
        match a {
            Action::SpawnCopy(x) if x.at.is_some() => elsewhere.insert(x.id),
            Action::SpawnCopy(x) => here.insert(x.id),
            Action::Spawn { id, .. } | Action::Show(id) => here.insert(*id),
            _ => false,
        };
    }
    elsewhere.retain(|id| !here.contains(id) && matches!(edits.pieces.get(id), Some(Piece::Added(a)) if a.hidden));
    elsewhere
}

/// The pieces of a level the hero has to get to: its items, the characters he talks to or defeats, its chests, dig
/// sites, doors, the events' areas he walks into, bosses, the breakables with something in them or that the story
/// waits on, and the spawners whose waves it waits on. Not a hidden thing only copied elsewhere (`copied_only`).
pub fn needs(edits: &Edits) -> Vec<Need> {
    let talked = talked_to(edits);
    let fought = fought(edits);
    let copied = copied_only(edits);
    let mut out = Vec::new();
    for (&id, p) in &edits.pieces {
        let wanted = match p {
            Piece::Added(_) if copied.contains(&id) => false,
            Piece::Added(a) => match a.thing {
                Thing::Item { .. } => true,
                Thing::Character { .. } => talked.contains(&id) || fought.contains(&id),
                _ => false,
            },
            Piece::Chest(_) | Piece::Dig(_) | Piece::Door(_) | Piece::Boss(_) => true,
            Piece::Event(e) => matches!(e.trigger, Trigger::Area | Trigger::Leave | Trigger::Press(_)),
            Piece::Breakable(b) => fought.contains(&id) || b.reward != Reward::Nothing,
            Piece::Spawner(_) => fought.contains(&id),
            _ => false,
        };
        if wanted {
            out.extend(zone(edits, id));
        }
    }
    out
}

/// Whether the level gives the hero the Rope Gun (an item, a `give`, a chest, dig site or breakable with it).
fn gives_rope(edits: &Edits) -> bool {
    let item = |r: &Reward| matches!(r, Reward::Item { id, .. } if *id == ROPE_GUN);
    edits.pieces.values().any(|p| match p {
        Piece::Added(a) => matches!(a.thing, Thing::Item { id } if id == ROPE_GUN),
        Piece::Chest(c) => item(&c.reward),
        Piece::Dig(d) => item(&d.reward),
        Piece::Breakable(b) => item(&b.reward),
        _ => false,
    }) || actions(edits).iter().any(|(_, a)| matches!(a, Action::Give { item, .. } if *item == ROPE_GUN))
}

/// The ways into world `pack` from where the hero is put as it loads (`hero`) and the level: its start (else where he
/// stands), and the points the other worlds' levels in the levels folder send him to.
pub fn entries(pack: u32, edits: &Edits, hero: V3) -> Vec<(String, V3)> {
    let mut out = vec![("start".to_string(), edits.start.map_or(hero, |s| s.at))];
    let Ok(dir) = std::fs::read_dir(crate::level_editor::folder()) else { return out };
    let mut seen = BTreeSet::new();
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(other) = name.strip_suffix(".txt").and_then(|n| n.parse::<u32>().ok()) else { continue };
        if other == pack {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else { continue };
        let (e, _) = Edits::parse(&text);
        for (id, a) in actions(&e) {
            let point = match *a {
                Action::Go { pack: p, point } | Action::Exit { pack: p, point } if p == pack && point > 0 => point,
                _ => continue,
            };
            if !seen.insert(point) {
                continue;
            }
            if let Some(at) = point_of(edits, point) {
                out.push((format!("point {point} (world {other}'s piece {id} goes to it)"), at));
            }
        }
    }
    out
}

impl Map {
    /// The map of the world `v` shows (the level `edits` of world `pack` on it), flooded from `seeds`.
    pub fn build(v: &View, edits: &Edits, pack: u32, seeds: &[(String, V3)]) -> Map {
        let jump = Jump::new();
        let rope = gives_rope(edits) || !super::quests::is_user_world(pack);
        let needs = needs(edits);
        // The box it stays in: the level's pieces and the ways in, and `MARGIN` round them.
        let mut lo = [f32::MAX; 2];
        let mut hi = [f32::MIN; 2];
        for p in edits.pieces.values().map(|p| p.place().at).chain(seeds.iter().map(|s| s.1)) {
            lo = [lo[0].min(p[0]), lo[1].min(p[2])];
            hi = [hi[0].max(p[0]), hi[1].max(p[2])];
        }
        let bounds = [lo[0] - MARGIN, lo[1] - MARGIN, hi[0] + MARGIN, hi[1] + MARGIN];
        let map = Map {
            world: pack,
            nodes: Vec::new(),
            keys: HashMap::new(),
            cols: HashMap::new(),
            out: Vec::new(),
            seeds: Vec::new(),
            bounded: false,
            bounds,
            jump: jump.clone(),
            rope,
            needs: Vec::new(),
            lost: Vec::new(),
            trapped: Vec::new(),
            traps: Vec::new(),
            links: BTreeMap::new(),
            notes: Vec::new(),
        };
        let mut f = Flood { v, shapes: Shapes::of(v), map, queue: VecDeque::new(), linked: HashSet::new(), jumped: HashSet::new() };
        let (links, anywhere) = links(&f, edits, pack, &jump, rope);
        let w = v.world;
        for (name, p) in seeds {
            // On the floor under it (or where it is, when there is none to stand on).
            let h = w.probe(p[0], p[2], p[1] + CEILING);
            let q = if h.found { [p[0], h.height, p[2]] } else { *p };
            let n = f.node(q, Way::Start, None);
            f.map.seeds.push((name.clone(), *p, n));
        }
        // The ways set off with nowhere to stand: their points are ways on from where he comes in.
        if let Some(first) = f.map.seeds.first().and_then(|s| s.2) {
            for &t in &anywhere {
                f.edge(first, t, Way::Door);
            }
        }
        for _ in 0..64 {
            f.spread();
            if !f.link(&links) && f.queue.is_empty() {
                break;
            }
        }
        // The ways found, by kind.
        let mut ways: BTreeMap<&'static str, usize> = BTreeMap::new();
        for list in &f.map.out {
            for (_, way) in list {
                *ways.entry(way.word()).or_default() += 1;
            }
        }
        f.map.links = ways;
        let mut map = f.map;
        // Each piece he has to get to: the first place it is done from.
        let mut found = Vec::new();
        for n in needs {
            let hit = map.near(n.at, n.span()).into_iter().find(|&k| n.holds(map.nodes[k as usize].at));
            found.push((n, hit));
        }
        map.needs = found;
        map.traps(edits, pack);
        let lost: Vec<Lost> = map.needs.iter().filter(|(_, hit)| hit.is_none()).map(|(n, _)| map.why(w, n)).collect();
        map.lost = lost;
        if map.bounded {
            map.notes.push(format!("the map stopped at {NODES_MOST} places: what is past them is taken as not reached"));
        }
        map
    }

    /// The ways he takes from where he comes in to place `k`, in order, each once a run (walk, jump, walk, ...).
    fn via(&self, k: u32) -> Vec<&'static str> {
        let mut ways = Vec::new();
        let mut at = Some(k);
        let mut left = self.nodes.len();
        while let Some(i) = at.filter(|_| left > 0) {
            let n = self.nodes[i as usize];
            if n.way != Way::Start && ways.last() != Some(&n.way.word()) {
                ways.push(n.way.word());
            }
            at = n.from;
            left -= 1;
        }
        ways.reverse();
        ways
    }

    /// The places within `r` across of `p`.
    fn near(&self, p: V3, r: f32) -> Vec<u32> {
        let (i0, i1) = (((p[0] - r) / STEP).floor() as i32, ((p[0] + r) / STEP).ceil() as i32);
        let (j0, j1) = (((p[2] - r) / STEP).floor() as i32, ((p[2] + r) / STEP).ceil() as i32);
        let mut out = Vec::new();
        for i in i0..=i1 {
            for j in j0..=j1 {
                if let Some(list) = self.cols.get(&(i, j)) {
                    out.extend(list.iter().copied().filter(|&n| flat(self.nodes[n as usize].at, p) <= r));
                }
            }
        }
        out
    }

    /// The place nearest across to `p` (looked for further and further out, then over them all).
    fn nearest(&self, p: V3) -> Option<u32> {
        for r in [8.0, 24.0, 64.0] {
            let list = self.near(p, r);
            if let Some(n) = list.into_iter().min_by(|&a, &b| flat(self.nodes[a as usize].at, p).total_cmp(&flat(self.nodes[b as usize].at, p))) {
                return Some(n);
            }
        }
        (0..self.nodes.len() as u32).min_by(|&a, &b| flat(self.nodes[a as usize].at, p).total_cmp(&flat(self.nodes[b as usize].at, p)))
    }

    /// Why the hero can't get to `n`, and the fix.
    fn why(&self, w: &World, n: &Need) -> Lost {
        let piece = format!("piece {} ({})", n.id, n.what);
        let reach = HANDS + self.jump.height;
        // Places near across from it he gets to, too far under it to reach it from: it is too high over them (the
        // highest of them, the nearest of those).
        let under: Vec<u32> = self.near(n.at, n.radius.max(1.0) + UNDER_ACROSS).into_iter().filter(|&k| self.nodes[k as usize].at[1] < n.at[1] - n.above).collect();
        let key = |k: u32| (self.nodes[k as usize].at[1], -flat(self.nodes[k as usize].at, n.at));
        let best = under.iter().copied().max_by(|&a, &b| {
            let (ka, kb) = (key(a), key(b));
            ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
        });
        if let (None, Some(k)) = (n.area, best) {
            let g = self.nodes[k as usize].at;
            // The ground right under it at that height, if he stands there.
            let h = w.probe(n.at[0], n.at[2], g[1] + CEILING);
            let spot = if h.found && (h.height - g[1]).abs() <= 1.0 && classify(w, &h, n.at[0], n.at[2]).walkable() && self.near([n.at[0], h.height, n.at[2]], SLACK).iter().any(|&q| (self.nodes[q as usize].at[1] - h.height).abs() <= 1.0) {
                [n.at[0], h.height, n.at[2]]
            } else {
                g
            };
            let high = n.at[1] - spot[1];
            return Lost {
                via: self.via(k),
                need: n.clone(),
                why: format!("{piece} at {} is {} above the ground he can get to under it (at {}); he reaches {} up ({} with a jump)", words(n.at), num(high), words(spot), num(HANDS), num(reach)),
                fix: format!(
                    "lower piece {} to the ground at {}, or give him a way up to it there: steps or a ramp ({} degrees or less), a ledge, or a ladder {} high or more",
                    n.id,
                    words(spot),
                    le::RAMP_LIMIT_DEGREES,
                    num(high.max(STEP_UP))
                ),
                to: Some(spot),
                nearest: Some((g, flat(g, n.at))),
            };
        }
        let near = self.nearest(n.at);
        let nearest = near.map(|k| self.nodes[k as usize].at);
        let ground = query::floors(w, n.at[0], n.at[2]).into_iter().find(|f| f.y <= n.at[1] + 0.5);
        let stands = match ground {
            None => "there is no ground under it".to_string(),
            Some(f) if f.water.is_some_and(|x| x.0 == "deep") => "it stands in deep water".to_string(),
            Some(f) if f.is == "deadly" => "it stands on deadly ground".to_string(),
            Some(f) => format!("the ground it stands on ({}) can't be got to: nothing he can walk, jump ({} up, {} across) or climb joins it to where he goes", words([n.at[0], f.y, n.at[2]]), num(self.jump.height), num(self.jump.distance)),
        };
        match nearest {
            Some(q) => {
                let d = flat(q, n.at);
                Lost {
                    via: near.map_or_else(Vec::new, |k| self.via(k)),
                    need: n.clone(),
                    why: format!("{piece} at {}: {stands}; the nearest place he gets to is {}, {} away", words(n.at), words(q), num(d)),
                    fix: format!("join it to where he goes (a bridge, steps, a platform or a ladder from {} to it), or move piece {} to {}", words(q), n.id, words(q)),
                    to: Some(q),
                    nearest: Some((q, d)),
                }
            }
            None => Lost { need: n.clone(), why: format!("{piece} at {}: {stands}, and he gets nowhere in this world", words(n.at)), fix: "give the world a start on ground he can stand on".into(), to: None, nearest: None, via: Vec::new() },
        }
    }

    /// The traps: the places that can't get back to the biggest part he goes round freely (or out of the world), in
    /// groups, the biggest first.
    fn traps(&mut self, edits: &Edits, pack: u32) {
        let n = self.nodes.len();
        self.trapped = vec![false; n];
        if n == 0 {
            return;
        }
        let comp = sccs(n, &self.out);
        let mut size: HashMap<u32, usize> = HashMap::new();
        for &c in &comp {
            *size.entry(c).or_default() += 1;
        }
        let main = size.iter().max_by_key(|(c, s)| (**s, std::cmp::Reverse(**c))).map(|(c, _)| *c).unwrap_or(0);
        let mut back = vec![false; n];
        let mut queue: VecDeque<u32> = VecDeque::new();
        for k in 0..n {
            if comp[k] == main {
                back[k] = true;
                queue.push_back(k as u32);
            }
        }
        // The ways out of the world count as ways back.
        for id in ways_out(edits, pack) {
            if let Some(z) = zone(edits, id) {
                for k in self.near(z.at, z.span()) {
                    if z.holds(self.nodes[k as usize].at) && !back[k as usize] {
                        back[k as usize] = true;
                        queue.push_back(k);
                    }
                }
            }
        }
        let mut into: Vec<Vec<u32>> = vec![Vec::new(); n];
        for (a, list) in self.out.iter().enumerate() {
            for &(b, _) in list {
                into[b as usize].push(a as u32);
            }
        }
        while let Some(b) = queue.pop_front() {
            for &a in &into[b as usize] {
                if !back[a as usize] {
                    back[a as usize] = true;
                    queue.push_back(a);
                }
            }
        }
        self.trapped = back.iter().map(|b| !b).collect();
        // Groups of trapped places joined by ways between them.
        let mut group = vec![u32::MAX; n];
        let mut groups: Vec<Vec<u32>> = Vec::new();
        for s in 0..n {
            if !self.trapped[s] || group[s] != u32::MAX {
                continue;
            }
            let g = groups.len() as u32;
            let mut list = vec![s as u32];
            group[s] = g;
            let mut i = 0;
            while i < list.len() {
                let k = list[i] as usize;
                i += 1;
                for &(b, _) in &self.out[k] {
                    if self.trapped[b as usize] && group[b as usize] == u32::MAX {
                        group[b as usize] = g;
                        list.push(b);
                    }
                }
                for &a in &into[k] {
                    if self.trapped[a as usize] && group[a as usize] == u32::MAX {
                        group[a as usize] = g;
                        list.push(a);
                    }
                }
            }
            groups.push(list);
        }
        let mut traps: Vec<Trap> = Vec::new();
        for (g, list) in groups.iter().enumerate() {
            if list.len() < TRAP_LEAST {
                continue;
            }
            let mut lo = [f32::MAX; 2];
            let mut hi = [f32::MIN; 2];
            for &k in list {
                let p = self.nodes[k as usize].at;
                lo = [lo[0].min(p[0]), lo[1].min(p[2])];
                hi = [hi[0].max(p[0]), hi[1].max(p[2])];
            }
            let way_in = list.iter().find_map(|&b| into[b as usize].iter().find(|&&a| !self.trapped[a as usize]).map(|&a| (a, b, self.out[a as usize].iter().find(|x| x.0 == b).map_or(Way::Walk, |x| x.1))));
            let pieces: Vec<u32> = self
                .needs
                .iter()
                .filter(|(need, hit)| hit.is_some() && self.near(need.at, need.span()).iter().filter(|&&k| need.holds(self.nodes[k as usize].at)).all(|&k| group[k as usize] == g as u32))
                .map(|(need, _)| need.id)
                .collect();
            traps.push(Trap { nodes: list.clone(), lo, hi, way_in, pieces });
        }
        traps.sort_by_key(|t| std::cmp::Reverse(t.nodes.len()));
        traps.truncate(TRAPS_MOST);
        self.traps = traps;
    }

    /// The pieces the hero can't get to, by id: why, and the fix (`level_solve::Atlas::unreached`).
    pub fn unreached(&self) -> Unreached {
        self.lost.iter().map(|l| (l.need.id, (l.why.clone(), l.fix.clone()))).collect()
    }

    /// How many places it holds that he can't get back out of.
    fn trapped_count(&self) -> usize {
        self.trapped.iter().filter(|t| **t).count()
    }

    /// The answers as JSON lines: the map's head, then a line for each piece he can't get to and each trap.
    pub fn answers(&self) -> Vec<Value> {
        let reached: Vec<u32> = self.needs.iter().filter(|(_, h)| h.is_some()).map(|(n, _)| n.id).collect();
        let lost: Vec<u32> = self.lost.iter().map(|l| l.need.id).collect();
        let from: Vec<Value> = self.seeds.iter().map(|(name, p, n)| json!({"name": name, "at": at(*p), "on_map": n.is_some()})).collect();
        let b = self.bounds;
        let mut head = json!({
            "reach": self.world,
            "from": from,
            "places": self.nodes.len(),
            "area": (self.nodes.len() as f32 * STEP * STEP) as u64,
            "step": STEP,
            "bounds": [r2(b[0]), r2(b[1]), r2(b[2]), r2(b[3])],
            "bounded": self.bounded,
            "jump": {"height": r2(self.jump.height), "distance": r2(self.jump.distance)},
            "hands": r2(HANDS),
            "rope_gun": self.rope,
            "ways": self.links,
            "pieces": self.needs.len(),
            "reached": reached,
            "unreached": lost,
            "traps": self.traps.len(),
            "trapped_places": self.trapped_count(),
        });
        if !self.notes.is_empty() {
            head["notes"] = json!(self.notes);
        }
        let mut out = vec![head];
        for l in &self.lost {
            let mut v = json!({
                "problem": "unreached", "id": l.need.id, "kind": l.need.kind, "need": l.need.what, "at": at(l.need.at),
                "message": l.why, "fix": l.fix,
            });
            if let Some(t) = l.to {
                v["to"] = at(t);
            }
            if let Some((q, d)) = l.nearest {
                v["nearest"] = at(q);
                v["distance"] = json!(r2(d));
                v["via"] = json!(l.via);
            }
            out.push(v);
        }
        for t in &self.traps {
            out.push(self.trap_json(t));
        }
        out
    }

    fn trap_json(&self, t: &Trap) -> Value {
        let mid = self.nodes[t.nodes[0] as usize].at;
        let area = t.nodes.len() as f32 * STEP * STEP;
        let (way, from, to) = match t.way_in {
            Some((a, b, w)) => (w, Some(self.nodes[a as usize].at), Some(self.nodes[b as usize].at)),
            None => (Way::Start, None, None),
        };
        let came = match (from, to) {
            (Some(a), Some(b)) => format!("he gets in by a {} from {} to {}", way.word(), words(a), words(b)),
            _ => "he comes into the world there".to_string(),
        };
        let pieces = if t.pieces.is_empty() { String::new() } else { format!("; pieces {} are got to only in it", t.pieces.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")) };
        let message = format!(
            "a place of about {} square units from {} {} to {} {} (at {}) that the hero can't get back out of: {came}, and nothing he can walk, jump or climb leads back{pieces}",
            area as u64,
            num(t.lo[0]),
            num(t.lo[1]),
            num(t.hi[0]),
            num(t.hi[1]),
            words(mid)
        );
        let fix = match (from, to) {
            (Some(a), Some(b)) => format!("give him a way back up from {} to {} (steps, a ramp or a ladder {} high or more), or take away the way in", words(b), words(a), num((a[1] - b[1]).max(LADDER_UNDER_TOP))),
            _ => "give him a way out of it (steps, a ramp, a ladder or a door)".to_string(),
        };
        let mut v = json!({"problem": "trap", "at": at(mid), "area": area as u64, "places": t.nodes.len(), "box": [r2(t.lo[0]), r2(t.lo[1]), r2(t.hi[0]), r2(t.hi[1])], "message": message, "fix": fix, "pieces": t.pieces});
        if let (Some(a), Some(b)) = (from, to) {
            v["in"] = json!({"way": way.word(), "from": at(a), "to": at(b)});
        }
        v
    }

    /// What the picture shows at lattice column i j: reached (and whether he's trapped there), ground he can stand on
    /// but doesn't get to, or nothing to say (water, deadly ground, none).
    pub fn shade(&self, w: &World, x: f32, z: f32) -> Option<Shade> {
        let (i, j) = ((x / STEP).round() as i32, (z / STEP).round() as i32);
        let top = w.probe(x, z, query::TOP);
        let list = self.cols.get(&(i, j));
        if top.found {
            if let Some(n) = list.and_then(|l| l.iter().copied().filter(|&n| (self.nodes[n as usize].at[1] - top.height).abs() <= 1.0).max_by(|&a, &b| self.nodes[a as usize].at[1].total_cmp(&self.nodes[b as usize].at[1]))) {
                return Some(if self.trapped.get(n as usize).copied().unwrap_or(false) { Shade::Trapped } else { Shade::Reached });
            }
            let f = classify(w, &top, x, z);
            if f.walkable() && !f.steep() {
                return Some(Shade::Unreached);
            }
            return None;
        }
        list.map(|_| Shade::Reached)
    }

    /// The answers in sentences (`--level-reach` without `--json`).
    pub fn said(&self) -> Vec<String> {
        let mut out = Vec::new();
        let starts: Vec<String> = self.seeds.iter().map(|(n, p, _)| format!("{n} at {}", words(*p))).collect();
        let ways: Vec<String> = self.links.iter().map(|(k, n)| format!("{n} {k}")).collect();
        out.push(format!(
            "world {}: the hero gets to {} places 2 apart (about {} square units) from {}, by {}",
            self.world,
            self.nodes.len(),
            (self.nodes.len() as f32 * STEP * STEP) as u64,
            starts.join(" and "),
            if ways.is_empty() { "nothing".to_string() } else { ways.join(", ") }
        ));
        out.push(format!(
            "his jump: {} up, {} across; his hands reach {} over his feet{}",
            num(self.jump.height),
            num(self.jump.distance),
            num(HANDS),
            if self.rope { "; the Rope Gun's anchors count" } else { "" }
        ));
        let reached = self.needs.iter().filter(|(_, h)| h.is_some()).count();
        out.push(format!("{} of the {} pieces he has to get to are got to", reached, self.needs.len()));
        for l in &self.lost {
            out.push(format!("can't get to: {}", l.why));
            out.push(format!("    fix: {}", l.fix));
        }
        for t in &self.traps {
            let v = self.trap_json(t);
            out.push(format!("trap: {}", v["message"].as_str().unwrap_or("")));
            out.push(format!("    fix: {}", v["fix"].as_str().unwrap_or("")));
        }
        for n in &self.notes {
            out.push(format!("({n})"));
        }
        out
    }
}

/// What a picture's column is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shade {
    Reached,
    Trapped,
    Unreached,
}

/// The pieces the hero can't get to in one world, by id: why, and the fix.
pub type Unreached = BTreeMap<u32, (String, String)>;

/// The strongly joined parts of the places (Tarjan's, without recursion): each place's part.
fn sccs(n: usize, out: &[Vec<(u32, Way)>]) -> Vec<u32> {
    const NONE: u32 = u32::MAX;
    let mut index = vec![NONE; n];
    let mut low = vec![0u32; n];
    let mut on = vec![false; n];
    let mut comp = vec![NONE; n];
    let mut stack: Vec<u32> = Vec::new();
    let mut call: Vec<(u32, usize)> = Vec::new();
    let (mut next, mut parts) = (0u32, 0u32);
    for s in 0..n as u32 {
        if index[s as usize] != NONE {
            continue;
        }
        index[s as usize] = next;
        low[s as usize] = next;
        next += 1;
        stack.push(s);
        on[s as usize] = true;
        call.push((s, 0));
        while let Some(&(v, i)) = call.last() {
            if i < out[v as usize].len() {
                if let Some(top) = call.last_mut() {
                    top.1 += 1;
                }
                let w = out[v as usize][i].0;
                if index[w as usize] == NONE {
                    index[w as usize] = next;
                    low[w as usize] = next;
                    next += 1;
                    stack.push(w);
                    on[w as usize] = true;
                    call.push((w, 0));
                } else if on[w as usize] {
                    low[v as usize] = low[v as usize].min(index[w as usize]);
                }
            } else {
                call.pop();
                if let Some(&(u, _)) = call.last() {
                    low[u as usize] = low[u as usize].min(low[v as usize]);
                }
                if low[v as usize] == index[v as usize] {
                    while let Some(w) = stack.pop() {
                        on[w as usize] = false;
                        comp[w as usize] = parts;
                        if w == v {
                            break;
                        }
                    }
                    parts += 1;
                }
            }
        }
    }
    comp
}

// --- Asked from outside ---------------------------------------------------------------------------------------------

/// The map of a world loaded without a window (`query::load`'s scene).
pub fn of_scene(scene: &query::Scene) -> Map {
    let pack = scene.play.edit_pack();
    let seeds = entries(pack, &scene.edits, scene.play.player.loco.position());
    Map::build(&View::of(&scene.play), &scene.edits, pack, &seeds)
}

/// The map of the world a play session is in, its level as `edits` has it (the editor's own, maybe not saved yet).
pub fn of_play(play: &super::Play, edits: &Edits) -> Map {
    let pack = play.edit_pack();
    let seeds = entries(pack, edits, play.player.loco.position());
    Map::build(&View::of(play), edits, pack, &seeds)
}

/// The pieces of world `world` the hero can't get to, the world loaded without a window: for `--level-check` and
/// `--level-solve` (an error's words when it couldn't be loaded).
pub fn unreached_of(world: u32) -> Result<Unreached, String> {
    let scene = query::load(world).map_err(|e| e["error"].as_str().unwrap_or("it couldn't be loaded").to_string())?;
    Ok(of_scene(&scene).unreached())
}

/// Whether the solver and the check would ask where the hero can go: the level has quests, events or conversations.
pub fn asked(edits: &Edits) -> bool {
    edits.pieces.values().any(|p| matches!(p, Piece::Quest(_) | Piece::Event(_) | Piece::Talk(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(text: &str) -> (World, Edits) {
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let mut w = World::test_stage(91000);
        w.apply_edits(&edits);
        (w, edits)
    }

    fn map(text: &str) -> Map {
        let (w, edits) = world(text);
        let seeds = vec![("start".to_string(), edits.start.map_or([0.0; 3], |s| s.at))];
        Map::build(&View::bare(&w), &edits, 91000, &seeds)
    }

    fn lost(m: &Map) -> Vec<u32> {
        m.lost.iter().map(|l| l.need.id).collect()
    }

    #[test]
    fn the_jump_is_the_spec_running_jump() {
        let j = Jump::new();
        assert!((j.height - 3.2028).abs() < 0.01, "{}", j.height);
        assert!((j.distance - 14.0).abs() < 0.5, "{}", j.distance);
        assert_eq!(j.envelope(1.0), Some(j.height));
        assert!(j.envelope(j.distance).is_some_and(|h| h.abs() < 0.05));
        // Lower landings are further.
        assert!(j.down_to(-5.0).unwrap() > j.distance && j.down_to(2.0).unwrap() < j.distance);
        assert_eq!(j.down_to(4.0), None);
    }

    /// The test stage (a floor at 0 everywhere and a wall 50 round) with a sheet of deep water across it from z 10
    /// to 50, and an island of a box 2 high in it at z 30 with a chest on it.
    const ISLAND: &str = "neo-rs level 1
name \"Island\"
start at 0 0 -20
water 1 deep at 0 1 30 size 100 2 40
solid 2 box at 0 0 30 size 8 2 8
chest 3 1023 1 item 40 1 at 0 2 30
add 4 item 41 at 10 0 -10
";

    #[test]
    fn an_island_across_deep_water_is_out_of_reach_and_a_bridge_joins_it() {
        let m = map(ISLAND);
        assert_eq!(lost(&m), vec![3], "{:#?}", m.answers());
        let l = &m.lost[0];
        assert!(l.why.contains("can't be got to"), "{}", l.why);
        assert!(l.fix.contains("bridge"), "{}", l.fix);
        let near = l.nearest.unwrap().0;
        assert!(near[2] < 10.0 && near[2] > 5.0, "the shore: {near:?}");
        // The item on the near side is got to; the whole near side is one place to go round, no traps.
        assert!(m.needs.iter().any(|(n, h)| n.id == 4 && h.is_some()));
        assert!(m.traps.is_empty(), "{:?}", m.traps.iter().map(|t| m.trap_json(t)).collect::<Vec<_>>());
        // A bridge from the shore to the island (1.5 high: a step up from the floor, and one onto the island).
        let m = map(&format!("{ISLAND}solid 5 box at 0 0 18 size 4 1.5 18\n"));
        assert!(lost(&m).is_empty(), "{:#?}", m.answers());
        // A platform sliding from the shore to the island and back.
        let m = map(&format!("{ISLAND}solid 5 box at 0 0 7 size 4 1 4\nmover 6 slide 0 0 18 3 things 5 at 0 0 7\n"));
        assert!(lost(&m).is_empty(), "{:#?}", m.answers());
        assert!(m.links.get("ride").is_some_and(|n| *n > 0), "{:?}", m.links);
    }

    #[test]
    fn a_hidden_thing_only_copied_elsewhere_is_not_needed() {
        // Part 89: item 4 kept under the floor, hidden, and copied at 0 0 5: not needed (its copies are). The same
        // item also shown, or also copied where it stands, is.
        let base = "neo-rs level 1\nstart at 0 0 0\nadd 4 item 41 at 0 -50 0 hide\nevent 9 enter do spawn 4 at 0 0 5 for 5\n";
        let m = map(base);
        assert!(m.needs.iter().all(|(n, _)| n.id != 4) && lost(&m).is_empty(), "{:#?}", m.answers());
        for more in ["event 10 enter do show 4\n", "event 10 enter do spawn 4 for 5\n"] {
            let m = map(&format!("{base}{more}"));
            assert_eq!(lost(&m), vec![4], "{more}: {:#?}", m.answers());
        }
    }

    #[test]
    fn a_gap_he_can_jump_is_crossed_and_a_wide_one_is_not() {
        // A channel of deep water 8 wide: jumped. Then one 20 wide: not.
        let narrow = "neo-rs level 1\nstart at 0 0 0\nwater 1 deep at 0 1 20 size 100 2 8\nchest 2 1023 1 at 0 0 40\n";
        let m = map(narrow);
        assert!(lost(&m).is_empty(), "{:#?}", m.answers());
        assert!(m.links.get("jump").is_some_and(|n| *n > 0));
        let wide = narrow.replace("size 100 2 8", "size 100 2 20");
        let m = map(&wide);
        assert_eq!(lost(&m), vec![2], "{:#?}", m.answers());
    }

    #[test]
    fn a_box_he_can_jump_onto_is_reached_and_a_tall_one_is_not() {
        let text = "neo-rs level 1\nstart at 0 0 0\nsolid 1 box at 20 0 0 size 6 3 6\nadd 2 item 40 at 20 3 0\nsolid 3 box at -20 0 0 size 6 9 6\nadd 4 item 41 at -20 9 0\n";
        let m = map(text);
        assert_eq!(lost(&m), vec![4], "{:#?}", m.answers());
        let l = &m.lost[0];
        assert!(l.why.contains("is 9 above the ground he can get to under it"), "{}", l.why);
        assert!(l.fix.starts_with("lower piece 4 to the ground at") && l.fix.contains("ladder"), "{}", l.fix);
        let to = l.to.unwrap();
        assert!(to[1].abs() < 0.01 && flat(to, [-20.0, 0.0, 0.0]) < 6.5, "{to:?}");
        // A ladder up the tall box's side, its front (+z turned 90 degrees: +x) to the start.
        let m = map(&format!("{text}ladder 5 at -16.75 0 0 turn 90 0 0 size 1.6 10.2 0.5\n"));
        assert!(lost(&m).is_empty(), "{:#?}", m.answers());
        assert!(m.links.get("climb").is_some_and(|n| *n > 0), "{:?}", m.links);
    }

    #[test]
    fn a_well_with_no_way_out_is_a_trap() {
        // Two blocks to jump up (3 high, then 6), and past the second a well: walls 9 high on three sides and the
        // block on the fourth, its floor the stage's. He drops in from the block and can't get back up (6) or over
        // the walls (9); the item in it is got to only there.
        let well = "neo-rs level 1
start at 0 0 0
solid 1 box at 0 0 10 size 10 3 8
solid 2 box at 0 0 20 size 10 6 12
solid 3 box at -6 0 32 size 2 9 12
solid 4 box at 6 0 32 size 2 9 12
solid 5 box at 0 0 39 size 14 9 2
add 6 item 40 at 0 0 32
";
        let m = map(well);
        assert!(m.needs.iter().any(|(n, h)| n.id == 6 && h.is_some()), "the item in the well is got to: {:#?}", m.answers());
        assert!(m.links.get("jump").is_some_and(|n| *n > 0) && m.links.get("drop").is_some_and(|n| *n > 0), "{:?}", m.links);
        assert_eq!(m.traps.len(), 1, "{:#?}", m.answers());
        let t = m.trap_json(&m.traps[0]);
        assert_eq!(t["pieces"], json!([6]), "{t}");
        assert!(t["message"].as_str().unwrap().contains("can't get back out of"), "{t}");
        assert!(matches!(t["in"]["way"].as_str(), Some("drop" | "jump")), "{t}");
        assert!(t["fix"].as_str().unwrap().contains("way back up"), "{t}");
        // A ladder out of it up the block's side (its front facing into the well, +z): no trap.
        let m = map(&format!("{well}ladder 7 at 0 0 26.25 size 1.6 7.2 0.5\n"));
        assert!(m.traps.is_empty(), "{:#?}", m.answers());
    }

    #[test]
    fn the_answers_say_what_is_reached_and_what_is_not() {
        let m = map(ISLAND);
        let a = m.answers();
        assert_eq!(a[0]["reach"], 91000);
        assert_eq!(a[0]["unreached"], json!([3]));
        assert_eq!(a[0]["reached"], json!([4]));
        assert!(a[0]["places"].as_u64().unwrap() > 100);
        assert_eq!(a[1]["problem"], "unreached");
        assert_eq!(a[1]["id"], 3);
        assert_eq!(a[1]["kind"], "chest");
        assert!(a[1]["fix"].is_string() && a[1]["to"].is_array());
        let u = m.unreached();
        assert!(u.get(&3).is_some_and(|(why, fix)| why.starts_with("piece 3 (a chest to open)") && !fix.is_empty()));
        let said = m.said();
        assert!(said.iter().any(|l| l.starts_with("can't get to: piece 3")), "{said:?}");
        // The picture's shades: the shore reached, the island ground he can't get to, the water nothing.
        let (w, _) = world(ISLAND);
        assert_eq!(m.shade(&w, 0.0, 0.0), Some(Shade::Reached));
        assert_eq!(m.shade(&w, 0.0, 30.0), Some(Shade::Unreached));
        assert_eq!(m.shade(&w, 20.0, 30.0), None);
    }
}
