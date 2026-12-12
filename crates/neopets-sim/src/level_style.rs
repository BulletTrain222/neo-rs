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

use crate::level_layout::{Rect, Side, Stream};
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
    /// Whether its length (a fence piece's) is along its own x (else its own z), as it is put down unturned.
    pub long_x: bool,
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
    link_up(points.len(), &|i, j| dist2(points[i], points[j]) <= link)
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
    /// Its buildings, what stands round them in groups, and its fences in runs (none measured: all at their defaults).
    pub houses: Houses,
    pub groups: Groups,
    pub fences: Fences,
    /// Round 3: its buildings a dressing can copy whole (made of its scene's pieces under a roof), biggest first.
    pub copies: Vec<HouseCopy>,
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
    Style { area, bounds, paths, classes, kinds: out_kinds, dressing: spacing_of(nearest(&dressing)), houses: Houses::default(), groups: Groups::default(), fences: Fences::default(), copies: Vec::new() }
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
    /// Its turn (a plot's front faces along it).
    pub yaw: f32,
}

/// The world being dressed, as dressing needs it: its open ground's area in the dressed box, its paths (id and
/// length), its houses and plots, and whether it has water.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Target {
    pub area: f32,
    pub paths: Vec<(u32, f32)>,
    pub houses: Vec<House>,
    pub water: bool,
    /// The things by walls go down in groups round the buildings (`group_spots`), and the fences in runs
    /// (`lay_run`): left out of the orders.
    pub grouped: bool,
    pub fenced: bool,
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
/// most `KIND_MOST`, shared out as the style's stand (beside its paths by length, by its houses and plots in turn, by
/// its water, on its open ground: what the target hasn't goes to the open ground), the open ground's in clumps when the
/// style's stand in clumps; all of them at most `most` (each kind cut alike). Spaced at least the quarter of the
/// style's nearest distances apart (and their footprint), turned as most of the style's are. When the target puts its
/// things by walls in groups round its buildings (`grouped`) the share by walls is left out, and when it lays its
/// fences in runs (`fenced`) the fences.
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
        .filter(|(_, k)| k.kind.class.dresses() && !(target.fenced && k.kind.class == Class::Fence))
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
        let mut parts = share_out(n, &[path, wall, water, open]);
        if target.grouped {
            parts[1] = 0;
        }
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

// --- Buildings, the groups round them, fences in runs, houses on plots ------------------------------------------------

/// A building is at least this across each way (seen from above), and at most this.
pub const BUILDING_SIDE: (f32, f32) = (3.0, 40.0);
/// Things standing within this outside a building's outline, or this far in under its eaves, stand round it.
pub const GROUP_REACH: f32 = 4.0;
pub const EAVES: f32 = 1.5;
/// Things round a building within this of each other stand in one group.
pub const GROUP_LINK: f32 = 2.5;
/// A group with its middle within this of a door is the door's; else, with the nearest point of the outline within
/// this of a corner, the corner's; else the wall's.
pub const DOOR_NEAR: f32 = 4.0;
pub const CORNER_NEAR: f32 = 2.5;
/// How much of a door's way is kept clear each side of its middle by the things beside it.
pub const DOOR_CLEAR: f32 = 2.0;
/// Fence pieces whose middles are within this many times the longer's length of each other are one run.
pub const RUN_LINK: f32 = 1.3;
/// Wall groups along one building are kept this far apart at least.
pub const SPOTS_APART: f32 = 3.0;

/// A building: its footprint on the ground and its doors (each where it is on the outline and the way out of it).
#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    pub rect: Rect,
    pub doors: Vec<(V2, V2)>,
}

fn rect_axes(r: &Rect) -> (V2, V2) {
    let (s, c) = r.yaw.to_radians().sin_cos();
    ([c, -s], [s, c])
}

fn to_local(r: &Rect, p: V2) -> V2 {
    let (ax, az) = rect_axes(r);
    let d = [p[0] - r.at[0], p[1] - r.at[1]];
    [d[0] * ax[0] + d[1] * ax[1], d[0] * az[0] + d[1] * az[1]]
}

fn to_world(r: &Rect, l: V2) -> V2 {
    let (ax, az) = rect_axes(r);
    [r.at[0] + l[0] * ax[0] + l[1] * az[0], r.at[1] + l[0] * ax[1] + l[1] * az[1]]
}

/// How far (x, z) is outside a rectangle (below 0 inside it: minus how far in from its nearest side).
pub fn signed_distance(r: &Rect, p: V2) -> f32 {
    let l = to_local(r, p);
    let (dx, dz) = (l[0].abs() - r.half[0], l[1].abs() - r.half[1]);
    if dx <= 0.0 && dz <= 0.0 {
        dx.max(dz)
    } else {
        dx.max(0.0).hypot(dz.max(0.0))
    }
}

/// A rectangle's corners, round it.
pub fn corners_of(r: &Rect) -> [V2; 4] {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| to_world(r, [a * r.half[0], b * r.half[1]]))
}

/// A rectangle's sides, each from a corner to the next, with the way out through it.
fn sides_of(r: &Rect) -> [(V2, V2, V2); 4] {
    let c = corners_of(r);
    let (ax, az) = rect_axes(r);
    [(c[0], c[1], [-az[0], -az[1]]), (c[1], c[2], ax), (c[2], c[3], az), (c[3], c[0], [-ax[0], -ax[1]])]
}

/// A rectangle's outline as a closed line, `inset` in from it.
pub fn outline(r: &Rect, inset: f32) -> Vec<V2> {
    let s = Rect { half: [(r.half[0] - inset).max(0.0), (r.half[1] - inset).max(0.0)], ..*r };
    let c = corners_of(&s);
    vec![c[0], c[1], c[2], c[3], c[0]]
}

/// The point of a rectangle's outline nearest (x, z): the point, the way out through that side, the way along it (from
/// its corner to the next) and how far the point is from the side's nearer end.
pub fn on_outline(r: &Rect, p: V2) -> (V2, V2, V2, f32) {
    let mut best: Option<(f32, V2, V2, V2, f32)> = None;
    for (a, b, out) in sides_of(r) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let u = [d[0] / len, d[1] / len];
        let t = ((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]).clamp(0.0, len);
        let q = [a[0] + u[0] * t, a[1] + u[1] * t];
        let dist = dist2(p, q);
        if best.is_none_or(|b| dist < b.0) {
            best = Some((dist, q, out, u, t.min(len - t)));
        }
    }
    best.map_or(([0.0; 2], [0.0, 1.0], [1.0, 0.0], 0.0), |b| (b.1, b.2, b.3, b.4))
}

/// How one goes from a cell of the ground to the next: freely, through a wall, or not at all (no ground, or a step too
/// high).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Open,
    Wall,
    Step,
}

/// A walled-in piece of ground is a building when at least this share of its edge is a wall to the place round it, and
/// it fills at least this share of the rectangle round it.
pub const WALLED_EDGE: f32 = 0.5;
pub const WALLED_FILL: f32 = 0.5;

