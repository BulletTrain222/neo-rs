//! Put it by something (docs/EDITOR-ROADMAP.md part 79; this build's own tool for AIs, not the game's): a piece placed
//! by where it stands beside other things instead of by its coordinates. In front of, behind, beside (left or right)
//! or on top of a piece or a point; against the nearest wall; in a ring of N round a point; along a path every N
//! units; and turned to face something (a piece, a point, the hero's start, or out, in or along the thing it is put
//! by). Each placement answers with exactly where the piece went and its turn.
//!
//! The ground is the app's (`Ground`: the game's own ground probe, walls and solids as part 68's queries read them, and
//! the catalogue's sizes). A piece that stands on the ground (a character, an item, a model, a chest, a lamp, ...) is
//! set on dry, level-enough ground, its body clear of walls, solids and the level's other pieces; where the spot asked
//! for isn't, it goes to the nearest spot that is and says so (or, `strict`, is refused). A piece that doesn't stand
//! (an event's area, a zone, a camera) keeps its height above the ground.
//!
//! Its sizes are the level's own (a solid's, a door's, an area's `size`), the catalogue's for models and kit scenery
//! (times the piece's scale), and this build's own for the rest (the same footprints part 68's `free` keeps clear of).
//! A piece's front is the way its turn faces (yaw 0 faces +z, 90 faces +x), its left its own +x.
//!
//! `level_ops` takes a placement as an operation's `place` (an `add`, a `move` or a `turn`): the placement is worked out
//! in the batch's order, against the level as the batch has made it so far, and the batch is all or none as ever.

use crate::level_edit::{self as le, Edits, Piece, Shape, Thing};
use crate::level_ops::Failed;

pub type V3 = [f32; 3];

/// The most pieces one placement makes (a ring's or a path's).
pub const MOST: usize = 200;
/// How far a wall is looked for, and how far a free spot may be from the spot asked for, when not given (at least; four
/// times the piece's size when that is more).
pub const REACH: f32 = 20.0;
/// The gap between the two things' sides for `near` and `along ... side`, and between the piece's back and a wall.
pub const GAP: f32 = 1.0;
pub const WALL_GAP: f32 = 0.1;

fn fail(error: impl Into<String>, fix: impl Into<String>) -> Failed {
    Failed { error: error.into(), fix: fix.into() }
}

/// What a piece is placed by or facing: a piece of the level, a point, or the hero's start.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Piece(u32),
    Point(V3),
    Start,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    Behind,
    Left,
    Right,
    Top,
}

impl Side {
    pub fn word(self) -> &'static str {
        match self {
            Side::Front => "front",
            Side::Behind => "behind",
            Side::Left => "left",
            Side::Right => "right",
            Side::Top => "top",
        }
    }
}

/// What a piece is put along: a path piece (the curve the game draws it by) or a list of points (straight between).
#[derive(Clone, Debug, PartialEq)]
pub enum Along {
    Piece(u32),
    Points(Vec<V3>),
}

/// Where it goes.
#[derive(Clone, Debug, PartialEq)]
pub enum How {
    /// Where it is (an added piece: where its own `at` puts it), set on the ground there in a free spot.
    Here,
    /// At a point, on the ground there in a free spot.
    At(V3),
    /// In front of, behind, beside or on top of a piece or a point, `gap` between their sides.
    By { target: Target, side: Side },
    /// Its back against the nearest wall to `from` (the piece's own place when None), looked for within `reach`.
    Wall { from: Option<V3>, reach: f32 },
    /// `count` of it, evenly round `round` at `radius`, the first at `start` degrees (as a yaw: 0 is +z, 90 +x).
    Ring { round: Target, count: usize, radius: f32, start: f32 },
    /// One every `every` units along a path, the first `from` units along it, at most `count`; on its line, or beside
    /// it (`side` Left or Right of the way it runs, `gap` from its edge).
    Along { path: Along, every: f32, from: f32, count: Option<usize>, side: Option<Side> },
}

/// Which way it faces once placed.
#[derive(Clone, Debug, PartialEq)]
pub enum Facing {
    /// Toward a piece, a point or the hero's start.
    Toward(Target),
    /// Away from what it is put by (a ring's middle, the piece it is beside, the wall, the path it is beside).
    Out,
    /// Toward it.
    In,
    /// The way the path (or the ring, as its pieces are counted) runs.
    Along,
    /// The other way.
    Back,
    /// As the piece it is put by faces.
    Same,
}

/// A placement: where, which way it faces, and how strictly.
#[derive(Clone, Debug, PartialEq)]
pub struct Relation {
    pub how: How,
    pub facing: Option<Facing>,
    /// Between the two sides (`near`, `along ... side`), or the piece's back and the wall; None: `GAP` (`WALL_GAP`).
    pub gap: Option<f32>,
    /// How far from the spot asked for a free spot may be; None: `REACH`, or four times its size.
    pub within: Option<f32>,
    /// Refused, not moved, when the spot asked for isn't free.
    pub strict: bool,
    /// For a `move` or a `turn` by a ring or a path: which of its spots (from 0; None: the first).
    pub index: Option<usize>,
}

impl Relation {
    pub fn new(how: How) -> Self {
        Relation { how, facing: None, gap: None, within: None, strict: false, index: None }
    }
}

/// Where a placed piece went.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub id: u32,
    pub at: V3,
    pub turn: V3,
    /// It couldn't stand where it was asked to go: that spot, how far it went from it and why.
    pub moved: Option<Moved>,
    /// On top of this piece.
    pub on: Option<u32>,
    /// What it faces, in words (`out from piece 1`, `toward the start`).
    pub faces: Option<String>,
    /// The wall its back is against, in words.
    pub against: Option<String>,
    /// Whether the hero can get to it from where he comes into the world (part 74's map, the caller's `Ground`; None:
    /// not known, or it is on top of a piece or doesn't stand).
    pub reaches: Option<bool>,
    /// What was taken for granted (a size the catalogue hasn't).
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub wanted: V3,
    pub distance: f32,
    pub why: String,
}

/// A wall found near a point: the point on it nearest, the level unit direction out of it (toward the point asked
/// from), and what it is in words.
#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    pub at: V3,
    pub out: [f32; 2],
    pub what: String,
}

/// The world a placement reads: the app's ground, walls and catalogue.
pub trait Ground {
    /// The floor a thing near `near_y` at (x, z) stands on (the highest at or a little above it, else the top one).
    fn floor(&mut self, x: f32, z: f32, near_y: f32) -> Option<f32>;
    /// Whether a thing `size` across stands at (x, z) (its feet on the floor found from `near_y`): on dry, level-enough
    /// ground, its body clear of the world's walls, solids and placed objects and of `edits`'s pieces that take room.
    /// Ok: its feet; Err: why not.
    fn stand(&mut self, edits: &Edits, x: f32, z: f32, near_y: f32, size: f32) -> Result<V3, String>;
    /// The nearest wall to `p` within `reach` (the world's: a land's walls, solids, placed objects, a cliff).
    fn wall(&mut self, edits: &Edits, p: V3, reach: f32) -> Option<Wall>;
    /// A model's or a kit scenery piece's size from the catalogue (width, height, depth at scale 1).
    fn catalog_size(&mut self, thing: &Thing) -> Option<V3>;
    /// Whether the hero can get to `p` from where he comes into the world (docs/EDITOR-ROADMAP.md part 74's map; None:
    /// not known).
    fn reaches(&mut self, _edits: &Edits, _p: V3) -> Option<bool> {
        None
    }
}

