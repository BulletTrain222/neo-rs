//! Dressed like the game (docs/EDITOR-ROADMAP.md part 126; this build's own tool for AIs, not something of the original
//! game): how a world is dressed, measured; a world of the user's dressed the same way; and a check of how a world
//! looks.
//!
//! - **A style** (`measure`): the things a world stands about its ground (its trees and plants, its lights, its props:
//!   fences, rocks and the rest), each kind with how many there are on each 1000 square units of open ground, how far
//!   each stands from the next of its kind (a small summary of the nearest-neighbour distances), whether they stand in
//!   clumps, scattered or evenly spaced (`spread`, the ratio of the mean nearest-neighbour distance to a random
//!   scatter's), what they stand by (a path, a wall, water, or open ground), the slope under them, and how they are
//!   turned (along the path, square to the wall, square to the world, or at random). The app measures a disc world at
//!   run time from the user's disc (nothing of it is kept in this source) through `Around`.
//! - **Dressing** (`orders`): a style turned into what to put where in a world of the user's: for each kind, as many as
//!   its density gives on the open ground there, shared out between its paths, its houses and plots, its water and the
//!   open ground as the style's things are, in clumps where the style's stand in clumps. The app scatters each order by
//!   part 83's rules and part 79's test of where a thing stands, and writes them through part 67's operations.
//! - **Looks** (`bare`, `dark`, `overlaps`, `even`, `off_ground`): the rules of the looks check: large open patches
//!   with nothing on them, dark patches far from every light, solid things inside each other, rows on a grid that look
//!   placed by a program, and pieces floating over or sunk into the ground.
//!
//! The numbers that say what "near", "bare" and "too even" are are this build's own judgement, kept here as constants.

use crate::level_place::V3;

pub type V2 = [f32; 2];

/// What near means when a thing is measured: within this of a path's middle, of a wall, of water.
pub const NEAR_PATH: f32 = 5.0;
pub const NEAR_WALL: f32 = 4.0;
pub const NEAR_WATER: f32 = 8.0;
/// A thing whose facing is within this many degrees of the path's way (either way) is turned along it; of a wall's
/// face (toward it or away), square to it; of a multiple of 90, square to the world.
pub const ALONG_DEGREES: f32 = 15.0;
pub const WALL_DEGREES: f32 = 20.0;
pub const SQUARE_DEGREES: f32 = 3.0;
/// A style keeps at most this many kinds of each class (the most there are first), each with at least `KIND_LEAST`.
pub const KINDS_EACH: usize = 6;
pub const KIND_LEAST: usize = 2;
/// The most things of one kind read for what they stand by (the rest are like them).
pub const READS_EACH: usize = 300;
/// Spread below this is in clumps; above `EVEN_SPREAD`, evenly spaced.
pub const CLUMPED: f32 = 0.7;
pub const EVEN_SPREAD: f32 = 1.4;
/// The most of one kind a dressing puts down, and of all kinds.
pub const KIND_MOST: usize = 80;
pub const DRESS_MOST: usize = 400;

fn dist2(a: V2, b: V2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The angle between two ways on the ground, either way round (0 to 90 degrees).
fn line_angle(a: V2, b: V2) -> f32 {
    let d = (a[0] * b[0] + a[1] * b[1]).abs() / (a[0].hypot(a[1]) * b[0].hypot(b[1])).max(1e-6);
    d.clamp(0.0, 1.0).acos().to_degrees()
}

/// The way a yaw faces on the ground (0 faces +z, 90 faces +x).
pub fn facing(yaw: f32) -> V2 {
    let a = yaw.to_radians();
    [a.sin(), a.cos()]
}

/// The yaw that faces along (dx, dz), to a hundredth of a degree, from -180 to 180.
pub fn yaw_toward(d: V2) -> f32 {
    let a = d[0].atan2(d[1]).to_degrees();
    let a = (a * 100.0).round() / 100.0;
    if a <= -180.0 { 180.0 } else if a == 0.0 { 0.0 } else { a }
}

// --- What is measured -------------------------------------------------------------------------------------------------

/// The classes of things a world is dressed with. Grass is measured but not dressed with (it covers ground).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    Tree,
    Plant,
    Grass,
    Light,
    Fence,
    Rock,
    Prop,
}

impl Class {
    pub const ALL: [Class; 7] = [Class::Tree, Class::Plant, Class::Grass, Class::Light, Class::Fence, Class::Rock, Class::Prop];

    pub fn word(self) -> &'static str {
        match self {
            Class::Tree => "tree",
            Class::Plant => "plant",
            Class::Grass => "grass",
            Class::Light => "light",
            Class::Fence => "fence",
            Class::Rock => "rock",
            Class::Prop => "prop",
        }
    }

    pub fn from_word(w: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.word() == w)
    }

    /// Whether a world is dressed with it.
    pub fn dresses(self) -> bool {
        self != Class::Grass
    }
}

/// What a kind is, by the numbers a level file adds it with.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// A disc world's foliage (`plants _ world PACK key KEY`).
    Plants { pack: u32, key: u32 },
    /// A disc world's placed object (`model PACK OBJECT`).
    Model { pack: u32, object: u32 },
    /// A piece of a disc world's scenery (`scenery PACK TREE LEAF PIECE`), solid by its box when it is.
    Scenery { pack: u32, tree: u32, leaf: u32, piece: u32, solid: bool },
    /// A light (`lamp` with its colour, strength and radius).
    Lamp { colour: [u8; 3], strength: f32, radius: f32 },
}

/// A kind of thing: what it is, its class, its name in words and its footprint across.
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub class: Class,
    pub what: What,
    pub name: String,
    pub size: f32,
}

/// One thing standing in a world: its kind (an index into the kinds), its foot, and its yaw when it has one of its own
/// (a plant's is the game's random one, scenery has none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub kind: usize,
    pub at: V3,
    pub yaw: Option<f32>,
}

/// What a thing stands by, as the app reads the world.
pub trait Around {
    /// The nearest path within `within` of (x, z) (a route the land's characters walk, or a path of the level): how
    /// far from its middle, and the way it runs there.
    fn path(&mut self, x: f32, z: f32, within: f32) -> Option<(f32, V2)>;
    /// The nearest wall or solid within `within` of the foot (x, y, z): how far, and the way out from it toward the
    /// point.
    fn wall(&mut self, x: f32, y: f32, z: f32, within: f32) -> Option<(f32, V2)>;
    /// Water within `within`: how far.
    fn water(&mut self, x: f32, z: f32, within: f32) -> Option<f32>;
    /// The ground under the foot (the floor nearest under y + 2.5): its height and slope in degrees.
    fn ground(&mut self, x: f32, y: f32, z: f32) -> Option<(f32, f32)>;
}

// --- Summaries --------------------------------------------------------------------------------------------------------