/// Buildings from the ground their walls close in: a grid of cells `w` by `h`, each `cell` across, its first cell's
/// middle at `origin`; `ground[k]` whether cell k has ground to stand on; `right[k]` and `down[k]` how one goes from
/// cell k to the next along x and along z. The ground is cut into the pieces one can walk round in; the biggest is
/// the place, and each other piece is a building when at least `WALLED_EDGE` of its edge cells are walled off from the
/// place (not cut off by a cliff or nothing), it fills at least `WALLED_FILL` of the rectangle round it, and that
/// rectangle's sides are within `BUILDING_SIDE`. West to east, then north to south.
pub fn walled_in(w: usize, h: usize, cell: f32, origin: V2, ground: &[bool], right: &[Edge], down: &[Edge]) -> Vec<Building> {
    let n = w * h;
    if n == 0 || ground.len() < n || right.len() < n || down.len() < n {
        return Vec::new();
    }
    // Each cell's neighbours and the way to each.
    let near = |k: usize| -> [(Option<usize>, Edge); 4] {
        let (i, j) = (k % w, k / w);
        [
            ((i + 1 < w).then(|| k + 1), right[k]),
            ((i > 0).then(|| k - 1), if i > 0 { right[k - 1] } else { Edge::Step }),
            ((j + 1 < h).then(|| k + w), down[k]),
            ((j > 0).then(|| k - w), if j > 0 { down[k - w] } else { Edge::Step }),
        ]
    };
    let mut piece = vec![usize::MAX; n];
    let mut pieces: Vec<Vec<usize>> = Vec::new();
    for start in 0..n {
        if !ground[start] || piece[start] != usize::MAX {
            continue;
        }
        let id = pieces.len();
        let mut cells = vec![start];
        piece[start] = id;
        let mut at = 0;
        while at < cells.len() {
            let k = cells[at];
            at += 1;
            for (m, e) in near(k) {
                if let Some(m) = m.filter(|&m| e == Edge::Open && ground[m] && piece[m] == usize::MAX) {
                    piece[m] = id;
                    cells.push(m);
                }
            }
        }
        pieces.push(cells);
    }
    let Some(place) = (0..pieces.len()).max_by_key(|&p| (pieces[p].len(), usize::MAX - p)) else { return Vec::new() };
    let mid = |k: usize| [origin[0] + (k % w) as f32 * cell, origin[1] + (k / w) as f32 * cell];
    let mut out = Vec::new();
    for (p, cells) in pieces.iter().enumerate() {
        if p == place {
            continue;
        }
        let (mut edge, mut walled) = (0usize, 0usize);
        for &k in cells {
            let ns = near(k);
            if ns.iter().all(|(m, _)| m.is_some_and(|m| piece[m] == p)) {
                continue;
            }
            edge += 1;
            if ns.iter().any(|(m, e)| *e == Edge::Wall && m.is_some_and(|m| piece[m] == place)) {
                walled += 1;
            }
        }
        if edge == 0 || (walled as f32) < WALLED_EDGE * edge as f32 {
            continue;
        }
        let pts: Vec<V2> = cells.iter().map(|&k| mid(k)).collect();
        let Some(mut r) = fit_rect(&pts) else { continue };
        r.half = [r.half[0] + 0.5 * cell, r.half[1] + 0.5 * cell];
        let (lo, hi) = (2.0 * r.half[0].min(r.half[1]), 2.0 * r.half[0].max(r.half[1]));
        if lo < BUILDING_SIDE.0 || hi > BUILDING_SIDE.1 || (cells.len() as f32 * cell * cell) < WALLED_FILL * 4.0 * r.half[0] * r.half[1] {
            continue;
        }
        out.push(Building { rect: r, doors: Vec::new() });
    }
    out.sort_by(|a, b| a.rect.at[0].total_cmp(&b.rect.at[0]).then(a.rect.at[1].total_cmp(&b.rect.at[1])));
    out
}

/// The rectangle of least area round points (its sides tried every 2 degrees of a quarter turn; square to the world
/// when that is as small).
pub fn fit_rect(pts: &[V2]) -> Option<Rect> {
    if pts.is_empty() {
        return None;
    }
    let mut best: Option<(f32, Rect)> = None;
    for step in 0..45 {
        let yaw = step as f32 * 2.0;
        let r = Rect { at: [0.0, 0.0], half: [0.0, 0.0], yaw };
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in pts {
            let u = to_local(&r, *p);
            lo = [lo[0].min(u[0]), lo[1].min(u[1])];
            hi = [hi[0].max(u[0]), hi[1].max(u[1])];
        }
        let area = (hi[0] - lo[0]) * (hi[1] - lo[1]);
        if best.as_ref().is_none_or(|b| area < b.0 - 1e-3 * b.0.max(1.0)) {
            let at = to_world(&r, [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])]);
            best = Some((area, Rect { at, half: [0.5 * (hi[0] - lo[0]), 0.5 * (hi[1] - lo[1])], yaw }));
        }
    }
    best.map(|b| b.1)
}

/// The groups of `n` things when each is joined to every other `joined` says (single linkage), the biggest first.
fn link_up(n: usize, joined: &dyn Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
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
            if joined(i, j) {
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

/// Buildings from the boxes (x0, z0, x1, z1) of what they're made of (their roofs, or whole house models): boxes that
/// overlap or come within `link` of each other are one building, its footprint the least rectangle round them; kept
/// when each of its sides is within `BUILDING_SIDE`. West to east, then north to south.
pub fn buildings(boxes: &[[f32; 4]], link: f32) -> Vec<Building> {
    let touch = |a: &[f32; 4], b: &[f32; 4]| a[0] <= b[2] + link && b[0] <= a[2] + link && a[1] <= b[3] + link && b[1] <= a[3] + link;
    let mut out: Vec<Building> = link_up(boxes.len(), &|i, j| touch(&boxes[i], &boxes[j]))
        .into_iter()
        .filter_map(|g| {
            let pts: Vec<V2> = g.iter().flat_map(|&i| {
                let b = boxes[i];
                [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]]
            }).collect();
            fit_rect(&pts)
        })
        .filter(|r| (BUILDING_SIDE.0..=BUILDING_SIDE.1).contains(&(2.0 * r.half[0])) && (BUILDING_SIDE.0..=BUILDING_SIDE.1).contains(&(2.0 * r.half[1])))
        .map(|rect| Building { rect, doors: Vec::new() })
        .collect();
    out.sort_by(|a, b| a.rect.at[0].total_cmp(&b.rect.at[0]).then(a.rect.at[1].total_cmp(&b.rect.at[1])));
    out
}

/// Each door (a point) given to the building whose outline it is nearest, within `near`: where the outline is nearest
/// it, and the way out through that side. A door within 1.5 of one a building has already is the same door.
pub fn give_doors(bs: &mut [Building], doors: &[V2], near: f32) {
    for &p in doors {
        let best = bs.iter().enumerate().map(|(i, b)| (i, signed_distance(&b.rect, p).abs())).filter(|x| x.1 <= near).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = best {
            let (q, out, _, _) = on_outline(&bs[i].rect, p);
            if !bs[i].doors.iter().any(|(d, _)| dist2(*d, q) < 1.5) {
                bs[i].doors.push((q, out));
            }
        }
    }
}

/// What stands round a world's buildings, in groups.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Groups {
    /// How many buildings, and their outlines' mean length.
    pub buildings: usize,
    pub outline: f32,
    /// The groups round a building, on average: by its doors, at its corners and along its walls.
    pub door: f32,
    pub corner: f32,
    pub wall: f32,
    /// The mean count of things in the groups of two or more, the share of groups of one thing, and the share of a
    /// group's things that are of its commonest kind (in the groups of two or more).
    pub size: f32,
    pub single: f32,
    pub same: f32,
    /// How far out from the outline their things stand (the middle; 0 for those under the eaves).
    pub gap: f32,
    /// The kinds in them (indexes into the style's kinds) and how many of each, the most first.
    pub kinds: Vec<(usize, usize)>,
}