/// A Ground with nothing in it (the tests', and the operations run with no world).
pub struct NoGround;

impl Ground for NoGround {
    fn floor(&mut self, _: f32, _: f32, _: f32) -> Option<f32> {
        None
    }
    fn stand(&mut self, _: &Edits, _: f32, _: f32, _: f32, _: f32) -> Result<V3, String> {
        Err("no world is loaded".into())
    }
    fn wall(&mut self, _: &Edits, _: V3, _: f32) -> Option<Wall> {
        None
    }
    fn catalog_size(&mut self, _: &Thing) -> Option<V3> {
        None
    }
}

// --- Sizes ------------------------------------------------------------------------------------------------------------

/// A piece's size (width x, height y, depth z, in its own frame before its turn), and a note when it was taken for
/// granted: the level's own size for solids, areas, doors and puzzle pieces; the catalogue's for a model or kit scenery
/// (times its scale); this build's own for the rest, the footprints part 68's `free` keeps clear of.
pub fn piece_size(p: &Piece, g: &mut dyn Ground) -> (V3, Option<String>) {
    let pl = p.place();
    let scaled = |s: V3| [s[0] * pl.size[0].abs(), s[1] * pl.size[1].abs(), s[2] * pl.size[2].abs()];
    let own = [pl.size[0].abs(), pl.size[1].abs(), pl.size[2].abs()];
    let size = match p {
        Piece::Added(a) => match a.thing {
            Thing::Character { .. } => scaled([2.4, 3.5, 2.4]),
            Thing::Item { .. } => scaled([1.0, 1.0, 1.0]),
            Thing::Model { pack, object } => match g.catalog_size(&a.thing) {
                Some(s) => scaled(s),
                None => return (scaled([2.0; 3]), Some(format!("model {pack} {object}'s size isn't in the catalogue kept beside the levels (--level-catalog makes it): taken as 2 by 2 by 2"))),
            },
            Thing::Scenery { pack, tree, leaf, piece } => match g.catalog_size(&a.thing) {
                Some(s) => scaled(s),
                None => return (scaled([2.0; 3]), Some(format!("scenery {pack} {tree} {leaf} {piece}'s size isn't in the catalogue's kits: taken as 2 by 2 by 2"))),
            },
            Thing::SceneryNear { radius, .. } => [2.0 * radius, 2.0 * radius, 2.0 * radius],
        },
        Piece::Chest(_) => [3.0, 2.0, 3.0],
        Piece::Save(_) => [3.0, 1.0, 3.0],
        Piece::Breakable(_) | Piece::Dig(_) => [2.0, 2.0, 2.0],
        Piece::Book(b) => [b.place.size[0].abs(), b.place.size[1].abs(), b.place.size[0].abs()],
        Piece::Sign(_) => [1.5, 2.5, 1.5],
        Piece::Lamp(_) => [1.0, 1.0, 1.0],
        Piece::Boss(_) => [4.0, 4.0, 4.0],
        Piece::Point(_) => [1.0, 0.0, 1.0],
        Piece::Path(x) => [x.width, 0.0, x.width],
        _ => own,
    };
    (size, None)
}

/// Whether a piece stands on the ground and is placed clear of what is there (its body takes room); else it is only
/// kept at its height above the ground.
pub fn stands(p: &Piece) -> bool {
    match p {
        Piece::Added(a) => !matches!(a.thing, Thing::SceneryNear { .. }),
        _ => matches!(p, Piece::Solid(_) | Piece::Chest(_) | Piece::Save(_) | Piece::Breakable(_) | Piece::Book(_) | Piece::Dig(_) | Piece::Sign(_) | Piece::Lamp(_) | Piece::Boss(_) | Piece::Door(_) | Piece::Puzzle(_) | Piece::Point(_)),
    }
}

/// A piece whose footprint is the rectangle of its size (turned with it), not a circle round its place.
fn boxed(p: &Piece) -> bool {
    matches!(p, Piece::Solid(s) if s.shape != Shape::Cylinder) || matches!(p, Piece::Door(_) | Piece::Puzzle(_) | Piece::Climb(_))
}

/// A piece of the level that takes room (others are kept clear of it): what stands, and climbing pieces.
fn takes_room(p: &Piece) -> bool {
    (stands(p) && !matches!(p, Piece::Point(_))) || matches!(p, Piece::Climb(_))
}

/// How wide a thing is for the clear-ground test: a box-shaped piece's narrower side (a door's depth, a wall's
/// thickness), anything else's wider one.
fn standing_size(p: &Piece, size: V3) -> f32 {
    let (lo, hi) = (size[0].min(size[2]), size[0].max(size[2]));
    (if boxed(p) { lo } else { hi }).max(0.25)
}

// --- Small geometry ---------------------------------------------------------------------------------------------------

fn yaw_dir(yaw: f32) -> [f32; 2] {
    let r = yaw.to_radians();
    [r.sin(), r.cos()]
}

/// The yaw (degrees, -180 to 180) that faces along (dx, dz); None for no direction.
pub fn yaw_of(dx: f32, dz: f32) -> Option<f32> {
    (dx.hypot(dz) > 1e-5).then(|| tidy_angle(dx.atan2(dz).to_degrees()))
}

fn tidy_angle(a: f32) -> f32 {
    let a = (a + 180.0).rem_euclid(360.0) - 180.0;
    let a = (a * 100.0).round() / 100.0;
    if a <= -180.0 { 180.0 } else if a == 0.0 { 0.0 } else { a }
}

fn r2(v: f32) -> f32 {
    let x = (v * 100.0).round() / 100.0;
    if x == 0.0 { 0.0 } else { x }
}

fn unit(d: [f32; 2]) -> Option<[f32; 2]> {
    let l = d[0].hypot(d[1]);
    (l > 1e-6).then(|| [d[0] / l, d[1] / l])
}

fn words(p: V3) -> String {
    format!("{} {} {}", r2(p[0]), r2(p[1]), r2(p[2]))
}

// --- What a placement names -------------------------------------------------------------------------------------------

/// A target's place: where it stands, its yaw, its size, its id, and how it is said.
struct Seen {
    at: V3,
    yaw: f32,
    size: V3,
    id: Option<u32>,
    said: String,
    /// Its size taken for granted, said.
    note: Option<String>,
}