/// The nearest-neighbour distances of a kind in a few numbers: the least, a quarter of the way up, the middle, three
/// quarters, the most, the mean, and how even they are (their spread over their mean: 0 is every one the same).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Spacing {
    pub least: f32,
    pub quarter: f32,
    pub middle: f32,
    pub three_quarters: f32,
    pub most: f32,
    pub mean: f32,
    pub even: f32,
}

/// Each point's distance to its nearest other point (none for fewer than two points).
pub fn nearest(points: &[V2]) -> Vec<f32> {
    if points.len() < 2 {
        return Vec::new();
    }
    // A grid of cells as wide as the points are spread over thinly, each point looked for in rings of cells round it.
    let (lo, hi) = points.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let span = ((hi[0] - lo[0]) * (hi[1] - lo[1])).max(1.0);
    let cell = (span / points.len() as f32).sqrt().max(0.5);
    let key = |p: V2| (((p[0] - lo[0]) / cell).floor() as i32, ((p[1] - lo[1]) / cell).floor() as i32);
    let mut grid: std::collections::HashMap<(i32, i32), Vec<usize>> = std::collections::HashMap::new();
    for (i, p) in points.iter().enumerate() {
        grid.entry(key(*p)).or_default().push(i);
    }
    let reach = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / cell).ceil() as i32 + 1;
    points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let (cx, cz) = key(*p);
            let mut best = f32::INFINITY;
            for r in 0..=reach {
                // Every point within r cells has been seen: one further than r cells' width can't be nearer.
                if best <= (r - 1).max(0) as f32 * cell {
                    break;
                }
                for dx in -r..=r {
                    for dz in -r..=r {
                        if dx.abs() != r && dz.abs() != r {
                            continue;
                        }
                        for &j in grid.get(&(cx + dx, cz + dz)).map_or(&[][..], Vec::as_slice) {
                            if j != i {
                                best = best.min(dist2(*p, points[j]));
                            }
                        }
                    }
                }
            }
            best
        })
        .collect()
}

fn quantile(sorted: &[f32], q: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let at = q * (sorted.len() - 1) as f32;
    let (i, t) = (at.floor() as usize, at.fract());
    let next = sorted.get(i + 1).copied().unwrap_or(sorted[i]);
    sorted[i] + (next - sorted[i]) * t
}

/// The spacing of a set of distances (None for none).
pub fn spacing_of(mut d: Vec<f32>) -> Option<Spacing> {
    d.retain(|v| v.is_finite());
    if d.is_empty() {
        return None;
    }
    d.sort_by(f32::total_cmp);
    let mean = d.iter().sum::<f32>() / d.len() as f32;
    let var = d.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / d.len() as f32;
    Some(Spacing {
        least: d[0],
        quarter: quantile(&d, 0.25),
        middle: quantile(&d, 0.5),
        three_quarters: quantile(&d, 0.75),
        most: d[d.len() - 1],
        mean,
        even: if mean > 1e-6 { var.sqrt() / mean } else { 0.0 },
    })
}

/// How a set of points is spread over `area` square units: the mean nearest-neighbour distance over the mean a random
/// scatter of as many would have (the Clark and Evans ratio: below 1 in clumps, about 1 at random, above 1 evenly
/// spaced). None for fewer than three points or no area.
pub fn spread(points: &[V2], area: f32) -> Option<f32> {
    if points.len() < 3 || area <= 0.0 {
        return None;
    }
    let d = nearest(points);
    let mean = d.iter().sum::<f32>() / d.len() as f32;
    let expected = 0.5 / (points.len() as f32 / area).sqrt();
    Some(mean / expected)
}

/// The words for a spread.
pub fn spread_words(s: Option<f32>) -> &'static str {
    match s {
        None => "too few to say",
        Some(s) if s < CLUMPED => "in clumps",
        Some(s) if s > EVEN_SPREAD => "evenly spaced",
        Some(_) => "scattered",
    }
}

/// The groups a set of points makes when each is joined to every other within `link` (single linkage): each group's
/// points, the biggest first.
pub fn groups(points: &[V2], link: f32) -> Vec<Vec<usize>> {
    let n = points.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], i: usize) -> usize {
        let mut r = i;
        while p[r] != r {
            r = p[r];
        }
        let mut k = i;
        while p[k] != r {
            let next = p[k];
            p[k] = r;
            k = next;
        }
        r
    }
    for i in 0..n {
        for j in i + 1..n {
            if dist2(points[i], points[j]) <= link {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                if a != b {
                    parent[a] = b;
                }
            }
        }
    }
    let mut by: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for i in 0..n {
        let r = root(&mut parent, i);
        by.entry(r).or_default().push(i);
    }
    let mut out: Vec<Vec<usize>> = by.into_values().collect();
    out.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
    out
}

/// How a kind's things group: the clumps of two or more (joined within twice the middle nearest distance), their mean
/// size, how far their things stand from their middles (the middle of those distances), and the share standing alone.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Clumps {
    pub count: usize,
    pub mean: f32,
    pub radius: f32,
    pub alone: f32,
}

pub fn clumps_of(points: &[V2], middle: f32) -> Clumps {
    if points.len() < 2 || middle <= 0.0 {
        return Clumps { alone: if points.is_empty() { 0.0 } else { 1.0 }, ..Clumps::default() };
    }
    let g = groups(points, 2.0 * middle);
    let big: Vec<&Vec<usize>> = g.iter().filter(|c| c.len() >= 2).collect();
    let mut radii = Vec::new();
    for c in &big {
        let m = c.iter().fold([0.0, 0.0], |a, &i| [a[0] + points[i][0], a[1] + points[i][1]]);
        let m = [m[0] / c.len() as f32, m[1] / c.len() as f32];
        radii.extend(c.iter().map(|&i| dist2(points[i], m)));
    }
    radii.sort_by(f32::total_cmp);
    let in_big: usize = big.iter().map(|c| c.len()).sum();
    Clumps {
        count: big.len(),
        mean: if big.is_empty() { 0.0 } else { in_big as f32 / big.len() as f32 },
        radius: quantile(&radii, 0.5),
        alone: (points.len() - in_big) as f32 / points.len() as f32,
    }
}

// --- A style ----------------------------------------------------------------------------------------------------------

/// What a kind's things stand by, as shares of them that add to 1 (each thing counted once: by a path before a wall,
/// a wall before water, water before open ground).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Where {
    pub path: f32,
    pub wall: f32,
    pub water: f32,
    pub open: f32,
}

/// How a kind's things are turned, as shares of those with a facing of their own: along the path they stand by, square
/// to the wall they stand by, square to the world, or none of those (at random).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Turning {
    pub along: f32,
    pub wall: f32,
    pub square: f32,
    pub random: f32,
}

impl Turning {
    /// The way most of them are turned, in a word.
    pub fn word(&self) -> &'static str {
        let best = [(self.along, "along"), (self.wall, "wall"), (self.square, "square"), (self.random, "random")].into_iter().fold((-1.0, "random"), |a, b| if b.0 > a.0 { b } else { a });
        if best.0 < 0.4 { "random" } else { best.1 }
    }
}