/// The groups round buildings: the things (where each stands, and its kind: an index into the style's kinds, None for
/// a kind not kept) within `GROUP_REACH` outside a building's outline or `EAVES` in under it, each the nearest
/// building's; a building's joined within `GROUP_LINK` of each other; each group by a door, at a corner or along a wall.
pub fn groups_round(bs: &[Building], things: &[(V2, Option<usize>)]) -> Groups {
    if bs.is_empty() {
        return Groups::default();
    }
    let mut by: Vec<Vec<usize>> = vec![Vec::new(); bs.len()];
    for (i, (p, _)) in things.iter().enumerate() {
        let best = bs.iter().enumerate().map(|(k, b)| (k, signed_distance(&b.rect, *p))).filter(|(_, d)| (-EAVES..=GROUP_REACH).contains(d)).min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
        if let Some((k, _)) = best {
            by[k].push(i);
        }
    }
    let (mut door, mut corner, mut wall) = (0usize, 0usize, 0usize);
    let (mut sizes, mut singles, mut same, mut many) = (Vec::new(), 0usize, 0usize, 0usize);
    let mut gaps = Vec::new();
    let mut kinds: std::collections::BTreeMap<usize, usize> = Default::default();
    for (k, list) in by.iter().enumerate() {
        let b = &bs[k];
        let pts: Vec<V2> = list.iter().map(|&i| things[i].0).collect();
        for g in groups(&pts, GROUP_LINK) {
            let n = g.len() as f32;
            let mid = [g.iter().map(|&j| pts[j][0]).sum::<f32>() / n, g.iter().map(|&j| pts[j][1]).sum::<f32>() / n];
            let (_, _, _, end) = on_outline(&b.rect, mid);
            if b.doors.iter().any(|(d, _)| dist2(*d, mid) <= DOOR_NEAR) {
                door += 1;
            } else if end <= CORNER_NEAR {
                corner += 1;
            } else {
                wall += 1;
            }
            if g.len() == 1 {
                singles += 1;
            } else {
                sizes.push(n);
                let mut of: std::collections::BTreeMap<Option<usize>, usize> = Default::default();
                for &j in &g {
                    *of.entry(things[list[j]].1).or_default() += 1;
                }
                same += of.values().copied().max().unwrap_or(0);
                many += g.len();
            }
            for &j in &g {
                let (p, kind) = things[list[j]];
                gaps.push(signed_distance(&b.rect, p).max(0.0));
                if let Some(kd) = kind {
                    *kinds.entry(kd).or_default() += 1;
                }
            }
        }
    }
    let n = bs.len() as f32;
    let count = sizes.len() + singles;
    let mut kinds: Vec<(usize, usize)> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Groups {
        buildings: bs.len(),
        outline: bs.iter().map(|b| 4.0 * (b.rect.half[0] + b.rect.half[1])).sum::<f32>() / n,
        door: door as f32 / n,
        corner: corner as f32 / n,
        wall: wall as f32 / n,
        size: if sizes.is_empty() { 0.0 } else { sizes.iter().sum::<f32>() / sizes.len() as f32 },
        single: if count == 0 { 0.0 } else { singles as f32 / count as f32 },
        same: if many == 0 { 0.0 } else { same as f32 / many as f32 },
        gap: middle(gaps),
        kinds,
    }
}

/// Where a group goes round a building: the point of the outline it starts from, and the ways it goes from there (the
/// way out from the wall and the way along it): one along a wall (its things about the point, `centred`) or beside a
/// door (from the point on, away from the door), two at a corner (an L round it).
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub at: V2,
    pub ways: Vec<(V2, V2)>,
    pub centred: bool,
    pub place: &'static str,
}

/// A whole number from `x`: its whole part, and one more as often as its fraction says (from the stream).
fn whole(x: f32, rng: &mut Stream) -> usize {
    let x = x.max(0.0);
    x.floor() as usize + usize::from(rng.unit() < x.fract())
}

/// The groups round a building as a style has them: on average `g.door` beside its doors (each door's way kept clear,
/// `DOOR_CLEAR` each side of its middle), `g.corner` at its corners and `g.wall` along its walls (round a building with
/// a longer outline than the style's mean, more), times `density`; the counts made whole, the corners and the points
/// along the walls drawn from the stream (none near a door or a corner, the wall groups `SPOTS_APART` apart at least).
pub fn group_spots(b: &Building, g: &Groups, density: f32, rng: &mut Stream) -> Vec<Spot> {
    let mut out = Vec::new();
    if g.buildings == 0 {
        return out;
    }
    let length = 4.0 * (b.rect.half[0] + b.rect.half[1]);
    let per = (length / g.outline.max(1.0)).clamp(0.25, 4.0);
    let d = density.max(0.0);
    let doors = whole(g.door * d, rng).min(2 * b.doors.len());
    for k in 0..doors {
        let (p, o) = b.doors[k % b.doors.len()];
        let sign = if (k / b.doors.len()) % 2 == 0 { 1.0 } else { -1.0 };
        let t = [o[1] * sign, -o[0] * sign];
        out.push(Spot { at: [p[0] + t[0] * DOOR_CLEAR, p[1] + t[1] * DOOR_CLEAR], ways: vec![(o, t)], centred: false, place: "door" });
    }
    let sides = sides_of(&b.rect);
    let corners = corners_of(&b.rect);
    let mut order: Vec<usize> = (0..4).collect();
    for i in (1..4).rev() {
        let j = ((rng.unit() * (i + 1) as f32) as usize).min(i);
        order.swap(i, j);
    }
    let want = whole(g.corner * d * per, rng).min(4);
    for &i in order.iter().filter(|&&i| !b.doors.iter().any(|(p, _)| dist2(*p, corners[i]) < DOOR_NEAR)).take(want) {
        let (a0, a1, out_a) = sides[i];
        let (b0, b1, out_b) = sides[(i + 3) % 4];
        let la = dist2(a0, a1).max(1e-6);
        let lb = dist2(b0, b1).max(1e-6);
        let ua = [(a1[0] - a0[0]) / la, (a1[1] - a0[1]) / la];
        let ub = [(b0[0] - b1[0]) / lb, (b0[1] - b1[1]) / lb];
        out.push(Spot { at: corners[i], ways: vec![(out_a, ua), (out_b, ub)], centred: false, place: "corner" });
    }
    let walls = whole(g.wall * d * per, rng);
    let mut taken: Vec<V2> = Vec::new();
    let mut tries = 0;
    while taken.len() < walls && tries < 12 * walls.max(1) {
        tries += 1;
        let mut t = rng.unit() * length;
        let mut side = 0;
        let lens: Vec<f32> = sides.iter().map(|(a, b, _)| dist2(*a, *b)).collect();
        while side < 3 && t > lens[side] {
            t -= lens[side];
            side += 1;
        }
        let (a, e, o) = sides[side];
        let l = lens[side].max(1e-6);
        let t = t.min(l);
        if t.min(l - t) < CORNER_NEAR {
            continue;
        }
        let u = [(e[0] - a[0]) / l, (e[1] - a[1]) / l];
        let p = [a[0] + u[0] * t, a[1] + u[1] * t];
        if b.doors.iter().any(|(q, _)| dist2(*q, p) < DOOR_NEAR) || taken.iter().any(|q| dist2(*q, p) < SPOTS_APART) {
            continue;
        }
        taken.push(p);
        out.push(Spot { at: p, ways: vec![(o, u)], centred: true, place: "wall" });
    }
    out
}