fn seen(e: &Edits, t: &Target, me: u32, g: &mut dyn Ground) -> Result<Seen, Failed> {
    match t {
        Target::Piece(id) if *id == me => Err(fail(format!("piece {me} can't be put by itself"), "name another piece (or a point [x, y, z])")),
        Target::Piece(id) => {
            let p = e.pieces.get(id).ok_or_else(|| fail(format!("there is no piece {id} to put it by"), format!("name a piece the world has (its file's lines start with their kind and id; the next free id is {})", e.next_id())))?;
            if matches!(p, Piece::Talk(_) | Piece::Quest(_)) {
                return Err(fail(format!("piece {id} is a {}: it has no place in the world", le::piece_word(p)), "name a piece that stands somewhere (a character, a model, a point, ...)"));
            }
            let pl = p.place();
            let (size, note) = piece_size(p, g);
            Ok(Seen { at: pl.at, yaw: pl.turn[0], size, id: Some(*id), said: format!("piece {id} ({})", le::piece_word(p)), note })
        }
        Target::Point(q) => Ok(Seen { at: *q, yaw: 0.0, size: [0.0; 3], id: None, said: format!("the point {}", words(*q)), note: None }),
        Target::Start => {
            let s = e.start.unwrap_or_default();
            Ok(Seen { at: s.at, yaw: s.turn[0], size: [0.0; 3], id: None, said: "the hero's start".into(), note: None })
        }
    }
}

/// Where "out" points from at a spot: away from a point, or one way.
#[derive(Clone, Copy, Debug)]
enum Out {
    From(V3),
    Way([f32; 2]),
}

/// A spot asked for, before the ground has its say: where (y the height its floor is looked for from), and what its
/// facing words mean there.
#[derive(Clone, Debug)]
struct Spot {
    at: V3,
    out: Option<(Out, String)>,
    along: Option<[f32; 2]>,
    same: Option<(f32, String)>,
    on: Option<(u32, f32)>,
    against: Option<String>,
    /// What was taken for granted about what it is put by.
    notes: Vec<String>,
}

impl Spot {
    fn plain(at: V3) -> Self {
        Spot { at, out: None, along: None, same: None, on: None, against: None, notes: Vec::new() }
    }
}

/// The nearest side of the level's own solids to `p` within `reach` (the world may not have them yet: a batch's): a
/// box's, ramp's or steps' footprint rectangle, a cylinder's circle, standing above the ground at `p`.
fn solid_wall(e: &Edits, p: V3, reach: f32) -> Option<(f32, Wall)> {
    let mut best: Option<(f32, Wall)> = None;
    for (&id, piece) in &e.pieces {
        let Piece::Solid(s) = piece else { continue };
        let pl = s.place;
        let [w, h, d] = [pl.size[0].abs(), pl.size[1].abs(), pl.size[2].abs()];
        if pl.at[1] > p[1] + 2.0 || pl.at[1] + h < p[1] + 0.25 {
            continue;
        }
        let q = if s.shape == Shape::Cylinder {
            let r = 0.5 * w.max(d);
            let (dx, dz) = (p[0] - pl.at[0], p[2] - pl.at[2]);
            let l = dx.hypot(dz);
            if l <= r {
                continue;
            }
            [pl.at[0] + dx / l * r, p[1], pl.at[2] + dz / l * r]
        } else {
            let l = pl.local(p);
            if l[0].abs() < 0.5 * w && l[2].abs() < 0.5 * d {
                continue;
            }
            let c = pl.point([l[0].clamp(-0.5 * w, 0.5 * w), 0.0, l[2].clamp(-0.5 * d, 0.5 * d)]);
            [c[0], p[1], c[2]]
        };
        let dist = (p[0] - q[0]).hypot(p[2] - q[2]);
        let Some(out) = unit([p[0] - q[0], p[2] - q[2]]) else { continue };
        if dist <= reach && best.as_ref().is_none_or(|b| dist < b.0) {
            best = Some((dist, Wall { at: q, out, what: format!("piece {id} ({})", le::piece_word(piece)) }));
        }
    }
    best
}

/// The points of what a piece is put along, in the world, and its half width (a path's).
fn along_points(e: &Edits, a: &Along) -> Result<(Vec<V3>, f32), Failed> {
    match a {
        Along::Points(p) if p.len() >= 2 => Ok((p.clone(), 0.0)),
        Along::Points(_) => Err(fail("along needs at least two points", "give \"along\": [[x, y, z], [x, y, z], ...] or a path piece's id")),
        Along::Piece(id) => match e.pieces.get(id) {
            Some(Piece::Path(x)) if x.points.len() >= 2 => Ok((x.curve(0.25), 0.5 * x.width)),
            Some(Piece::Path(_)) => Err(fail(format!("path {id} has fewer than two points"), "give the path its points first")),
            Some(p) => Err(fail(format!("piece {id} is {} {}, not a path", if le::piece_word(p).starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }, le::piece_word(p)), "give a path piece's id, or a list of points [[x, y, z], ...]")),
            None => Err(fail(format!("there is no piece {id} to put things along"), "give a path piece's id, or a list of points [[x, y, z], ...]")),
        },
    }
}