/// A kind as a style keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct KindStyle {
    pub kind: Kind,
    pub count: usize,
    /// How many on each 1000 square units of open ground.
    pub per_1000: f32,
    pub apart: Option<Spacing>,
    pub spread: Option<f32>,
    pub clumps: Clumps,
    pub stands: Where,
    /// The slope under them: the middle and the most, in degrees.
    pub slope: [f32; 2],
    /// How they are turned (None: none has a facing of its own).
    pub turn: Option<Turning>,
    /// How high over the ground they are (the middle), for lights.
    pub lift: f32,
}

/// A class as a style sums it up: all its things, kept kinds or not.
#[derive(Clone, Debug, PartialEq)]
pub struct ClassStyle {
    pub class: Class,
    pub count: usize,
    pub kinds: usize,
    pub per_1000: f32,
    pub apart: Option<Spacing>,
    pub spread: Option<f32>,
    pub clumps: Clumps,
    pub stands: Where,
}

/// How a world is dressed.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    /// Square units of open ground (dry, walkable ground in the box round its things), what the densities are of.
    pub area: f32,
    pub bounds: [f32; 4],
    /// The paths its things were measured against: how many, and how long in all.
    pub paths: (usize, f32),
    pub classes: Vec<ClassStyle>,
    pub kinds: Vec<KindStyle>,
    /// The nearest distance between dressing things of any kind (grass left out): what a bare patch is judged by.
    pub dressing: Option<Spacing>,
}

impl Style {
    pub fn class(&self, c: Class) -> Option<&ClassStyle> {
        self.classes.iter().find(|s| s.class == c)
    }
}

/// What each thing stands by and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Read {
    by: usize,
    turn: Option<usize>,
    slope: Option<f32>,
    lift: Option<f32>,
}

fn read_sample(s: &Sample, around: &mut dyn Around) -> Read {
    let [x, y, z] = s.at;
    let path = around.path(x, z, NEAR_PATH);
    let wall = around.wall(x, y, z, NEAR_WALL);
    let by = if path.is_some() {
        0
    } else if wall.is_some() {
        1
    } else if around.water(x, z, NEAR_WATER).is_some() {
        2
    } else {
        3
    };
    let turn = s.yaw.map(|yaw| {
        let f = facing(yaw);
        if path.is_some_and(|(_, way)| line_angle(f, way) <= ALONG_DEGREES) {
            0
        } else if wall.is_some_and(|(_, out)| line_angle(f, out) <= WALL_DEGREES) {
            1
        } else if {
            let r = yaw.rem_euclid(90.0);
            r.min(90.0 - r) <= SQUARE_DEGREES
        } {
            2
        } else {
            3
        }
    });
    let ground = around.ground(x, y, z);
    Read { by, turn, slope: ground.map(|g| g.1), lift: ground.map(|g| y - g.0) }
}

fn where_of(reads: &[&Read]) -> Where {
    let n = reads.len().max(1) as f32;
    let share = |k: usize| reads.iter().filter(|r| r.by == k).count() as f32 / n;
    Where { path: share(0), wall: share(1), water: share(2), open: share(3) }
}

fn turning_of(reads: &[&Read]) -> Option<Turning> {
    let turned: Vec<usize> = reads.iter().filter_map(|r| r.turn).collect();
    if turned.is_empty() {
        return None;
    }
    let n = turned.len() as f32;
    let share = |k: usize| turned.iter().filter(|t| **t == k).count() as f32 / n;
    Some(Turning { along: share(0), wall: share(1), square: share(2), random: share(3) })
}

fn middle(mut v: Vec<f32>) -> f32 {
    v.retain(|x| x.is_finite());
    v.sort_by(f32::total_cmp);
    quantile(&v, 0.5)
}

/// A world's style from its things (`kinds`, and each thing standing: `samples`), its open ground's area, the box it
/// was measured in and its paths, each thing read where it stands through `around`. Only the kinds a world is dressed
/// with that have `KIND_LEAST` or more are kept, at most `KINDS_EACH` of each class, the most there are first; the
/// classes sum up all of theirs.
pub fn measure(kinds: &[Kind], samples: &[Sample], area: f32, bounds: [f32; 4], paths: (usize, f32), around: &mut dyn Around) -> Style {
    // Each dressing thing read where it stands (at most `READS_EACH` of a kind, spread through its list); grass isn't.
    let mut seen: std::collections::HashMap<usize, usize> = Default::default();
    let totals = samples.iter().fold(std::collections::HashMap::<usize, usize>::new(), |mut m, s| {
        *m.entry(s.kind).or_default() += 1;
        m
    });
    let reads: Vec<Option<Read>> = samples
        .iter()
        .map(|s| {
            let k = seen.entry(s.kind).or_default();
            *k += 1;
            let stride = totals[&s.kind].div_ceil(READS_EACH).max(1);
            let dresses = kinds.get(s.kind).is_some_and(|k| k.class.dresses());
            (dresses && (*k - 1) % stride == 0).then(|| read_sample(s, around))
        })
        .collect();
    let area = area.max(1.0);
    let at = |i: usize| [samples[i].at[0], samples[i].at[2]];
    let mut out_kinds = Vec::new();
    let mut classes = Vec::new();
    for class in Class::ALL {
        let members: Vec<usize> = (0..samples.len()).filter(|&i| kinds.get(samples[i].kind).is_some_and(|k| k.class == class)).collect();
        if members.is_empty() {
            continue;
        }
        let pts: Vec<V2> = members.iter().map(|&i| at(i)).collect();
        let apart = spacing_of(nearest(&pts));
        let rs: Vec<&Read> = members.iter().filter_map(|&i| reads[i].as_ref()).collect();
        let mut used: Vec<usize> = members.iter().map(|&i| samples[i].kind).collect();
        used.sort_unstable();
        used.dedup();
        classes.push(ClassStyle {
            class,
            count: members.len(),
            kinds: used.len(),
            per_1000: members.len() as f32 * 1000.0 / area,
            apart,
            spread: spread(&pts, area),
            clumps: clumps_of(&pts, apart.map_or(0.0, |a| a.middle)),
            stands: where_of(&rs),
        });
        // Its kinds, the most first.
        let mut by_kind: Vec<(usize, Vec<usize>)> = used.iter().map(|&k| (k, members.iter().copied().filter(|&i| samples[i].kind == k).collect())).collect();
        by_kind.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
        for (k, list) in by_kind.into_iter().filter(|(_, l)| l.len() >= KIND_LEAST).take(KINDS_EACH) {
            let pts: Vec<V2> = list.iter().map(|&i| at(i)).collect();
            let apart = spacing_of(nearest(&pts));
            let rs: Vec<&Read> = list.iter().filter_map(|&i| reads[i].as_ref()).collect();
            let slopes: Vec<f32> = rs.iter().filter_map(|r| r.slope).collect();
            out_kinds.push(KindStyle {
                kind: kinds[k].clone(),
                count: list.len(),
                per_1000: list.len() as f32 * 1000.0 / area,
                apart,
                spread: spread(&pts, area),
                clumps: clumps_of(&pts, apart.map_or(0.0, |a| a.middle)),
                stands: where_of(&rs),
                slope: [middle(slopes.clone()), slopes.iter().copied().fold(0.0, f32::max)],
                turn: turning_of(&rs),
                lift: middle(rs.iter().filter_map(|r| r.lift).collect()),
            });
        }
    }
    let dressing: Vec<V2> = (0..samples.len()).filter(|&i| kinds.get(samples[i].kind).is_some_and(|k| k.class.dresses())).map(at).collect();
    Style { area, bounds, paths, classes, kinds: out_kinds, dressing: spacing_of(nearest(&dressing)) }
}