/// A group's things at its spot, each `sizes[k]` across: side by side (0.1 between) along its ways in turn, from its
/// point (or about it, centred), each `gap` out from the wall and half its own size more; each with the yaw that faces
/// out.
pub fn members(s: &Spot, sizes: &[f32], gap: f32) -> Vec<(V2, f32)> {
    let ways = s.ways.len().max(1);
    let mut total = vec![0.0f32; ways];
    for (k, size) in sizes.iter().enumerate() {
        total[k % ways] += size + if k >= ways { 0.1 } else { 0.0 };
    }
    let mut run: Vec<f32> = (0..ways).map(|w| if s.centred { -0.5 * total[w] } else { 0.0 }).collect();
    let mut out = Vec::new();
    for (k, size) in sizes.iter().enumerate() {
        let w = k % ways;
        let Some(&(o, a)) = s.ways.get(w) else { break };
        let along = run[w] + 0.5 * size;
        run[w] += size + 0.1;
        let off = gap.max(0.0) + 0.5 * size;
        out.push(([s.at[0] + a[0] * along + o[0] * off, s.at[1] + a[1] * along + o[1] * off], yaw_toward(o)));
    }
    out
}

/// How a world's fences stand.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Fences {
    /// Its fence pieces in runs (two or more pieces end to end): how many runs, their pieces on average, the step from
    /// one piece to the next along a run over a piece's length (the middle), and the share of pieces standing alone.
    pub runs: usize,
    pub pieces: f32,
    pub step: f32,
    pub alone: f32,
    /// The shares of its runs by a building and by a path (the rest on open ground).
    pub house: f32,
    pub path: f32,
}

/// Fence pieces (where each stands and how long it is) in runs: each joined to every other within `RUN_LINK` times the
/// longer's length; the runs of two or more, the longest first.
pub fn fence_runs(pieces: &[(V2, f32)]) -> Vec<Vec<usize>> {
    link_up(pieces.len(), &|i, j| dist2(pieces[i].0, pieces[j].0) <= RUN_LINK * pieces[i].1.max(pieces[j].1).max(0.1)).into_iter().filter(|g| g.len() >= 2).collect()
}

/// A world's fences from their pieces and runs (`fence_runs`), and for each run whether it stands by a building and by
/// a path.
pub fn fences_of(pieces: &[(V2, f32)], runs: &[Vec<usize>], by: &[(bool, bool)]) -> Fences {
    if pieces.is_empty() {
        return Fences::default();
    }
    let mut steps = Vec::new();
    for r in runs {
        for &i in r {
            let d = r.iter().filter(|&&j| j != i).map(|&j| dist2(pieces[i].0, pieces[j].0)).fold(f32::INFINITY, f32::min);
            if d.is_finite() {
                steps.push(d / pieces[i].1.max(0.1));
            }
        }
    }
    let inside: usize = runs.iter().map(Vec::len).sum();
    let n = runs.len().max(1) as f32;
    Fences {
        runs: runs.len(),
        pieces: if runs.is_empty() { 0.0 } else { inside as f32 / runs.len() as f32 },
        step: middle(steps),
        alone: 1.0 - inside as f32 / pieces.len() as f32,
        house: by.iter().filter(|b| b.0).count() as f32 / n,
        path: by.iter().filter(|b| !b.0 && b.1).count() as f32 / n,
    }
}

fn tidy(yaw: f32) -> f32 {
    let a = (yaw + 180.0).rem_euclid(360.0) - 180.0;
    let a = (a * 100.0).round() / 100.0;
    if a <= -180.0 { 180.0 } else if a == 0.0 { 0.0 } else { a }
}

/// Fence pieces end to end along a line: on each straight part of it as many as fit `step` apart (at least one), spread
/// evenly from its start to its end, each turned along it (`long_x`: the piece's own x is its length, else its own z);
/// none over a gap (a point on the line and how far each way of it is left open). Each piece's middle and yaw.
pub fn lay_run(line: &[V2], step: f32, long_x: bool, gaps: &[(V2, f32)]) -> Vec<(V2, f32)> {
    let mut out = Vec::new();
    let step = step.max(0.2);
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = dist2(a, b);
        if len < 0.5 * step {
            continue;
        }
        let u = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let yaw = tidy(if long_x { yaw_toward(u) - 90.0 } else { yaw_toward(u) });
        let n = (len / step).round().max(1.0) as usize;
        let each = len / n as f32;
        for k in 0..n {
            let t = (k as f32 + 0.5) * each;
            let p = [a[0] + u[0] * t, a[1] + u[1] * t];
            if gaps.iter().any(|(g, open)| dist2(p, *g) < open + 0.5 * each) {
                continue;
            }
            out.push((p, yaw));
        }
    }
    out
}

/// A house for an empty plot square to the world: its box (x0, z0, x1, z1), `want` (its width along the plot's front
/// and its depth back from it) held inside the plot with `margin` round it, in the plot's middle; and its door's side,
/// the plot's front. None when the plot isn't square to the world or the house would be under `BUILDING_SIDE.0`
/// across.
pub fn plot_house(plot: &House, want: V2, margin: f32) -> Option<([f32; 4], Side)> {
    let q = plot.yaw.rem_euclid(90.0);
    if q.min(90.0 - q) > 1.0 {
        return None;
    }
    let turned = ((plot.yaw / 90.0).round() as i32).rem_euclid(4);
    let odd = turned % 2 == 1;
    let (hx, hz) = if odd { (plot.half[1], plot.half[0]) } else { (plot.half[0], plot.half[1]) };
    let (wx, wz) = if odd { (want[1], want[0]) } else { (want[0], want[1]) };
    let (w, d) = (wx.min(2.0 * (hx - margin)), wz.min(2.0 * (hz - margin)));
    if w < BUILDING_SIDE.0 || d < BUILDING_SIDE.0 {
        return None;
    }
    let side = match turned {
        0 => Side::South,
        1 => Side::East,
        2 => Side::North,
        _ => Side::West,
    };
    Some(([plot.at[0] - 0.5 * w, plot.at[1] - 0.5 * d, plot.at[0] + 0.5 * w, plot.at[1] + 0.5 * d], side))
}