/// The spots a placement asks for (one, or a ring's or a path's), for piece `me` of size `size` standing at `here`.
fn spots(e: &Edits, me: u32, size: V3, here: V3, rel: &Relation, g: &mut dyn Ground) -> Result<Vec<Spot>, Failed> {
    let radius_me = 0.5 * size[0].max(size[2]);
    // Its depth along a line it faces down (its back to a wall, its front to the piece it is by), else its widest.
    let facing_line = matches!(rel.facing, None | Some(Facing::Out | Facing::In));
    let half_depth = if facing_line { 0.5 * size[2] } else { radius_me };
    let gap = |default: f32| rel.gap.unwrap_or(default).max(0.0);
    Ok(match &rel.how {
        How::Here => vec![Spot::plain(here)],
        How::At(p) => vec![Spot::plain(*p)],
        How::By { target, side } => {
            let t = seen(e, target, me, g)?;
            let f = yaw_dir(t.yaw);
            let left = [f[1], -f[0]];
            let mut s = match side {
                Side::Top => {
                    let top = t.at[1] + t.size[1];
                    Spot { on: t.id.map(|id| (id, top)), ..Spot::plain([t.at[0], top, t.at[2]]) }
                }
                _ => {
                    let (dir, half) = match side {
                        Side::Front => (f, 0.5 * t.size[2]),
                        Side::Behind => ([-f[0], -f[1]], 0.5 * t.size[2]),
                        Side::Left => (left, 0.5 * t.size[0]),
                        _ => ([-left[0], -left[1]], 0.5 * t.size[0]),
                    };
                    // Its side toward the target: its depth when it faces along the line, else its widest.
                    let mine = if facing_line || matches!(rel.facing, Some(Facing::Toward(ref x)) if x == target) { 0.5 * size[2] } else { radius_me };
                    let off = half + gap(GAP) + mine;
                    Spot::plain([t.at[0] + dir[0] * off, t.at[1], t.at[2] + dir[1] * off])
                }
            };
            s.out = Some((Out::From(t.at), t.said.clone()));
            s.same = Some((t.yaw, t.said));
            s.notes.extend(t.note);
            vec![s]
        }
        How::Wall { from, reach } => {
            let p = from.unwrap_or(here);
            let world = g.wall(e, p, *reach);
            let own = solid_wall(e, p, *reach);
            let d = |w: &Wall| (p[0] - w.at[0]).hypot(p[2] - w.at[2]);
            // The level's own solid's side when it is the nearest (or about as near as the world's: the world's lines
            // find the same side, less exactly).
            let wall = match (world, own) {
                (Some(a), Some((db, b))) => {
                    if db <= d(&a) + 0.25 {
                        b
                    } else {
                        a
                    }
                }
                (Some(a), None) => a,
                (None, Some((_, b))) => b,
                (None, None) => {
                    return Err(fail(
                        format!("there is no wall within {reach} of {}", words(p)),
                        "put it nearer a wall (\"wall\": [x, y, z] from a point by one), or look further (\"reach\": R)",
                    ));
                }
            };
            let off = half_depth + gap(WALL_GAP);
            let mut s = Spot::plain([wall.at[0] + wall.out[0] * off, p[1], wall.at[2] + wall.out[1] * off]);
            s.out = Some((Out::Way(wall.out), wall.what.clone()));
            s.against = Some(wall.what);
            vec![s]
        }
        How::Ring { round, count, radius, start } => {
            let t = seen(e, round, me, g)?;
            (0..*count)
                .map(|k| {
                    let a = start + 360.0 * k as f32 / *count as f32;
                    let d = yaw_dir(a);
                    let mut s = Spot::plain([t.at[0] + d[0] * radius, t.at[1], t.at[2] + d[1] * radius]);
                    s.out = Some((Out::From(t.at), format!("the middle of the ring ({})", t.said)));
                    s.along = Some([d[1], -d[0]]);
                    s.same = Some((t.yaw, t.said.clone()));
                    s
                })
                .collect()
        }
        How::Along { path, every, from, count, side } => {
            let (pts, half_width) = along_points(e, path)?;
            let mut out = Vec::new();
            let mut s_at = *from;
            let mut walked = 0.0;
            let mut seg = 0;
            while seg + 1 < pts.len() && count.is_none_or(|c| out.len() < c) {
                let (a, b) = (pts[seg], pts[seg + 1]);
                let l = (b[0] - a[0]).hypot(b[2] - a[2]);
                if walked + l + 1e-3 < s_at || l < 1e-6 {
                    walked += l;
                    seg += 1;
                    continue;
                }
                let t = ((s_at - walked) / l).clamp(0.0, 1.0);
                let q = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])];
                let dir = [(b[0] - a[0]) / l, (b[2] - a[2]) / l];
                let left = [dir[1], -dir[0]];
                let mut s = Spot::plain(q);
                s.along = Some(dir);
                match side {
                    Some(sd @ (Side::Left | Side::Right)) => {
                        let w = if *sd == Side::Left { left } else { [-left[0], -left[1]] };
                        let off = half_width + gap(GAP) + if facing_line { 0.5 * size[2] } else { radius_me };
                        s.at = [q[0] + w[0] * off, q[1], q[2] + w[1] * off];
                        s.out = Some((Out::Way(w), "the path".into()));
                    }
                    Some(other) => return Err(fail(format!("beside a path is left or right of it, not {}", other.word()), "give \"side\": \"left\" or \"right\" (the way the path runs), or leave it out for on its line")),
                    None => {}
                }
                out.push(s);
                if out.len() > MOST {
                    return Err(fail(format!("every {every} along it makes more than {MOST} pieces"), "give a bigger \"every\", or \"count\""));
                }
                s_at += every;
            }
            if out.is_empty() {
                return Err(fail(format!("the path is shorter than {from}: nothing goes along it"), "give a smaller \"from\" (0 is its start)"));
            }
            out
        }
    })
}

/// The yaw a spot's facing gives at the place the piece went, and how it is said; None: keep its turn.
fn facing_yaw(e: &Edits, me: u32, f: &Facing, s: &Spot, at: V3, g: &mut dyn Ground) -> Result<(f32, String), Failed> {
    let toward = |q: V3, said: String, flip: bool| -> Result<(f32, String), Failed> {
        let (dx, dz) = if flip { (at[0] - q[0], at[2] - q[2]) } else { (q[0] - at[0], q[2] - at[2]) };
        yaw_of(dx, dz).map(|y| (y, said)).ok_or_else(|| fail("it is where the thing it should face is", "put it beside the thing, or face something else"))
    };
    let need = |what: &str| fail(format!("facing {what} needs something it is put by"), "use it with near, wall, ring or along ... side; or face a piece, a point or the start (\"facing\": ID, [x, y, z] or \"start\")");
    match f {
        Facing::Toward(t) => {
            let seen = seen(e, t, me, g)?;
            toward(seen.at, format!("toward {}", seen.said), false)
        }
        Facing::Out | Facing::In => {
            let (o, said) = s.out.as_ref().ok_or_else(|| need(if *f == Facing::Out { "out" } else { "in" }))?;
            let flip = *f == Facing::In;
            match *o {
                Out::From(c) => toward(c, format!("{} {said}", if flip { "toward" } else { "out from" }), !flip),
                Out::Way(w) => {
                    let w = if flip { [-w[0], -w[1]] } else { w };
                    Ok((yaw_of(w[0], w[1]).unwrap_or(0.0), format!("{} {said}", if flip { "toward" } else { "away from" })))
                }
            }
        }
        Facing::Along | Facing::Back => {
            let d = s.along.ok_or_else(|| fail("facing along (or back) needs a path or a ring", "use it with along or ring, or face something (\"facing\": ID)"))?;
            let d = if *f == Facing::Back { [-d[0], -d[1]] } else { d };
            Ok((yaw_of(d[0], d[1]).unwrap_or(0.0), format!("{} the way it runs", if *f == Facing::Back { "against" } else { "along" })))
        }
        Facing::Same => {
            let (y, said) = s.same.clone().ok_or_else(|| need("the same way"))?;
            Ok((tidy_angle(y), format!("the same way as {said}")))
        }
    }
}

/// Another piece of the level in the way of a body `r` round, `h` tall, with its feet at `p` (`room`: the pieces that
/// take room, each with its footprint).
fn in_the_way(room: &[(u32, &Piece, V3)], p: V3, r: f32, h: f32) -> Option<String> {
    for (id, piece, size) in room {
        let pl = piece.place();
        let (lo, hi) = (pl.at[1], pl.at[1] + size[1].max(0.5));
        if hi < p[1] + 0.05 || lo > p[1] + h.max(0.5) - 0.05 {
            continue;
        }
        let hit = if boxed(piece) {
            let l = pl.local(p);
            let (dx, dz) = ((l[0].abs() - 0.5 * size[0]).max(0.0), (l[2].abs() - 0.5 * size[2]).max(0.0));
            dx.hypot(dz) < r - 1e-3
        } else {
            (pl.at[0] - p[0]).hypot(pl.at[2] - p[2]) < r + 0.5 * size[0].max(size[2]) - 1e-3
        };
        if hit {
            return Some(format!("piece {id} ({}) is there", le::piece_word(piece)));
        }
    }
    None
}