// --- Dressing ---------------------------------------------------------------------------------------------------------

/// A house or a plot of the world being dressed: a piece (a room's point, a plot's point), its middle and its half
/// sizes on the ground.
#[derive(Clone, Debug, PartialEq)]
pub struct House {
    pub id: u32,
    pub name: String,
    pub at: V2,
    pub half: V2,
}

/// The world being dressed, as dressing needs it: its open ground's area in the dressed box, its paths (id and
/// length), its houses and plots, and whether it has water.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Target {
    pub area: f32,
    pub paths: Vec<(u32, f32)>,
    pub houses: Vec<House>,
    pub water: bool,
}

/// Where an order's things go.
#[derive(Clone, Debug, PartialEq)]
pub enum Rule {
    /// Beside path ID (within `NEAR_PATH` of its edge, off it).
    Path(u32),
    /// By house or plot K of the target (round it, outside it).
    House(usize),
    /// Within `NEAR_WATER` of water.
    Water,
    /// On the open ground.
    Open,
    /// In `groups` clumps on the open ground, each within `radius` of its middle.
    Clumps { groups: usize, radius: f32 },
}

impl Rule {
    pub fn words(&self, t: &Target) -> String {
        match self {
            Rule::Path(id) => format!("beside path {id}"),
            Rule::House(k) => t.houses.get(*k).map_or_else(|| "by a house".to_string(), |h| format!("by {} (piece {})", h.name, h.id)),
            Rule::Water => "by the water".into(),
            Rule::Open => "on the open ground".into(),
            Rule::Clumps { groups, .. } => format!("in {groups} clumps on the open ground"),
        }
    }
}

/// How an order's things are turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Random,
    /// Along the path they stand by.
    Along,
    /// Their backs to the house they stand by, facing out.
    Out,
    /// Square to the world (a random quarter turn).
    Square,
}

impl Facing {
    pub fn word(self) -> &'static str {
        match self {
            Facing::Random => "random",
            Facing::Along => "along",
            Facing::Out => "out",
            Facing::Square => "square",
        }
    }
}

/// What to put down: `count` of kind `kind` (an index into the style's kinds) where `rule` says, at least `apart`
/// from each other, each `size` across, turned by `facing`, `lift` over the ground.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub kind: usize,
    pub count: usize,
    pub rule: Rule,
    pub apart: f32,
    pub size: f32,
    pub facing: Facing,
    pub lift: f32,
}

/// Shares `n` out by weights, whole numbers that add to `n` (the largest remainders first).
pub fn share_out(n: usize, weights: &[f32]) -> Vec<usize> {
    let total: f32 = weights.iter().filter(|w| **w > 0.0).sum();
    if total <= 0.0 || weights.is_empty() {
        return vec![0; weights.len()];
    }
    let exact: Vec<f32> = weights.iter().map(|w| n as f32 * w.max(0.0) / total).collect();
    let mut out: Vec<usize> = exact.iter().map(|e| e.floor() as usize).collect();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())).then(a.cmp(&b)));
    let mut left = n - out.iter().sum::<usize>();
    for i in order.into_iter().cycle().take(weights.len() * 2) {
        if left == 0 {
            break;
        }
        if weights[i] > 0.0 {
            out[i] += 1;
            left -= 1;
        }
    }
    out
}

/// What dresses `target` in `style`: for each kind the style keeps (grass left out), as many as its density gives on
/// the target's open ground (times `density`; the kinds kept of a class standing in for the whole class's density), at
/// most `KIND_MOST`, shared out as the style's stand (beside its paths
/// by length, by its houses and plots in turn, by its water, on its open ground: what the target hasn't goes to the
/// open ground), the open ground's in clumps when the style's stand in clumps; all of them at most `most` (each kind
/// cut alike). Spaced at least the quarter of the style's nearest distances apart (and their footprint), turned as
/// most of the style's are.
pub fn orders(style: &Style, target: &Target, density: f32, most: usize) -> Vec<Order> {
    // The kinds kept stand in for all of their class: each as many more as its class has of the kinds left out.
    let scale = |c: Class| {
        let kept: f32 = style.kinds.iter().filter(|k| k.kind.class == c).map(|k| k.per_1000).sum();
        style.class(c).map_or(1.0, |cs| if kept > 0.0 { (cs.per_1000 / kept).max(1.0) } else { 1.0 })
    };
    let mut wanted: Vec<(usize, usize)> = style
        .kinds
        .iter()
        .enumerate()
        .filter(|(_, k)| k.kind.class.dresses())
        .map(|(i, k)| (i, ((k.per_1000 * scale(k.kind.class) * target.area / 1000.0 * density.max(0.0)).round() as usize).min(KIND_MOST)))
        .filter(|(_, n)| *n > 0)
        .collect();
    let total: usize = wanted.iter().map(|w| w.1).sum();
    if total > most && total > 0 {
        let f = most as f32 / total as f32;
        for w in &mut wanted {
            w.1 = ((w.1 as f32 * f).floor() as usize).max(1);
        }
    }
    let mut out = Vec::new();
    for (i, n) in wanted {
        let k = &style.kinds[i];
        let s = k.stands;
        let path = if target.paths.is_empty() { 0.0 } else { s.path };
        let wall = if target.houses.is_empty() { 0.0 } else { s.wall };
        let water = if target.water { s.water } else { 0.0 };
        let open = (1.0 - path - wall - water).max(0.0);
        let parts = share_out(n, &[path, wall, water, open]);
        let apart = k.apart.map_or(k.kind.size, |a| a.quarter).max(0.8 * k.kind.size).max(0.5);
        let size = k.kind.size.max(0.3);
        // (A fence whose turn wasn't measured is squared to the world, as a layout's plots and rooms are.)
        let turn = k.turn.map_or(if k.kind.class == Class::Fence { "square" } else { "random" }, |t| t.word());
        let facing = |r: &Rule| match (turn, r) {
            (_, _) if matches!(k.kind.what, What::Plants { .. }) => Facing::Random,
            ("along", Rule::Path(_)) => Facing::Along,
            ("wall", Rule::House(_)) => Facing::Out,
            ("square", _) => Facing::Square,
            _ => Facing::Random,
        };
        let mut push = |count: usize, rule: Rule| {
            if count > 0 {
                let f = facing(&rule);
                out.push(Order { kind: i, count, rule, apart, size, facing: f, lift: if k.kind.class == Class::Light { k.lift.max(0.0) } else { 0.0 } });
            }
        };
        let lengths: Vec<f32> = target.paths.iter().map(|p| p.1).collect();
        for (p, c) in target.paths.iter().zip(share_out(parts[0], &lengths)) {
            push(c, Rule::Path(p.0));
        }
        let houses = vec![1.0; target.houses.len()];
        for (h, c) in share_out(parts[1], &houses).into_iter().enumerate() {
            push(c, Rule::House(h));
        }
        push(parts[2], Rule::Water);
        let clumped = k.spread.is_some_and(|s| s < CLUMPED) && k.clumps.count >= 2 && k.clumps.mean >= 2.5;
        if clumped && parts[3] >= 3 {
            let groups = ((parts[3] as f32 / k.clumps.mean).round() as usize).clamp(1, parts[3]);
            push(parts[3], Rule::Clumps { groups, radius: k.clumps.radius.max(1.5 * apart) });
        } else {
            push(parts[3], Rule::Open);
        }
    }
    out
}