/// How a world's buildings stand: how many, their size (the middle of their longer sides and of their shorter ones)
/// and how far each one's middle is from the nearest other's (the middle).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Houses {
    pub count: usize,
    pub size: V2,
    pub apart: f32,
}

pub fn houses_of(bs: &[Building]) -> Houses {
    if bs.is_empty() {
        return Houses::default();
    }
    let long = middle(bs.iter().map(|b| 2.0 * b.rect.half[0].max(b.rect.half[1])).collect());
    let short = middle(bs.iter().map(|b| 2.0 * b.rect.half[0].min(b.rect.half[1])).collect());
    let mids: Vec<V2> = bs.iter().map(|b| b.rect.at).collect();
    Houses { count: bs.len(), size: [long, short], apart: middle(nearest(&mids)) }
}

/// A building of a disc world that a dressing copies whole onto a plot (part 126, round 3; this build's own rule): the
/// pieces of its scene within `reach` of its middle (a `SceneryNear` copy: its walls, roof, the ground patch it stands
/// on, its ropes and pegs). `rect` is its footprint on the ground (its roof's, or the ground its walls close in) and
/// `high` how high its own pieces reach (0 until measured); the copy is solid by that box only, not by its ropes and
/// ground patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HouseCopy {
    pub rect: Rect,
    pub reach: f32,
    pub high: f32,
}

/// How far round a copied building's roof its copy reaches (its ropes, pegs and doorstep stand past the roof).
pub const COPY_PAST: f32 = 2.0;
/// The smallest a copied building is shrunk to fit a plot; a plot it fits only smaller than this gets none.
pub const COPY_LEAST: f32 = 0.7;
/// The most a copy reaches (`level_edit::SCENERY_NEAR`'s largest radius, less a margin).
pub const COPY_MOST: f32 = 40.0;

impl HouseCopy {
    /// The copy of a building whose roof is `rect`: None when it would reach farther than `COPY_MOST`.
    pub fn of(rect: Rect) -> Option<HouseCopy> {
        let reach = rect.half[0].max(rect.half[1]) + COPY_PAST;
        (reach <= COPY_MOST && rect.half[0].min(rect.half[1]) * 2.0 >= BUILDING_SIDE.0).then_some(HouseCopy { rect, reach, high: 0.0 })
    }

    /// Its footprint's half-sides along the world's x and z when it is turned by `turn` degrees more than it stands.
    pub fn half_turned(&self, turn: f32) -> V2 {
        let r = Rect { yaw: self.rect.yaw + turn, ..self.rect };
        let c = corners_of(&r);
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in c {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        [0.5 * (hi[0] - lo[0]), 0.5 * (hi[1] - lo[1])]
    }

    /// How it stands on `plot`, `margin` in from its sides: turned square with the plot (whichever of its two ways fits
    /// it bigger), and shrunk no more than it must (not below `COPY_LEAST`). The turn and the size, or None.
    pub fn fit(&self, plot: &House, margin: f32) -> Option<(f32, f32)> {
        let room = [plot.half[0] - margin, plot.half[1] - margin];
        if room[0] <= 0.0 || room[1] <= 0.0 {
            return None;
        }
        [-self.rect.yaw, 90.0 - self.rect.yaw]
            .iter()
            .map(|&extra| {
                // Turned by the plot's turn and `extra`, its footprint in the plot's own axes is the one it would have
                // turned by `extra` in the world's: `extra` squares its roof with the plot, one way or the other.
                let turn = plot.yaw + extra;
                let h = self.half_turned(extra);
                let size = (room[0] / h[0]).min(room[1] / h[1]).min(1.0);
                (turn, size)
            })
            .filter(|(_, size)| *size >= COPY_LEAST)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(turn, size)| (((turn + 180.0).rem_euclid(360.0)) - 180.0, size))
    }
}

/// The copy for a plot: of those that fit it, the one used least so far (`used` counts each one's uses), then the one
/// that fills the most of the plot as it is shrunk to fit (a big house a little smaller rather than a shed whole), then
/// the one that keeps the most of its size. Its index, turn and size.
pub fn copy_for(copies: &[HouseCopy], plot: &House, margin: f32, used: &[usize]) -> Option<(usize, f32, f32)> {
    copies
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.fit(plot, margin).map(|(turn, size)| (i, turn, size)))
        .min_by(|a, b| {
            let ua = used.get(a.0).copied().unwrap_or(0);
            let ub = used.get(b.0).copied().unwrap_or(0);
            let fills = |(i, _, size): &(usize, f32, f32)| copies[*i].rect.half[0] * copies[*i].rect.half[1] * size * size;
            ua.cmp(&ub).then(fills(b).total_cmp(&fills(a))).then(b.2.total_cmp(&a.2))
        })
}