/// Piece `id` set at a spot: on the ground and clear (moved to the nearest spot that is, unless strict), turned as its
/// facing says, its place rounded to a hundredth.
fn settle(e: &mut Edits, id: u32, s: &Spot, rel: &Relation, g: &mut dyn Ground) -> Result<Placed, Failed> {
    let piece = e.pieces.get(&id).cloned().ok_or_else(|| fail(format!("there is no piece {id}"), "add it first"))?;
    let (size, note) = piece_size(&piece, g);
    let mut placed = Placed { id, notes: note.into_iter().chain(s.notes.iter().cloned()).collect(), against: s.against.clone(), ..Placed::default() };
    let mut others = e.clone();
    others.pieces.remove(&id);
    let at = if let Some((on, top)) = s.on {
        placed.on = Some(on);
        [s.at[0], top, s.at[2]]
    } else if stands(&piece) {
        let width = standing_size(&piece, size);
        let sizes: Vec<(u32, Piece, V3)> = others.pieces.iter().filter(|(_, p)| takes_room(p)).map(|(&k, p)| (k, p.clone(), piece_size(p, g).0)).collect();
        let room: Vec<(u32, &Piece, V3)> = sizes.iter().map(|(k, p, sz)| (*k, p, *sz)).collect();
        let try_at = |x: f32, z: f32, g: &mut dyn Ground| -> Result<V3, String> {
            let feet = g.stand(&others, x, z, s.at[1], width)?;
            match in_the_way(&room, feet, 0.5 * width, size[1]) {
                Some(why) => Err(why),
                None => Ok(feet),
            }
        };
        match try_at(s.at[0], s.at[2], g) {
            Ok(feet) => feet,
            Err(why) => {
                let wanted = [s.at[0], g.floor(s.at[0], s.at[2], s.at[1]).unwrap_or(s.at[1]), s.at[2]];
                if rel.strict {
                    return Err(fail(format!("piece {id} can't stand at {}: {why}", words(wanted)), "leave out \"strict\" to put it at the nearest spot that is free, or ask for another place"));
                }
                let reach = rel.within.unwrap_or(REACH.max(4.0 * width)).max(0.0);
                let step = (0.25 * width).clamp(0.25, 1.0);
                let n = (reach / step).ceil() as i32;
                let mut ring: Vec<(f32, f32, f32, f32)> = Vec::new();
                for i in -n..=n {
                    for j in -n..=n {
                        let (dx, dz) = (i as f32 * step, j as f32 * step);
                        let d = dx.hypot(dz);
                        if d > 1e-6 && d <= reach + 1e-4 {
                            ring.push((d, dz.atan2(dx), dx, dz));
                        }
                    }
                }
                ring.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
                let found = ring.iter().find_map(|&(d, _, dx, dz)| try_at(s.at[0] + dx, s.at[2] + dz, g).ok().map(|f| (d, f)));
                match found {
                    Some((d, feet)) => {
                        placed.moved = Some(Moved { wanted, distance: d, why });
                        feet
                    }
                    None => {
                        return Err(fail(
                            format!("piece {id} can't stand at {} ({why}), nor anywhere within {reach} of it", words(wanted)),
                            "ask for another place, or look further for a free spot (\"within\": R)",
                        ));
                    }
                }
            }
        }
    } else {
        // Kept at its height above the ground.
        let old = piece.place().at;
        let lift = g.floor(old[0], old[2], old[1]).map_or(0.0, |f| (old[1] - f).max(0.0));
        let y = g.floor(s.at[0], s.at[2], s.at[1]).unwrap_or(s.at[1]);
        [s.at[0], y + lift, s.at[2]]
    };
    let at = [r2(at[0]), r2(at[1]), r2(at[2])];
    let mut turn = piece.place().turn;
    let facing = rel.facing.clone().or_else(|| matches!(rel.how, How::Wall { .. }).then_some(Facing::Out));
    if let Some(f) = facing {
        let (yaw, said) = facing_yaw(e, id, &f, s, at, g)?;
        turn[0] = yaw;
        placed.faces = Some(said);
    }
    turn[0] = tidy_angle(turn[0]);
    if let Some(p) = e.pieces.get_mut(&id) {
        let pl = p.place_mut();
        pl.at = at;
        pl.turn = turn;
    }
    placed.at = at;
    placed.turn = turn;
    if stands(&piece) && placed.on.is_none() {
        placed.reaches = g.reaches(&others, at);
    }
    Ok(placed)
}

/// Piece `id` placed by `rel`. With `copies` (it was just added), a ring or a path puts a copy of it at each of its
/// spots (the copies take the next free ids, and its name); else it goes to spot `rel.index` (the first). The pieces
/// are placed in order, each kept clear of those before it.
pub fn place(e: &mut Edits, id: u32, rel: &Relation, copies: bool, g: &mut dyn Ground) -> Result<Vec<Placed>, Failed> {
    let piece = e.pieces.get(&id).cloned().ok_or_else(|| fail(format!("there is no piece {id} to place"), "use an id the world has"))?;
    if matches!(piece, Piece::Talk(_) | Piece::Quest(_)) {
        return Err(fail(format!("piece {id} is a {}: it has no place in the world to put by something", le::piece_word(&piece)), "place the character it belongs to instead"));
    }
    let (size, _) = piece_size(&piece, g);
    let all = spots(e, id, size, piece.place().at, rel, g)?;
    let chosen: Vec<Spot> = if copies {
        all
    } else {
        let k = rel.index.unwrap_or(0);
        let n = all.len();
        vec![all.into_iter().nth(k).ok_or_else(|| fail(format!("there are {n} spots; {k} is past the last"), format!("give \"index\" from 0 to {}", n.saturating_sub(1))))?]
    };
    if chosen.len() > MOST {
        return Err(fail(format!("that makes {} pieces, more than {MOST}", chosen.len()), "ask for fewer"));
    }
    let mut out = Vec::new();
    for (k, s) in chosen.iter().enumerate() {
        let pid = if k == 0 {
            id
        } else {
            let n = e.next_id();
            e.pieces.insert(n, piece.clone());
            if let Some(name) = e.names.get(&id).cloned() {
                e.names.insert(n, name);
            }
            n
        };
        out.push(settle(e, pid, s, rel, g)?);
    }
    Ok(out)
}

/// Piece `id` turned to face as `rel` says, where it is (a `turn` placed by relation): its facing's out, in, along
/// and same are those of the spot `rel` names (`rel.index` of a ring's or a path's), its place kept.
pub fn face(e: &mut Edits, id: u32, rel: &Relation, g: &mut dyn Ground) -> Result<Placed, Failed> {
    let piece = e.pieces.get(&id).cloned().ok_or_else(|| fail(format!("there is no piece {id} to turn"), "use an id the world has"))?;
    let f = rel.facing.clone().ok_or_else(|| fail("a turn placed by relation needs \"facing\"", "give \"facing\": an id, [x, y, z], \"start\", or out, in, along, back or same with what it is put by"))?;
    let (size, _) = piece_size(&piece, g);
    let at = piece.place().at;
    let all = spots(e, id, size, at, rel, g)?;
    let n = all.len();
    let k = rel.index.unwrap_or(0);
    let s = all.into_iter().nth(k).ok_or_else(|| fail(format!("there are {n} spots; {k} is past the last"), format!("give \"index\" from 0 to {}", n.saturating_sub(1))))?;
    let (yaw, said) = facing_yaw(e, id, &f, &s, at, g)?;
    let mut turn = piece.place().turn;
    turn[0] = yaw;
    if let Some(p) = e.pieces.get_mut(&id) {
        p.place_mut().turn = turn;
    }
    Ok(Placed { id, at, turn, faces: Some(said), ..Placed::default() })
}