// --- The looks check --------------------------------------------------------------------------------------------------

/// Open ground on a grid: cells `cell` across from `origin` (x, z of the first cell's corner), `w` by `h`, each open
/// (dry ground a thing could stand on, not in a house or a plot) or not.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenGrid {
    pub origin: V2,
    pub cell: f32,
    pub w: usize,
    pub h: usize,
    pub open: Vec<bool>,
}

impl OpenGrid {
    pub fn middle(&self, i: usize, j: usize) -> V2 {
        [self.origin[0] + (i as f32 + 0.5) * self.cell, self.origin[1] + (j as f32 + 0.5) * self.cell]
    }

    /// The open ground's area.
    pub fn area(&self) -> f32 {
        self.open.iter().filter(|o| **o).count() as f32 * self.cell * self.cell
    }
}

/// A patch the looks check found: its cells' box (x0, z0, x1, z1), its area, and the open cell nearest its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub bounds: [f32; 4],
    pub area: f32,
    pub at: V2,
}

/// The joined patches (side by side) of the grid's open cells that `far` says are far from everything, each of `least`
/// square units or more, the biggest first.
fn patches(g: &OpenGrid, far: &dyn Fn(V2) -> bool, least: f32) -> Vec<Patch> {
    let n = g.w * g.h;
    let marked: Vec<bool> = (0..n).map(|k| g.open[k] && far(g.middle(k % g.w, k / g.w))).collect();
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    for start in 0..n {
        if !marked[start] || seen[start] {
            continue;
        }
        let mut cells = vec![start];
        seen[start] = true;
        let mut k = 0;
        while k < cells.len() {
            let c = cells[k];
            k += 1;
            let (i, j) = (c % g.w, c / g.w);
            let mut next = Vec::with_capacity(4);
            if i > 0 {
                next.push(c - 1);
            }
            if i + 1 < g.w {
                next.push(c + 1);
            }
            if j > 0 {
                next.push(c - g.w);
            }
            if j + 1 < g.h {
                next.push(c + g.w);
            }
            for d in next {
                if marked[d] && !seen[d] {
                    seen[d] = true;
                    cells.push(d);
                }
            }
        }
        let area = cells.len() as f32 * g.cell * g.cell;
        if area < least {
            continue;
        }
        let mids: Vec<V2> = cells.iter().map(|&c| g.middle(c % g.w, c / g.w)).collect();
        let m = mids.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]);
        let m = [m[0] / mids.len() as f32, m[1] / mids.len() as f32];
        let at = *mids.iter().min_by(|a, b| dist2(**a, m).total_cmp(&dist2(**b, m))).unwrap_or(&m);
        let half = 0.5 * g.cell;
        let bounds = mids.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0] - half), b[1].min(p[1] - half), b[2].max(p[0] + half), b[3].max(p[1] + half)]);
        out.push(Patch { bounds, area, at });
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

/// Bare patches: open ground farther than `gap` from every thing (`things`: the places of the world's pieces, its
/// plants and the points along its paths), joined, each of `least` square units or more.
pub fn bare(g: &OpenGrid, things: &[V2], gap: f32, least: f32) -> Vec<Patch> {
    let cell = gap.max(1.0);
    let mut grid: std::collections::HashMap<(i32, i32), Vec<V2>> = std::collections::HashMap::new();
    for p in things {
        grid.entry(((p[0] / cell).floor() as i32, (p[1] / cell).floor() as i32)).or_default().push(*p);
    }
    let far = |p: V2| {
        let (cx, cz) = ((p[0] / cell).floor() as i32, (p[1] / cell).floor() as i32);
        !(-1..=1).any(|dx| (-1..=1).any(|dz| grid.get(&(cx + dx, cz + dz)).is_some_and(|v| v.iter().any(|q| dist2(*q, p) <= gap))))
    };
    patches(g, &far, least)
}

/// Dark patches: open ground no light reaches (`lights`: each one's place and how far it lights), joined, each of
/// `least` square units or more.
pub fn dark(g: &OpenGrid, lights: &[(V2, f32)], least: f32) -> Vec<Patch> {
    let far = |p: V2| !lights.iter().any(|(at, reach)| dist2(*at, p) <= *reach);
    patches(g, &far, least)
}

/// A solid thing's box: a piece's id, its middle's foot, its size (x, y, z: its own across, up and deep) and yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub id: u32,
    pub at: V3,
    pub size: V3,
    pub yaw: f32,
}

/// How deep two upright boxes go into each other along each of the four ground axes and up (the least), or None when
/// they don't overlap.
fn overlap_depth(a: &Solid, b: &Solid) -> Option<f32> {
    let up = (a.at[1] + a.size[1]).min(b.at[1] + b.size[1]) - a.at[1].max(b.at[1]);
    if up <= 0.0 {
        return None;
    }
    let axes = |s: &Solid| {
        let (sn, c) = s.yaw.to_radians().sin_cos();
        ([c, -sn], [sn, c])
    };
    let (a0, a1) = axes(a);
    let (b0, b1) = axes(b);
    let d = [b.at[0] - a.at[0], b.at[2] - a.at[2]];
    let dot = |p: V2, q: V2| p[0] * q[0] + p[1] * q[1];
    let reach = |s: &Solid, (x, z): (V2, V2), axis: V2| 0.5 * s.size[0].abs() * dot(x, axis).abs() + 0.5 * s.size[2].abs() * dot(z, axis).abs();
    let mut least = up;
    for axis in [a0, a1, b0, b1] {
        let gap = reach(a, (a0, a1), axis) + reach(b, (b0, b1), axis) - dot(d, axis).abs();
        if gap <= 0.0 {
            return None;
        }
        least = least.min(gap);
    }
    Some(least)
}