/// The spots of a belt of trees round a place (part 126, round 3; this build's own rule, as the game's villages stand
/// in a wood): `rows` rows round the box `b` (x0, z0, x1, z1), the first `out` beyond its edge and each next one
/// `apart` farther, the spots `apart` along each row, every other row offset half a step, each moved by up to
/// `jitter` of `apart` (the same each time for the same `seed`). `keep` says whether a spot may stand.
pub fn belt(b: [f32; 4], out: f32, apart: f32, rows: usize, jitter: f32, seed: u64, keep: &mut dyn FnMut(f32, f32) -> bool) -> Vec<V2> {
    let mut spots = Vec::new();
    if apart <= 0.0 || b[2] <= b[0] || b[3] <= b[1] {
        return spots;
    }
    let mut n: u64 = 0;
    let mut rand = || {
        n += 1;
        let mut h = seed ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        (h % 10_000) as f32 / 10_000.0 * 2.0 - 1.0
    };
    for row in 0..rows {
        let d = out + row as f32 * apart;
        let r = [b[0] - d, b[1] - d, b[2] + d, b[3] + d];
        let corners = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]];
        let length = 2.0 * ((r[2] - r[0]) + (r[3] - r[1]));
        let steps = (length / apart).floor().max(1.0) as usize;
        let step = length / steps as f32;
        let shift = if row % 2 == 1 { 0.5 * step } else { 0.0 };
        for k in 0..steps {
            let mut t = shift + k as f32 * step;
            let mut at = corners[0];
            for e in 0..4 {
                let (a, c) = (corners[e], corners[(e + 1) % 4]);
                let len = (c[0] - a[0]).abs() + (c[1] - a[1]).abs();
                if t <= len {
                    let f = if len > 0.0 { t / len } else { 0.0 };
                    at = [a[0] + (c[0] - a[0]) * f, a[1] + (c[1] - a[1]) * f];
                    break;
                }
                t -= len;
            }
            let p = [at[0] + rand() * jitter * apart, at[1] + rand() * jitter * apart];
            if keep(p[0], p[1]) {
                spots.push(p);
            }
        }
    }
    spots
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
            Kind { class: Class::Light, what: What::Lamp { colour: [255, 200, 120], strength: 1.0, radius: 15.0 }, name: "light".into(), size: 1.0, long_x: true },
            Kind { class: Class::Tree, what: What::Plants { pack: 900, key: 4 }, name: "trees".into(), size: 2.0, long_x: true },
            Kind { class: Class::Prop, what: What::Model { pack: 900, object: 7 }, name: "barrel".into(), size: 1.0, long_x: true },
            Kind { class: Class::Prop, what: What::Model { pack: 900, object: 9 }, name: "statue".into(), size: 3.0, long_x: true },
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
            houses: vec![House { id: 8, name: "Plot 1".into(), at: [0.0, 0.0], half: [5.0, 5.0], yaw: 0.0 }, House { id: 9, name: "Plot 2".into(), at: [20.0, 0.0], half: [5.0, 5.0], yaw: 0.0 }],
            water: false,
            ..Target::default()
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

    fn near(a: V2, b: V2) -> bool {
        dist2(a, b) < 1e-3
    }

    #[test]
    fn buildings_from_their_roofs_and_their_doors() {
        // Two roof boxes making one 10 by 6 house, a box too small to be one, and a long wall too thin.
        let mut bs = buildings(&[[-5.0, -3.0, 1.0, 3.0], [0.5, -3.0, 5.0, 3.0], [30.0, 30.0, 31.0, 31.0], [50.0, 0.0, 90.0, 0.5]], 0.5);
        assert_eq!(bs.len(), 1, "{bs:?}");
        let r = bs[0].rect;
        assert!(near(r.at, [0.0, 0.0]) && (r.half[0] - 5.0).abs() < 1e-4 && (r.half[1] - 3.0).abs() < 1e-4 && r.yaw == 0.0, "{r:?}");
        // A door just outside its south side, one far away; the same door twice is one.
        give_doors(&mut bs, &[[1.0, 3.6], [40.0, 40.0], [1.2, 3.5]], 3.0);
        assert_eq!(bs[0].doors.len(), 1);
        assert!(near(bs[0].doors[0].0, [1.0, 3.0]) && near(bs[0].doors[0].1, [0.0, 1.0]), "{:?}", bs[0].doors);
        // A turned rectangle's points are fitted turned.
        let t = Rect { at: [10.0, -4.0], half: [4.0, 2.0], yaw: 30.0 };
        let f = fit_rect(&corners_of(&t)).unwrap();
        assert!((f.yaw - 30.0).abs() < 1e-3 && near(f.at, t.at) && (f.half[0] - 4.0).abs() < 1e-3 && (f.half[1] - 2.0).abs() < 1e-3, "{f:?}");
        assert!(fit_rect(&[]).is_none());
        // Inside is below 0; outside its corner, the distance to the corner.
        assert!((signed_distance(&r, [0.0, 0.0]) + 3.0).abs() < 1e-4);
        assert!((signed_distance(&r, [8.0, 7.0]) - 5.0).abs() < 1e-4);
        let (q, out, along, end) = on_outline(&r, [2.0, -4.0]);
        assert!(near(q, [2.0, -3.0]) && near(out, [0.0, -1.0]) && near(along, [1.0, 0.0]) && (end - 3.0).abs() < 1e-4);
    }

    fn house() -> Building {
        Building { rect: Rect { at: [0.0, 0.0], half: [5.0, 3.0], yaw: 0.0 }, doors: vec![([0.0, 3.0], [0.0, 1.0])] }
    }

    #[test]
    fn what_stands_round_buildings_in_groups() {
        let b = house();
        let things = vec![
            // Three barrels beside the door, two crates at a corner, one bush along the back wall, one far off.
            ([2.0, 3.8], Some(2)),
            ([2.9, 3.8], Some(2)),
            ([3.8, 3.8], Some(5)),
            ([-5.6, -3.6], Some(5)),
            ([-4.7, -3.7], Some(5)),
            ([0.0, -3.6], None),
            ([30.0, 30.0], Some(2)),
        ];
        let g = groups_round(&[b], &things);
        assert_eq!(g.buildings, 1);
        assert!((g.door, g.corner, g.wall) == (1.0, 1.0, 1.0), "{g:?}");
        assert!((g.size - 2.5).abs() < 1e-5 && (g.single - 1.0 / 3.0).abs() < 1e-5, "{g:?}");
        // Of the five in groups of two or more, four are of their group's commonest kind.
        assert!((g.same - 0.8).abs() < 1e-5, "{g:?}");
        assert_eq!(g.kinds, vec![(5, 3), (2, 2)]);
        assert!((g.outline - 32.0).abs() < 1e-4 && g.gap > 0.5 && g.gap < 0.9, "{g:?}");
        assert_eq!(groups_round(&[], &things), Groups::default());
    }

    #[test]
    fn groups_go_beside_doors_at_corners_and_along_walls() {
        let b = house();
        let g = Groups { buildings: 1, outline: 32.0, door: 2.0, corner: 2.0, wall: 2.0, size: 3.0, single: 0.0, same: 1.0, gap: 0.3, kinds: vec![(0, 1)] };
        let mut rng = Stream::new(5);
        let spots = group_spots(&b, &g, 1.0, &mut rng);
        let of = |p: &str| spots.iter().filter(|s| s.place == p).collect::<Vec<_>>();
        // One each side of the door, its way kept clear.
        let doors = of("door");
        assert_eq!(doors.len(), 2);
        assert!(doors.iter().all(|s| (dist2(s.at, [0.0, 3.0]) - DOOR_CLEAR).abs() < 1e-4 && near(s.ways[0].0, [0.0, 1.0])));
        assert!(near(doors[0].ways[0].1, [-doors[1].ways[0].1[0], -doors[1].ways[0].1[1]]));
        // Two corners, each an L of two ways; none at the door.
        let corners = of("corner");
        assert_eq!(corners.len(), 2);
        assert!(corners.iter().all(|s| s.ways.len() == 2 && corners_of(&b.rect).iter().any(|c| near(*c, s.at))));
        // Along the walls: away from the corners and the door, apart.
        let walls = of("wall");
        assert!(!walls.is_empty() && walls.len() <= 2);
        for s in &walls {
            assert!(on_outline(&b.rect, s.at).3 >= CORNER_NEAR - 1e-4 && dist2(s.at, [0.0, 3.0]) >= DOOR_NEAR && s.centred);
        }
        // The same stream gives the same spots; none for a style with no buildings.
        assert_eq!(group_spots(&b, &g, 1.0, &mut Stream::new(5)), spots);
        assert!(group_spots(&b, &Groups::default(), 1.0, &mut Stream::new(5)).is_empty());
        // A wall group's things side by side about its point, out from the wall by the gap and their half size.
        let s = Spot { at: [0.0, -3.0], ways: vec![([0.0, -1.0], [1.0, 0.0])], centred: true, place: "wall" };
        let m = members(&s, &[1.0, 1.0, 1.0], 0.3);
        assert_eq!(m.len(), 3);
        assert!(m.iter().all(|(p, yaw)| (p[1] + 3.8).abs() < 1e-4 && *yaw == 180.0));
        assert!((m[0].0[0] + 1.1).abs() < 1e-4 && m[1].0[0].abs() < 1e-4 && (m[2].0[0] - 1.1).abs() < 1e-4, "{m:?}");
        // A corner's go round it, one way then the other.
        let c = Spot { at: [-5.0, -3.0], ways: vec![([0.0, -1.0], [1.0, 0.0]), ([-1.0, 0.0], [0.0, 1.0])], centred: false, place: "corner" };
        let m = members(&c, &[1.0, 1.0], 0.0);
        assert!(near(m[0].0, [-4.5, -3.5]) && near(m[1].0, [-5.5, -2.5]), "{m:?}");
    }

    #[test]
    fn fences_in_runs_and_laid_along_a_line() {
        // A run of five pieces 2 long end to end, one of three, one alone.
        let mut pieces: Vec<(V2, f32)> = (0..5).map(|k| ([2.0 * k as f32, 0.0], 2.0)).collect();
        pieces.extend((0..3).map(|k| ([40.0, 2.0 * k as f32], 2.0)));
        pieces.push(([80.0, 80.0], 2.0));
        let runs = fence_runs(&pieces);
        assert_eq!(runs.iter().map(Vec::len).collect::<Vec<_>>(), vec![5, 3]);
        let f = fences_of(&pieces, &runs, &[(true, false), (false, true)]);
        assert!(f.runs == 2 && (f.pieces - 4.0).abs() < 1e-5 && (f.step - 1.0).abs() < 1e-5 && (f.alone - 1.0 / 9.0).abs() < 1e-5, "{f:?}");
        assert!((f.house - 0.5).abs() < 1e-5 && (f.path - 0.5).abs() < 1e-5);
        // Along x then z, 2 a piece, a gate at (5, 0): the pieces turned along the line, the one over the gate left out.
        let laid = lay_run(&[[0.0, 0.0], [10.0, 0.0], [10.0, 6.0]], 2.0, true, &[([5.0, 0.0], 0.8)]);
        let along_x: Vec<f32> = laid.iter().filter(|(_, y)| *y == 0.0).map(|(p, _)| p[0]).collect();
        assert_eq!(along_x, vec![1.0, 3.0, 7.0, 9.0]);
        let along_z: Vec<&(V2, f32)> = laid.iter().filter(|(p, _)| p[0] == 10.0).collect();
        assert!(along_z.len() == 3 && along_z.iter().all(|(_, y)| *y == -90.0), "{laid:?}");
        // A piece whose length is its own z is turned the other way.
        assert!(lay_run(&[[0.0, 0.0], [4.0, 0.0]], 2.0, false, &[]).iter().all(|(_, y)| *y == 90.0));
        assert!(outline(&Rect { at: [0.0, 0.0], half: [5.0, 3.0], yaw: 0.0 }, 0.5).len() == 5);
    }

    #[test]
    fn a_house_for_an_empty_plot() {
        let plot = |yaw: f32, half: V2| House { id: 1, name: "Plot 1".into(), at: [10.0, 20.0], half, yaw };
        // Facing south (+z): the house held in it with a margin, its door to the front.
        assert_eq!(plot_house(&plot(0.0, [5.0, 5.0]), [12.0, 8.0], 1.0), Some(([6.0, 16.0, 14.0, 24.0], Side::South)));
        // Facing east: its width along the front runs along z.
        assert_eq!(plot_house(&plot(90.0, [6.0, 4.0]), [8.0, 6.0], 1.0), Some(([7.0, 16.0, 13.0, 24.0], Side::East)));
        assert_eq!(plot_house(&plot(180.0, [5.0, 5.0]), [6.0, 6.0], 1.0).map(|h| h.1), Some(Side::North));
        assert_eq!(plot_house(&plot(-90.0, [5.0, 5.0]), [6.0, 6.0], 1.0).map(|h| h.1), Some(Side::West));
        // Not square to the world, or too small: none.
        assert!(plot_house(&plot(30.0, [5.0, 5.0]), [6.0, 6.0], 1.0).is_none());
        assert!(plot_house(&plot(0.0, [2.0, 2.0]), [6.0, 6.0], 1.0).is_none());
        // The houses of a world: their size and spacing.
        let bs: Vec<Building> = [0.0, 20.0, 50.0].iter().map(|x| Building { rect: Rect { at: [*x, 0.0], half: [5.0, 3.0], yaw: 0.0 }, doors: Vec::new() }).collect();
        let h = houses_of(&bs);
        assert!(h.count == 3 && h.size == [10.0, 6.0] && (h.apart - 20.0).abs() < 1e-4, "{h:?}");
    }

    #[test]
    fn the_ground_walls_close_in_is_a_building() {
        // A field 30 by 20 cells of 1 with a house 8 by 6 walled in (its door shut), a pit 3 by 3 walled but with no
        // ground round it (cut off by nothing, not by walls) and a shed 2 by 2 (too small).
        let (w, h) = (30usize, 20usize);
        let mut ground = vec![true; w * h];
        let mut right = vec![Edge::Open; w * h];
        let mut down = vec![Edge::Open; w * h];
        let k = |i: usize, j: usize| j * w + i;
        let wall_round = |i0: usize, j0: usize, i1: usize, j1: usize, e: Edge, right: &mut Vec<Edge>, down: &mut Vec<Edge>| {
            for j in j0..=j1 {
                right[k(i0 - 1, j)] = e;
                right[k(i1, j)] = e;
            }
            for i in i0..=i1 {
                down[k(i, j0 - 1)] = e;
                down[k(i, j1)] = e;
            }
        };
        wall_round(3, 3, 10, 8, Edge::Wall, &mut right, &mut down);
        wall_round(20, 3, 21, 4, Edge::Wall, &mut right, &mut down);
        // The pit: its ground walled but the cells round it have none.
        for j in 11..=15 {
            for i in 19..=23 {
                ground[k(i, j)] = (20..=22).contains(&i) && (12..=14).contains(&j);
            }
        }
        wall_round(20, 12, 22, 14, Edge::Wall, &mut right, &mut down);
        let bs = walled_in(w, h, 1.0, [0.5, 0.5], &ground, &right, &down);
        assert_eq!(bs.len(), 1, "{bs:?}");
        let r = bs[0].rect;
        assert!((r.at[0] - 7.0).abs() < 0.01 && (r.at[1] - 6.0).abs() < 0.01, "{r:?}");
        let sides = [2.0 * r.half[0].min(r.half[1]), 2.0 * r.half[0].max(r.half[1])];
        assert!((sides[0] - 6.0).abs() < 0.01 && (sides[1] - 8.0).abs() < 0.01, "{sides:?}");
        // With its door open it is part of the place.
        right[k(10, 5)] = Edge::Open;
        assert!(walled_in(w, h, 1.0, [0.5, 0.5], &ground, &right, &down).is_empty());
        // Nothing to cut: none.
        assert!(walled_in(0, 0, 1.0, [0.0, 0.0], &[], &[], &[]).is_empty());
    }

    #[test]
    fn grouped_and_fenced_targets_leave_those_to_their_own_rules() {
        let s = measure(&kinds(), &samples(), 10_000.0, [-50.0, -50.0, 50.0, 50.0], (1, 100.0), &mut Stage);
        let homes = vec![House { id: 8, name: "Room 1".into(), at: [0.0, 0.0], half: [5.0, 5.0], yaw: 0.0 }];
        let t = Target { area: 20_000.0, paths: vec![(5, 300.0)], houses: homes, water: false, grouped: true, fenced: true };
        let o = orders(&s, &t, 1.0, DRESS_MOST);
        // The barrels all stand by walls: none left to the orders. The lamps and the trees are as before.
        assert!(o.iter().all(|x| s.kinds[x.kind].kind.class != Class::Prop), "{o:?}");
        assert_eq!(o.iter().filter(|x| s.kinds[x.kind].kind.class == Class::Light).map(|x| x.count).sum::<usize>(), 16);
    }

    #[test]
    fn a_copied_building_fits_a_plot_turned_and_shrunk_no_more_than_it_must() {
        // A roof 16 by 10 (half 8 by 5), square to the world.
        let c = HouseCopy::of(Rect { at: [100.0, 50.0], half: [8.0, 5.0], yaw: 0.0 }).unwrap();
        assert_eq!(c.reach, 8.0 + COPY_PAST);
        // A plot 22 by 14, facing south: it fits whole, square with the plot.
        let plot = House { id: 1, name: "Plot 1".into(), at: [0.0, 0.0], half: [11.0, 7.0], yaw: 0.0 };
        assert_eq!(c.fit(&plot, 1.5), Some((0.0, 1.0)));
        // A plot 14 by 22: turned a quarter it fits whole.
        let tall = House { half: [7.0, 11.0], ..plot.clone() };
        let (turn, size) = c.fit(&tall, 1.5).unwrap();
        assert!((turn.abs() - 90.0).abs() < 1e-3 && (size - 1.0).abs() < 1e-6, "{turn} {size}");
        // A plot 12 by 12: shrunk to fit (its long side 16 in 9 of room: 0.5625 is below the least, so none).
        let small = House { half: [6.0, 6.0], ..plot.clone() };
        assert_eq!(c.fit(&small, 1.5), None);
        let fair = House { half: [7.5, 7.5], ..plot.clone() };
        let (_, size) = c.fit(&fair, 1.5).unwrap();
        assert!((size - 6.0 / 8.0).abs() < 1e-4, "{size}");
        // A building too big to copy, or too thin to be one, isn't kept.
        assert!(HouseCopy::of(Rect { at: [0.0, 0.0], half: [45.0, 10.0], yaw: 0.0 }).is_none());
        assert!(HouseCopy::of(Rect { at: [0.0, 0.0], half: [6.0, 1.0], yaw: 0.0 }).is_none());
        // A roof turned 45 degrees takes more room square with the world.
        let turned = HouseCopy::of(Rect { at: [0.0, 0.0], half: [5.0, 5.0], yaw: 45.0 }).unwrap();
        let h = turned.half_turned(0.0);
        assert!((h[0] - 5.0 * 2f32.sqrt()).abs() < 1e-3, "{h:?}");
        let h = turned.half_turned(-45.0);
        assert!((h[0] - 5.0).abs() < 1e-3, "{h:?}");
    }

    #[test]
    fn the_copy_for_a_plot_is_the_one_used_least_then_the_one_filling_it_most() {
        let big = HouseCopy::of(Rect { at: [0.0, 0.0], half: [8.0, 6.0], yaw: 0.0 }).unwrap();
        let small = HouseCopy::of(Rect { at: [30.0, 0.0], half: [5.0, 4.0], yaw: 0.0 }).unwrap();
        let plot = House { id: 1, name: "Plot 1".into(), at: [0.0, 0.0], half: [10.0, 8.0], yaw: 0.0 };
        let copies = [small, big];
        assert_eq!(copy_for(&copies, &plot, 1.5, &[0, 0]).map(|c| c.0), Some(1));
        assert_eq!(copy_for(&copies, &plot, 1.5, &[0, 1]).map(|c| c.0), Some(0));
        // A bigger house shrunk to 0.8125 (6.5 of room for its half 8) fills more of the plot than `big` whole; one
        // that would have to go below the least (0.54) isn't taken.
        let large = HouseCopy::of(Rect { at: [60.0, 0.0], half: [10.0, 8.0], yaw: 0.0 }).unwrap();
        let huge = HouseCopy::of(Rect { at: [90.0, 0.0], half: [14.0, 12.0], yaw: 0.0 }).unwrap();
        let copies = [small, big, large, huge];
        let (i, _, size) = copy_for(&copies, &plot, 1.5, &[0, 0, 0, 0]).unwrap();
        assert_eq!(i, 2);
        assert!((size - 0.8125).abs() < 1e-4, "{size}");
        let tiny = House { half: [2.0, 2.0], ..plot };
        assert_eq!(copy_for(&copies, &tiny, 1.5, &[0, 0]), None);
    }

    #[test]
    fn a_belt_of_trees_rings_the_place_in_rows_and_leaves_what_keep_refuses() {
        let b = [0.0, 0.0, 40.0, 20.0];
        let all = belt(b, 5.0, 5.0, 2, 0.0, 1, &mut |_, _| true);
        // Row 1 round a box 50 by 30 (160 round): 32 spots; row 2 round 60 by 40 (200 round): 40.
        assert_eq!(all.len(), 32 + 40);
        assert!(all.iter().all(|p| p[0] < -4.9 || p[0] > 44.9 || p[1] < -4.9 || p[1] > 24.9), "a spot inside the place");
        // The same each time; jittered spots move no more than asked.
        let a = belt(b, 5.0, 5.0, 2, 0.3, 7, &mut |_, _| true);
        assert_eq!(a, belt(b, 5.0, 5.0, 2, 0.3, 7, &mut |_, _| true));
        assert!(a.iter().zip(&all).all(|(p, q)| (p[0] - q[0]).abs() <= 1.5 + 1e-4 && (p[1] - q[1]).abs() <= 1.5 + 1e-4));
        // A gap where keep says no (a path out at the south edge).
        let gap = belt(b, 5.0, 5.0, 2, 0.0, 1, &mut |x, z| !(z > 20.0 && (15.0..25.0).contains(&x)));
        assert!(gap.len() < all.len() && !gap.iter().any(|p| p[1] > 20.0 && (15.0..25.0).contains(&p[0])));
        assert!(belt([0.0, 0.0, 0.0, 0.0], 5.0, 5.0, 2, 0.0, 1, &mut |_, _| true).is_empty());
    }
}