/// A placement's piece, said for a message: where it went and its turn, and why it moved.
pub fn said(p: &Placed) -> String {
    let mut s = format!("piece {} at {} turn {}", p.id, words(p.at), r2(p.turn[0]));
    if let Some(on) = p.on {
        s.push_str(&format!(", on top of piece {on}"));
    }
    if let Some(f) = &p.faces {
        s.push_str(&format!(", facing {f}"));
    }
    if let Some(m) = &p.moved {
        s.push_str(&format!(" ({} from {}, which was asked for: {})", r2(m.distance), words(m.wanted), m.why));
    }
    if p.reaches == Some(false) {
        s.push_str(", where the hero can't get to");
    }
    s
}

/// The warning for a piece placed where the hero can't get to (part 74's map said so).
pub fn out_of_reach(p: &Placed) -> String {
    format!("piece {} at {} is where the hero can't get to (--level-reach WORLD, or world_reach, shows where he can)", p.id, words(p.at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_ops::{self as ops, Op};

    /// Synthetic ground: a flat floor at 0 (a raised block of ground at x 30 to 40, 2 high), a pond (x z radius: no dry
    /// ground) and walls (segments from x z to x z), and a catalogue of model sizes.
    struct Flat {
        ponds: Vec<(f32, f32, f32)>,
        walls: Vec<([f32; 2], [f32; 2])>,
        models: Vec<(u32, u32, V3)>,
    }

    impl Flat {
        fn new() -> Self {
            Flat { ponds: vec![(20.0, 0.0, 3.0)], walls: vec![([-10.0, -20.0], [10.0, -20.0])], models: vec![(909, 3, [4.0, 3.0, 6.0])] }
        }

        fn height(&self, x: f32, _z: f32) -> f32 {
            if (30.0..=40.0).contains(&x) { 2.0 } else { 0.0 }
        }

        /// The nearest point of a wall segment to (x, z).
        fn nearest(&self, x: f32, z: f32) -> Option<(f32, [f32; 2])> {
            self.walls
                .iter()
                .map(|(a, b)| {
                    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                    let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
                    let q = [a[0] + t * dx, a[1] + t * dz];
                    ((x - q[0]).hypot(z - q[1]), q)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
        }
    }

    impl Ground for Flat {
        fn floor(&mut self, x: f32, z: f32, _: f32) -> Option<f32> {
            Some(self.height(x, z))
        }
        fn stand(&mut self, edits: &Edits, x: f32, z: f32, _: f32, size: f32) -> Result<V3, String> {
            let r = 0.5 * size;
            if self.ponds.iter().any(|&(px, pz, pr)| (x - px).hypot(z - pz) < pr + r) {
                return Err("water is there".into());
            }
            if self.nearest(x, z).is_some_and(|(d, _)| d < r) {
                return Err("a wall is there".into());
            }
            // The level's characters, as the app's free spot keeps clear of them.
            for (id, p) in &edits.pieces {
                if let Piece::Added(a) = p {
                    if matches!(a.thing, Thing::Character { .. }) && (a.place.at[0] - x).hypot(a.place.at[2] - z) < 1.2 + r {
                        return Err(format!("piece {id} is there"));
                    }
                }
            }
            Ok([x, self.height(x, z), z])
        }
        fn wall(&mut self, _: &Edits, p: V3, reach: f32) -> Option<Wall> {
            let (d, q) = self.nearest(p[0], p[2])?;
            (d <= reach).then(|| Wall { at: [q[0], p[1], q[1]], out: unit([p[0] - q[0], p[2] - q[1]]).unwrap_or([0.0, 1.0]), what: "the test wall".into() })
        }
        fn catalog_size(&mut self, t: &Thing) -> Option<V3> {
            let Thing::Model { pack, object } = *t else { return None };
            self.models.iter().find(|m| m.0 == pack && m.1 == object).map(|m| m.2)
        }
    }

    fn level(text: &str) -> Edits {
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        e
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.02
    }

    fn angle_close(a: f32, b: f32) -> bool {
        let d = (a - b).rem_euclid(360.0);
        d < 0.05 || d > 359.95
    }

    const WELL: &str = "neo-rs level 1
start at 0 0 -15 turn 0 0 0
solid 1 cylinder at 0 0 0 size 3 1.2 3
name 1 \"Well\"
add 2 character 910 3 at 10 0 10 turn 90 0 0
path 3 dirt width 2 at 0 0 30 points 0 0 0 20 0 0
lamp 4 at 0 0 0
chest 5 909 1 at 0 0 -12
add 6 model 909 3 at -20 0 0 turn 180 0 0 size 2 2 2
";

    #[test]
    fn a_ring_goes_round_a_piece_at_its_radius_facing_out_or_in() {
        let mut g = Flat::new();
        for (facing, flip) in [(Facing::Out, 0.0), (Facing::In, 180.0)] {
            let mut e = level(WELL);
            let rel = Relation { facing: Some(facing), ..Relation::new(How::Ring { round: Target::Piece(1), count: 8, radius: 6.0, start: 0.0 }) };
            let placed = place(&mut e, 4, &rel, true, &mut g).unwrap();
            assert_eq!(placed.len(), 8);
            assert_eq!(placed.iter().map(|p| p.id).collect::<Vec<_>>(), [4, 7, 8, 9, 10, 11, 12, 13]);
            for (k, p) in placed.iter().enumerate() {
                assert!(close(p.at[0].hypot(p.at[2]), 6.0) && p.at[1] == 0.0 && p.moved.is_none(), "{p:?}");
                let out = p.at[0].atan2(p.at[2]).to_degrees();
                assert!(angle_close(out, 45.0 * k as f32), "{k}: {p:?}");
                assert!(angle_close(p.turn[0], out + flip), "{k}: {p:?}");
                assert!(matches!(e.pieces.get(&p.id), Some(Piece::Lamp(l)) if l.place.at == p.at && l.place.turn == p.turn));
            }
        }
    }

    #[test]
    fn in_front_behind_beside_and_on_top_go_by_its_front_and_size() {
        let mut g = Flat::new();
        // The character (piece 2) faces +x (turn 90): its front is +x, its left -z. A lamp (1 across, half 0.5) put by
        // it with the default gap of 1: 1.2 + 1 + 0.5 from its middle.
        let e0 = level(WELL);
        for (side, want) in [(Side::Front, [12.7, 0.0, 10.0]), (Side::Behind, [7.3, 0.0, 10.0]), (Side::Left, [10.0, 0.0, 7.3]), (Side::Right, [10.0, 0.0, 12.7]), (Side::Top, [10.0, 3.5, 10.0])] {
            let mut e = e0.clone();
            let p = place(&mut e, 4, &Relation::new(How::By { target: Target::Piece(2), side }), false, &mut g).unwrap().remove(0);
            assert!((0..3).all(|k| close(p.at[k], want[k])), "{side:?}: {p:?}");
            assert_eq!(p.on, (side == Side::Top).then_some(2));
        }
        // Another character in front of it, facing it: its own depth (2.4) and a gap of 2.
        let mut e = level(&format!("{WELL}add 20 character 910 4 at 0 0 20\n"));
        let rel = Relation { facing: Some(Facing::Toward(Target::Piece(2))), gap: Some(2.0), ..Relation::new(How::By { target: Target::Piece(2), side: Side::Front }) };
        let p = place(&mut e, 20, &rel, false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], 10.0 + 1.2 + 2.0 + 1.2) && close(p.at[2], 10.0), "{p:?}");
        assert!(angle_close(p.turn[0], -90.0), "facing it, -x: {p:?}");
        // The catalogue's size: in front of the model (4 by 3 by 6 at scale 2, turned 180: its front is -z) is 6 + 1 +
        // 0.5 from its middle; on top of it, 6 up.
        let mut e = e0.clone();
        let p = place(&mut e, 4, &Relation::new(How::By { target: Target::Piece(6), side: Side::Front }), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], -20.0) && close(p.at[2], -7.5), "{p:?}");
        let mut e = e0.clone();
        let p = place(&mut e, 4, &Relation::new(How::By { target: Target::Piece(6), side: Side::Top }), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[1], 6.0), "{p:?}");
        // A model not in the catalogue: taken as 2 across, and said.
        let mut e = level(&format!("{WELL}add 21 model 1023 9 at 50 0 50\n"));
        let p = place(&mut e, 4, &Relation::new(How::By { target: Target::Piece(21), side: Side::Front }), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[2], 52.5) && p.notes.iter().any(|n| n.contains("model 1023 9")), "{p:?}");
        let p = place(&mut e, 21, &Relation::new(How::At([60.0, 0.0, 60.0])), false, &mut g).unwrap().remove(0);
        assert!(p.notes.iter().any(|n| n.contains("model 1023 9's size isn't in the catalogue")), "{p:?}");
        // A point faces +z; the start faces its own turn.
        let mut e = e0.clone();
        let p = place(&mut e, 4, &Relation { gap: Some(0.0), ..Relation::new(How::By { target: Target::Point([5.0, 0.0, 5.0]), side: Side::Front }) }, false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], 5.0) && close(p.at[2], 5.5), "{p:?}");
        // By itself: refused.
        assert!(place(&mut e.clone(), 4, &Relation::new(How::By { target: Target::Piece(4), side: Side::Front }), false, &mut g).is_err());
    }

    #[test]
    fn against_the_nearest_wall_its_back_to_it_facing_out() {
        let mut g = Flat::new();
        // The chest (3 deep) asked from 0 0 -12: the test wall along z -20 is 8 away; its back 0.1 off it.
        let mut e = level(WELL);
        let p = place(&mut e, 5, &Relation::new(How::Wall { from: None, reach: 20.0 }), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], 0.0) && close(p.at[2], -20.0 + 1.5 + 0.1), "{p:?}");
        assert!(angle_close(p.turn[0], 0.0), "facing out (+z): {p:?}");
        assert_eq!(p.against.as_deref(), Some("the test wall"));
        // Facing in: toward the wall.
        let mut e = level(WELL);
        let rel = Relation { facing: Some(Facing::In), ..Relation::new(How::Wall { from: None, reach: 20.0 }) };
        let p = place(&mut e, 5, &rel, false, &mut g).unwrap().remove(0);
        assert!(angle_close(p.turn[0], 180.0), "{p:?}");
        // A solid box of the level's own, nearer than the wall: its side (the world needn't have it yet).
        let mut e = level(&format!("{WELL}solid 22 box at 10 0 -12 size 4 3 4\n"));
        let p = place(&mut e, 5, &Relation::new(How::Wall { from: Some([4.0, 0.0, -12.0]), reach: 20.0 }), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], 8.0 - 1.5 - 0.1) && close(p.at[2], -12.0), "{p:?}");
        assert!(angle_close(p.turn[0], -90.0), "facing out of the box's west side (-x): {p:?}");
        assert_eq!(p.against.as_deref(), Some("piece 22 (box)"));
        // No wall near.
        let mut e = level(WELL);
        assert!(place(&mut e, 5, &Relation::new(How::Wall { from: Some([100.0, 0.0, 100.0]), reach: 20.0 }), false, &mut g).is_err());
    }

    #[test]
    fn along_a_path_every_n_units_on_it_or_beside_it() {
        let mut g = Flat::new();
        // The path from 0 0 30 to 20 0 30 (its curve: straight), 2 wide. Every 5: at 0, 5, 10, 15, 20 along it.
        let mut e = level(WELL);
        let rel = Relation { facing: Some(Facing::Along), ..Relation::new(How::Along { path: Along::Piece(3), every: 5.0, from: 0.0, count: None, side: None }) };
        let placed = place(&mut e, 4, &rel, true, &mut g).unwrap();
        let xs: Vec<f32> = placed.iter().map(|p| p.at[0]).collect();
        assert_eq!(xs.len(), 5, "{placed:?}");
        for (k, x) in xs.iter().enumerate() {
            assert!(close(*x, 5.0 * k as f32) && close(placed[k].at[2], 30.0), "{placed:?}");
            assert!(angle_close(placed[k].turn[0], 90.0), "along +x: {placed:?}");
        }
        // Beside it on its left (going +x, left is -z): its half width 1, the gap 1 and the lamp's half 0.5 off its
        // line, facing the path; at most 3.
        let mut e = level(WELL);
        let rel = Relation { facing: Some(Facing::In), ..Relation::new(How::Along { path: Along::Piece(3), every: 5.0, from: 2.5, count: Some(3), side: Some(Side::Left) }) };
        let placed = place(&mut e, 4, &rel, true, &mut g).unwrap();
        assert_eq!(placed.len(), 3);
        for (k, p) in placed.iter().enumerate() {
            assert!(close(p.at[0], 2.5 + 5.0 * k as f32) && close(p.at[2], 30.0 - 2.5), "{p:?}");
            assert!(angle_close(p.turn[0], 0.0), "facing the path (+z): {p:?}");
        }
        // Along a list of points, round a corner: every 4 from 0 0 0 to 4 0 0 to 4 0 4.
        let mut e = level(WELL);
        let rel = Relation::new(How::Along { path: Along::Points(vec![[50.0, 0.0, 0.0], [54.0, 0.0, 0.0], [54.0, 0.0, 4.0]]), every: 4.0, from: 0.0, count: None, side: None });
        let at: Vec<V3> = place(&mut e, 4, &rel, true, &mut g).unwrap().iter().map(|p| p.at).collect();
        assert_eq!(at, [[50.0, 0.0, 0.0], [54.0, 0.0, 0.0], [54.0, 0.0, 4.0]]);
        // Not a path.
        assert!(place(&mut level(WELL), 4, &Relation::new(How::Along { path: Along::Piece(2), every: 5.0, from: 0.0, count: None, side: None }), true, &mut g).is_err());
    }

    #[test]
    fn a_spot_in_water_or_in_the_way_moves_to_the_nearest_free_one_and_says_so() {
        let mut g = Flat::new();
        // In the pond (round 20 0, radius 3): out past its edge, the nearest first.
        let mut e = level(WELL);
        let p = place(&mut e, 4, &Relation::new(How::At([20.0, 0.0, 0.0])), false, &mut g).unwrap().remove(0);
        let m = p.moved.clone().expect("moved");
        assert!(m.why.contains("water") && m.wanted == [20.0, 0.0, 0.0], "{p:?}");
        assert!((p.at[0] - 20.0).hypot(p.at[2]) >= 3.5 - 0.01 && m.distance < 3.8, "{p:?}");
        assert!(said(&p).contains("which was asked for: water is there"), "{}", said(&p));
        // Strict: refused.
        let rel = Relation { strict: true, ..Relation::new(How::At([20.0, 0.0, 0.0])) };
        let f = place(&mut level(WELL), 4, &rel, false, &mut g).unwrap_err();
        assert!(f.error.contains("can't stand") && f.fix.contains("strict"), "{f:?}");
        // On a solid box of the batch's own (the world hasn't it): off it.
        let mut e = level(&format!("{WELL}solid 22 box at -40 0 -40 size 4 3 4\n"));
        let p = place(&mut e, 4, &Relation::new(How::At([-40.0, 0.0, -40.0])), false, &mut g).unwrap().remove(0);
        assert!(p.moved.as_ref().is_some_and(|m| m.why.contains("piece 22 (box)")), "{p:?}");
        assert!((p.at[0] + 40.0).abs() >= 2.5 - 0.01 || (p.at[2] + 40.0).abs() >= 2.5 - 0.01, "{p:?}");
        // On the raised ground: its height.
        let mut e = level(WELL);
        let p = place(&mut e, 4, &Relation::new(How::At([35.0, 0.0, 0.0])), false, &mut g).unwrap().remove(0);
        assert_eq!(p.at, [35.0, 2.0, 0.0]);
        // Nowhere free within a small reach.
        let rel = Relation { within: Some(1.0), ..Relation::new(How::At([20.0, 0.0, 0.0])) };
        assert!(place(&mut level(WELL), 4, &rel, false, &mut g).is_err());
        // An event's area isn't kept clear: it keeps its height above the ground.
        let mut e = level(&format!("{WELL}event 23 box at 0 1 50 size 2 2 2 do text \"Hi\"\n"));
        let p = place(&mut e, 23, &Relation::new(How::At([35.0, 0.0, 5.0])), false, &mut g).unwrap().remove(0);
        assert_eq!(p.at, [35.0, 3.0, 5.0]);
    }

    #[test]
    fn facing_the_start_a_point_or_the_same_way() {
        let mut g = Flat::new();
        let mut e = level(WELL);
        let rel = Relation { facing: Some(Facing::Toward(Target::Start)), ..Relation::new(How::At([0.0, 0.0, 15.0])) };
        let p = place(&mut e, 4, &rel, false, &mut g).unwrap().remove(0);
        assert!(angle_close(p.turn[0], 180.0) && p.faces.as_deref() == Some("toward the hero's start"), "{p:?}");
        let rel = Relation { facing: Some(Facing::Same), ..Relation::new(How::By { target: Target::Piece(2), side: Side::Behind }) };
        let p = place(&mut e, 4, &rel, false, &mut g).unwrap().remove(0);
        assert!(angle_close(p.turn[0], 90.0), "{p:?}");
        // Facing along with nothing to run along: refused with what to use.
        let rel = Relation { facing: Some(Facing::Along), ..Relation::new(How::At([0.0, 0.0, 15.0])) };
        assert!(place(&mut e, 4, &rel, false, &mut g).unwrap_err().fix.contains("along or ring"));
        // A move by a ring takes the spot asked for.
        let rel = Relation { index: Some(2), ..Relation::new(How::Ring { round: Target::Point([0.0, 0.0, 0.0]), count: 4, radius: 10.0, start: 0.0 }) };
        let p = place(&mut e, 4, &rel, false, &mut g).unwrap();
        assert_eq!((p.len(), p[0].at), (1, [0.0, 0.0, -10.0]));
        let rel = Relation { index: Some(9), ..rel };
        assert!(place(&mut e, 4, &rel, false, &mut g).is_err());
    }

    #[test]
    fn operations_place_by_relation_all_or_none() {
        let mut g = Flat::new();
        let none = |_: &str, _: &Edits| Vec::new();
        let ring = Relation { facing: Some(Facing::Out), ..Relation::new(How::Ring { round: Target::Piece(1), count: 8, radius: 6.0, start: 0.0 }) };
        let add = Op::AddLine { text: "lamp _ at 0 0 0".into(), id: None };
        let o = ops::run_with(WELL, 91000, true, &[Op::Place { op: Box::new(add.clone()), how: ring.clone() }], &none, Some(&mut g));
        assert!(o.ok, "{:?}", o.answers);
        let d = o.answers[0].as_ref().unwrap();
        assert_eq!((d.id, d.placed.len()), (Some(7), 8));
        assert_eq!(d.line.lines().filter(|l| l.starts_with("lamp ")).count(), 8, "{}", d.line);
        let e = level(&o.text);
        assert_eq!(e.pieces.values().filter(|p| matches!(p, Piece::Lamp(_))).count(), 9);
        assert!(o.text.contains("\nlamp 7 at 0 0 6\n"), "{}", o.text);
        // A move in front of the character, facing it; a turn facing the start.
        let ops_list = [
            Op::Place { op: Box::new(Op::Move { id: 5, to: None, by: None }), how: Relation { facing: Some(Facing::Toward(Target::Piece(2))), ..Relation::new(How::By { target: Target::Piece(2), side: Side::Front }) } },
            Op::Place { op: Box::new(Op::Turn { id: 4, to: [None; 3], by: [0.0; 3] }), how: Relation { facing: Some(Facing::Toward(Target::Start)), ..Relation::new(How::Here) } },
        ];
        let o = ops::run_with(WELL, 91000, true, &ops_list, &none, Some(&mut g));
        assert!(o.ok, "{:?}", o.answers);
        let e = level(&o.text);
        assert!(close(e.pieces[&5].place().at[0], 10.0 + 1.2 + 1.0 + 1.5) && angle_close(e.pieces[&5].place().turn[0], -90.0), "{}", o.text);
        // The turn kept the lamp where it was (at the well's middle) and turned it toward the start (-z).
        assert_eq!(e.pieces[&4].place().at, [0.0, 0.0, 0.0]);
        assert!(angle_close(e.pieces[&4].place().turn[0], 180.0), "{}", o.text);
        // With no ground: refused, the text as it was.
        let o = ops::run(WELL, 91000, true, &[Op::Place { op: Box::new(add.clone()), how: ring.clone() }], &none);
        assert!(!o.ok && o.text == WELL);
        assert!(o.answers[0].as_ref().unwrap_err().error.contains("world"), "{:?}", o.answers);
        // A refused placement refuses the batch: nothing written.
        let o = ops::run_with(WELL, 91000, true, &[Op::Place { op: Box::new(add), how: Relation::new(How::Wall { from: Some([100.0, 0.0, 100.0]), reach: 5.0 }) }], &none, Some(&mut g));
        assert!(!o.ok && o.text == WELL, "{:?}", o.answers);
    }
}