/// The least a solid goes into another before they are said to be inside each other, and the least share of the
/// smaller one's footprint inside the other (a corner where two walls meet shares only a wall's thickness squared).
pub const INSIDE_DEPTH: f32 = 0.3;
pub const INSIDE_SHARE: f32 = 0.2;

/// Whether (x, z) is inside a solid's footprint.
fn in_footprint(s: &Solid, x: f32, z: f32) -> bool {
    let (sn, c) = s.yaw.to_radians().sin_cos();
    let d = [x - s.at[0], z - s.at[2]];
    (d[0] * c - d[1] * sn).abs() <= 0.5 * s.size[0].abs() && (d[0] * sn + d[1] * c).abs() <= 0.5 * s.size[2].abs()
}

/// The share of `a`'s footprint inside `b`'s (on a grid of 8 by 8 points over it).
fn footprint_share(a: &Solid, b: &Solid) -> f32 {
    let (sn, c) = a.yaw.to_radians().sin_cos();
    let mut inside = 0;
    for i in 0..8 {
        for j in 0..8 {
            let (u, v) = (((i as f32 + 0.5) / 8.0 - 0.5) * a.size[0], ((j as f32 + 0.5) / 8.0 - 0.5) * a.size[2]);
            if in_footprint(b, a.at[0] + u * c + v * sn, a.at[2] - u * sn + v * c) {
                inside += 1;
            }
        }
    }
    inside as f32 / 64.0
}

/// Pairs of solid things inside each other: each pair's ids and how deep they go in (more than `INSIDE_DEPTH`, with
/// more than `INSIDE_SHARE` of the smaller one's footprint inside the other).
pub fn overlaps(solids: &[Solid]) -> Vec<(u32, u32, f32)> {
    let mut out = Vec::new();
    for (i, a) in solids.iter().enumerate() {
        for b in &solids[i + 1..] {
            let reach = 0.5 * (a.size[0].hypot(a.size[2]) + b.size[0].hypot(b.size[2]));
            if (a.at[0] - b.at[0]).hypot(a.at[2] - b.at[2]) > reach {
                continue;
            }
            if let Some(d) = overlap_depth(a, b) {
                let (small, big) = if a.size[0].abs() * a.size[2].abs() <= b.size[0].abs() * b.size[2].abs() { (a, b) } else { (b, a) };
                if d > INSIDE_DEPTH && footprint_share(small, big) > INSIDE_SHARE {
                    out.push((a.id, b.id, d));
                }
            }
        }
    }
    out
}

/// Rows that look placed by a program: things of one kind each as far from its nearest as the others (their nearest
/// distances' spread under `EVEN_MOST` of their mean) and lined up on one or two square axes (`EVEN_LINED` of the ways
/// to their nearest within `EVEN_DEGREES` of them) in two rows or more (a grid), at least `EVEN_LEAST` of them.
pub const EVEN_MOST: f32 = 0.08;
pub const EVEN_LINED: f32 = 0.75;
pub const EVEN_DEGREES: f32 = 6.0;
pub const EVEN_LEAST: usize = 5;

/// What `even` found: how far apart they stand, the spread of that, and the share lined up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Even {
    pub gap: f32,
    pub spread: f32,
    pub lined: f32,
    pub rows: usize,
}

pub fn even(points: &[V2]) -> Option<Even> {
    if points.len() < EVEN_LEAST {
        return None;
    }
    let d = nearest(points);
    let s = spacing_of(d.clone())?;
    if s.even > EVEN_MOST || s.mean < 0.5 {
        return None;
    }
    // The way to each one's nearest, as an angle from 0 to 90 (a square grid's ways all fall on 0 or 90, or on one
    // turned angle and that plus 90).
    let ways: Vec<f32> = points
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let j = (0..points.len()).filter(|&j| j != i).min_by(|&a, &b| dist2(*p, points[a]).total_cmp(&dist2(*p, points[b])))?;
            let q = points[j];
            Some((q[1] - p[1]).atan2(q[0] - p[0]).to_degrees().rem_euclid(90.0))
        })
        .collect();
    // The commonest axis (within the tolerance), its share.
    let near = |a: f32, b: f32| {
        let d = (a - b).rem_euclid(90.0);
        d.min(90.0 - d) <= EVEN_DEGREES
    };
    let (axis, count) = ways.iter().map(|&a| (a, ways.iter().filter(|&&b| near(a, b)).count())).max_by_key(|w| w.1).unwrap_or((0.0, 0));
    let lined = count as f32 / ways.len().max(1) as f32;
    if lined < EVEN_LINED {
        return None;
    }
    // A grid: two rows or more across the axis (one row of lamps along a street is how streets are lit). The rows: the
    // places across it, joined where they are within a third of the gap.
    let (sn, c) = axis.to_radians().sin_cos();
    let mut across: Vec<f32> = points.iter().map(|p| -p[0] * sn + p[1] * c).collect();
    across.sort_by(f32::total_cmp);
    let rows = 1 + across.windows(2).filter(|w| w[1] - w[0] > s.mean / 3.0).count();
    (rows >= 2).then_some(Even { gap: s.mean, spread: s.even, lined, rows })
}

/// How far a piece may stand over the ground or in it before it floats or is sunk.
pub const FLOAT_MOST: f32 = 0.3;
pub const SINK_MOST: f32 = 0.6;

/// Whether a piece whose foot is at `y` floats over the ground at `ground` ("floating") or is sunk into it ("sunken"),
/// and by how much.
pub fn off_ground(y: f32, ground: f32) -> Option<(&'static str, f32)> {
    let d = y - ground;
    if d > FLOAT_MOST {
        Some(("floating", d))
    } else if -d > SINK_MOST {
        Some(("sunken", -d))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A synthetic world's surroundings: one straight path along z = 0, a wall along x = 40 (facing -x), water where
    /// x < -40, level ground at height 0.
    struct Stage;

    impl Around for Stage {
        fn path(&mut self, _x: f32, z: f32, within: f32) -> Option<(f32, V2)> {
            (z.abs() <= within).then_some((z.abs(), [1.0, 0.0]))
        }
        fn wall(&mut self, x: f32, _y: f32, _z: f32, within: f32) -> Option<(f32, V2)> {
            ((40.0 - x).abs() <= within).then_some(((40.0 - x).abs(), [-1.0, 0.0]))
        }
        fn water(&mut self, x: f32, _z: f32, within: f32) -> Option<f32> {
            (x - -40.0 <= within).then_some((x + 40.0).max(0.0))
        }
        fn ground(&mut self, _x: f32, _y: f32, _z: f32) -> Option<(f32, f32)> {
            Some((0.0, 2.0))
        }
    }

    fn kinds() -> Vec<Kind> {
        vec![
            Kind { class: Class::Light, what: What::Lamp { colour: [255, 200, 120], strength: 1.0, radius: 15.0 }, name: "light".into(), size: 1.0 },
            Kind { class: Class::Tree, what: What::Plants { pack: 900, key: 4 }, name: "trees".into(), size: 2.0 },
            Kind { class: Class::Prop, what: What::Model { pack: 900, object: 7 }, name: "barrel".into(), size: 1.0 },
            Kind { class: Class::Prop, what: What::Model { pack: 900, object: 9 }, name: "statue".into(), size: 3.0 },
        ]
    }

    /// Lamps every 10 along the path (2 off it, at 3 up), five clumps of four trees on the open ground, barrels against
    /// the wall facing out, one statue.
    fn samples() -> Vec<Sample> {
        let mut s = Vec::new();
        for k in 0..8 {
            s.push(Sample { kind: 0, at: [-35.0 + 10.0 * k as f32, 3.0, 2.0], yaw: None });
        }
        for (c, (cx, cz)) in [(-20.0, 30.0), (10.0, 35.0), (-25.0, -30.0), (5.0, -32.0), (20.0, 20.0)].into_iter().enumerate() {
            for (dx, dz) in [(0.0, 0.0), (2.5, 0.5), (0.5, 2.5), (-2.0, 1.5)] {
                s.push(Sample { kind: 1, at: [cx + dx + c as f32 * 0.1, 0.0, cz + dz], yaw: Some(37.0 * c as f32) });
            }
        }
        for k in 0..4 {
            s.push(Sample { kind: 2, at: [38.5, 0.0, 10.0 + 8.0 * k as f32], yaw: Some(-90.0) });
        }
        s.push(Sample { kind: 3, at: [0.0, 0.0, 40.0], yaw: Some(0.0) });
        s
    }

    #[test]
    fn nearest_distances_and_their_summary() {
        let pts = [[0.0, 0.0], [3.0, 0.0], [3.0, 4.0], [10.0, 0.0]];
        let d = nearest(&pts);
        assert_eq!(d, vec![3.0, 3.0, 4.0, 7.0]);
        let s = spacing_of(d).unwrap();
        assert!(s.least == 3.0 && s.most == 7.0 && (s.middle - 3.5).abs() < 1e-5 && (s.mean - 4.25).abs() < 1e-5);
        assert!(nearest(&pts[..1]).is_empty() && spacing_of(Vec::new()).is_none());
        // A grid of points far from the origin is found the same (the cells' search).
        let grid: Vec<V2> = (0..100).map(|k| [1000.0 + (k % 10) as f32 * 5.0, -500.0 + (k / 10) as f32 * 5.0]).collect();
        assert!(nearest(&grid).iter().all(|d| (d - 5.0).abs() < 1e-4));
    }

    #[test]
    fn spread_tells_clumps_from_a_grid() {
        let grid: Vec<V2> = (0..100).map(|k| [(k % 10) as f32 * 10.0, (k / 10) as f32 * 10.0]).collect();
        let s = spread(&grid, 10_000.0).unwrap();
        assert!(s > EVEN_SPREAD, "{s}");
        assert_eq!(spread_words(Some(s)), "evenly spaced");
        let clumps: Vec<V2> = (0..100).map(|k| [(k / 20) as f32 * 20.0 + (k % 3) as f32 * 0.7, (k % 20 / 3) as f32 * 0.6]).collect();
        let c = spread(&clumps, 10_000.0).unwrap();
        assert!(c < CLUMPED, "{c}");
        assert_eq!(spread(&grid[..2], 100.0), None);
        let g = clumps_of(&clumps, spacing_of(nearest(&clumps)).unwrap().middle);
        assert_eq!(g.count, 5);
        assert!((g.mean - 20.0).abs() < 1e-4 && g.alone == 0.0, "{g:?}");
    }

    #[test]
    fn a_style_is_measured_from_its_things() {
        let s = measure(&kinds(), &samples(), 10_000.0, [-50.0, -50.0, 50.0, 50.0], (1, 100.0), &mut Stage);
        assert_eq!(s.area, 10_000.0);
        // The statue (one) isn't kept as a kind, but its class counts it.
        assert_eq!(s.kinds.len(), 3);
        let prop = s.class(Class::Prop).unwrap();
        assert_eq!((prop.count, prop.kinds), (5, 2));
        let lamps = s.kinds.iter().find(|k| k.kind.class == Class::Light).unwrap();
        assert_eq!(lamps.count, 8);
        assert!((lamps.per_1000 - 0.8).abs() < 1e-5);
        assert!((lamps.apart.unwrap().middle - 10.0).abs() < 1e-4 && lamps.apart.unwrap().even < 1e-4);
        assert_eq!(lamps.stands.path, 1.0);
        assert!((lamps.lift - 3.0).abs() < 1e-5 && lamps.turn.is_none());
        let trees = s.kinds.iter().find(|k| k.kind.class == Class::Tree).unwrap();
        assert_eq!(trees.count, 20);
        assert!(trees.spread.unwrap() < CLUMPED && trees.clumps.count == 5 && (trees.clumps.mean - 4.0).abs() < 1e-5, "{trees:?}");
        assert_eq!(trees.stands.open, 1.0);
        let barrels = s.kinds.iter().find(|k| k.kind.what == What::Model { pack: 900, object: 7 }).unwrap();
        assert_eq!(barrels.stands.wall, 1.0);
        assert_eq!(barrels.turn.unwrap().wall, 1.0);
        assert_eq!(barrels.turn.unwrap().word(), "wall");
        assert_eq!(s.paths, (1, 100.0));
        assert!(s.dressing.is_some());
    }

    #[test]
    fn a_style_dresses_a_target_by_its_rules() {
        let s = measure(&kinds(), &samples(), 10_000.0, [-50.0, -50.0, 50.0, 50.0], (1, 100.0), &mut Stage);
        // Twice the area: twice as many, the lamps along the two paths by length, the barrels by the houses in turn,
        // the trees in clumps.
        let t = Target {
            area: 20_000.0,
            paths: vec![(5, 300.0), (6, 100.0)],
            houses: vec![House { id: 8, name: "Plot 1".into(), at: [0.0, 0.0], half: [5.0, 5.0] }, House { id: 9, name: "Plot 2".into(), at: [20.0, 0.0], half: [5.0, 5.0] }],
            water: false,
        };
        let o = orders(&s, &t, 1.0, DRESS_MOST);
        let lamps: Vec<&Order> = o.iter().filter(|x| s.kinds[x.kind].kind.class == Class::Light).collect();
        assert_eq!(lamps.iter().map(|x| x.count).sum::<usize>(), 16);
        assert_eq!(lamps.iter().map(|x| (x.rule.clone(), x.count)).collect::<Vec<_>>(), vec![(Rule::Path(5), 12), (Rule::Path(6), 4)]);
        assert!(lamps.iter().all(|x| (x.lift - 3.0).abs() < 1e-5));
        let barrels: Vec<&Order> = o.iter().filter(|x| s.kinds[x.kind].kind.class == Class::Prop).collect();
        // (Eight barrels, and the statue left out as a kind: the barrels stand in for it too, ten.)
        assert_eq!(barrels.iter().map(|x| (x.rule.clone(), x.count, x.facing)).collect::<Vec<_>>(), vec![(Rule::House(0), 5, Facing::Out), (Rule::House(1), 5, Facing::Out)]);
        let trees: Vec<&Order> = o.iter().filter(|x| s.kinds[x.kind].kind.class == Class::Tree).collect();
        assert_eq!(trees.len(), 1);
        assert!(matches!(trees[0].rule, Rule::Clumps { groups: 10, .. }) && trees[0].count == 40 && trees[0].facing == Facing::Random, "{trees:?}");
        // No paths, no houses: all on the open ground; capped.
        let bare = Target { area: 20_000.0, ..Target::default() };
        let o = orders(&s, &bare, 1.0, 20);
        assert!(o.iter().all(|x| !matches!(x.rule, Rule::Path(_) | Rule::House(_))));
        assert!(o.iter().map(|x| x.count).sum::<usize>() <= 20 + o.len());
        assert!(orders(&s, &Target::default(), 1.0, DRESS_MOST).is_empty());
    }

    #[test]
    fn sharing_out_keeps_the_total() {
        assert_eq!(share_out(10, &[0.5, 0.3, 0.2]), vec![5, 3, 2]);
        assert_eq!(share_out(7, &[1.0, 1.0, 1.0]).iter().sum::<usize>(), 7);
        assert_eq!(share_out(5, &[0.0, 0.0]), vec![0, 0]);
        assert_eq!(share_out(3, &[0.0, 1.0]), vec![0, 3]);
    }

    fn grid(w: usize, h: usize) -> OpenGrid {
        OpenGrid { origin: [0.0, 0.0], cell: 2.0, w, h, open: vec![true; w * h] }
    }

    #[test]
    fn bare_and_dark_patches() {
        // 100 by 40, things along the left half: the right half is one bare patch.
        let g = grid(50, 20);
        let things: Vec<V2> = (0..10).flat_map(|i| (0..4).map(move |j| [5.0 * i as f32, 10.0 * j as f32 + 5.0])).collect();
        let p = bare(&g, &things, 10.0, 200.0);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].bounds[0] >= 53.9 && p[0].bounds[2] == 100.0 && p[0].area > 1000.0, "{p:?}");
        // Nothing bare when things are everywhere.
        let all: Vec<V2> = (0..20).flat_map(|i| (0..8).map(move |j| [5.0 * i as f32 + 2.5, 5.0 * j as f32 + 2.5])).collect();
        assert!(bare(&g, &all, 10.0, 50.0).is_empty());
        // A closed cell is never part of one.
        let mut shut = grid(50, 20);
        shut.open.iter_mut().for_each(|o| *o = false);
        assert!(bare(&shut, &[], 10.0, 1.0).is_empty());
        // A light at each end of the grid leaves the middle dark.
        let d = dark(&g, &[([0.0, 20.0], 25.0), ([100.0, 20.0], 25.0)], 100.0);
        assert_eq!(d.len(), 1);
        assert!((d[0].at[0] - 50.0).abs() < 4.0, "{d:?}");
    }

    #[test]
    fn solids_inside_each_other() {
        let s = |id, x: f32, z: f32, w: f32, d: f32, yaw: f32| Solid { id, at: [x, 0.0, z], size: [w, 2.0, d], yaw };
        // Two crates half inside each other; two walls meeting at a corner; two boxes side by side; one turned in.
        let found = overlaps(&[s(1, 0.0, 0.0, 2.0, 2.0, 0.0), s(2, 1.0, 0.0, 2.0, 2.0, 0.0), s(3, 20.0, 0.0, 10.0, 0.6, 0.0), s(4, 24.7, 4.7, 0.6, 10.0, 0.0), s(5, 40.0, 0.0, 2.0, 2.0, 0.0), s(6, 42.0, 0.0, 2.0, 2.0, 0.0), s(7, 60.0, 0.0, 4.0, 4.0, 0.0), s(8, 61.0, 1.0, 4.0, 4.0, 45.0)]);
        assert_eq!(found.iter().map(|f| (f.0, f.1)).collect::<Vec<_>>(), vec![(1, 2), (7, 8)]);
        // One over the other (a crate on a crate) isn't inside it.
        let up = Solid { id: 9, at: [0.0, 2.0, 0.0], size: [2.0, 2.0, 2.0], yaw: 0.0 };
        assert!(overlaps(&[s(1, 0.0, 0.0, 2.0, 2.0, 0.0), up]).is_empty());
    }

    #[test]
    fn rows_placed_by_a_program_are_too_even() {
        // One row evenly spaced (lamps along a street) isn't; two rows are.
        let row: Vec<V2> = (0..8).map(|k| [5.0 * k as f32, 3.0]).collect();
        assert!(even(&row).is_none());
        let rows: Vec<V2> = (0..8).map(|k| [5.0 * (k % 4) as f32, 3.0 + 5.0 * (k / 4) as f32]).collect();
        let e = even(&rows).unwrap();
        assert!((e.gap - 5.0).abs() < 1e-4 && e.lined == 1.0 && e.rows == 2, "{e:?}");
        let grid: Vec<V2> = (0..16).map(|k| [10.0 + 4.0 * (k % 4) as f32, 4.0 * (k / 4) as f32]).collect();
        assert_eq!(even(&grid).map(|e| e.rows), Some(4));
        // Turned 30 degrees, still a grid.
        let (s, c) = 30f32.to_radians().sin_cos();
        let turned: Vec<V2> = grid.iter().map(|p| [p[0] * c - p[1] * s, p[0] * s + p[1] * c]).collect();
        assert!(even(&turned).is_some());
        // Scattered things, and too few, aren't.
        let mut r = crate::level_layout::Stream::new(3);
        let scattered: Vec<V2> = (0..20).map(|_| [r.unit() * 50.0, r.unit() * 50.0]).collect();
        assert!(even(&scattered).is_none());
        assert!(even(&rows[..4]).is_none());
    }

    #[test]
    fn floating_and_sunken() {
        assert_eq!(off_ground(2.0, 0.0), Some(("floating", 2.0)));
        assert_eq!(off_ground(-1.0, 0.0), Some(("sunken", 1.0)));
        assert_eq!(off_ground(0.2, 0.0), None);
        assert_eq!(off_ground(-0.5, 0.0), None);
    }

    #[test]
    fn turning_and_yaws() {
        assert_eq!(yaw_toward([1.0, 0.0]), 90.0);
        assert_eq!(yaw_toward([0.0, -1.0]), 180.0);
        assert!((facing(90.0)[0] - 1.0).abs() < 1e-6);
        assert_eq!(Turning { along: 0.2, wall: 0.1, square: 0.3, random: 0.4 }.word(), "random");
        assert_eq!(Turning { along: 0.6, wall: 0.1, square: 0.3, random: 0.0 }.word(), "along");
        assert_eq!(Class::from_word("fence"), Some(Class::Fence));
        assert!(!Class::Grass.dresses());
    }
}
