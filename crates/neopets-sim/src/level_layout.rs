//! Laying out a place (docs/EDITOR-ROADMAP.md part 83; this build's own tool for AIs, not the game's): the big steps an
//! AI lays a place out with, instead of placing piece by piece.
//!
//! - **Ground from a description** (`read_words`, `resolve`, `make_ground`): a short description in a small fixed
//!   vocabulary ("valley north-south, river in it, hills east") or the same as a list of shapes becomes the heights of
//!   a user's world's sculpted ground (part 32's `Terrain`) by simple rules, with sheets of water for its rivers and
//!   lakes. It is not free-form language: every word it takes is in `VOCABULARY`, and any other is refused.
//! - **Paths between points** (`route`): a way on the ground from A to B for a path of a given width, found on a grid
//!   (A*), kept off deep water, deadly ground, steep ground and anything solid by half the path's width, and preferring
//!   gentle ground and dry ground; then pulled straight where that costs no more, at most `le::PATH_POINTS` points.
//! - **Scattering by rules** (`scatter`): N of a thing in an area, each on ground it can stand on (part 79's test), kept
//!   at least D apart, off paths (and off what the layout keeps clear: its rooms and plots), near water or away from
//!   it, on slopes under S, near or away from pieces, from a seed, so that the same rules on the same world give the
//!   same places.
//! - **Rooms and streets from a sketch** (`read_grid`, `plots_along`, `room_lines`): a grid of characters (or lists of
//!   rectangles and street lines) becomes rooms of a building kit's walls and floors (part 56), streets (paths) and
//!   plots along the streets for houses.
//!
//! The world is read through `Lay` (the app's: the game's ground probe, walls and solids, as part 68's queries read
//! them, and part 79's `Ground` for whether a thing stands somewhere). What this module makes are the level's own lines;
//! the app runs them through part 67's operations, all or none.

use crate::level_edit::{self as le, Edits, Piece, Thing};
use crate::level_ops::Failed;
use crate::level_place::{Ground, V3};
use crate::terrain::{Terrain, HIGHEST};
use std::collections::{BTreeMap, BinaryHeap, HashMap};

fn fail(error: impl Into<String>, fix: impl Into<String>) -> Failed {
    Failed { error: error.into(), fix: fix.into() }
}

/// A number as the level file writes it: to a hundredth, without trailing zeros.
pub fn num(v: f32) -> String {
    let x = (v * 100.0).round() / 100.0;
    format!("{}", if x == 0.0 { 0.0 } else { x })
}

fn words3(p: V3) -> String {
    format!("{} {} {}", num(p[0]), num(p[1]), num(p[2]))
}

fn tidy_yaw(a: f32) -> f32 {
    let a = (a + 180.0).rem_euclid(360.0) - 180.0;
    let a = (a * 100.0).round() / 100.0;
    if a <= -180.0 { 180.0 } else if a == 0.0 { 0.0 } else { a }
}

/// The yaw that faces along (dx, dz) (0 faces +z, 90 faces +x).
pub fn yaw_of(dx: f32, dz: f32) -> f32 {
    tidy_yaw(dx.atan2(dz).to_degrees())
}

// --- A seeded stream of numbers (this build's own; not the game's generator) -----------------------------------------

/// SplitMix64: the same seed always gives the same numbers.
#[derive(Clone, Debug)]
pub struct Stream(u64);

impl Stream {
    pub fn new(seed: u64) -> Self {
        Stream(seed ^ 0x6A09_E667_F3BC_C909)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 up to (not including) 1.
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

// --- Areas and rectangles ---------------------------------------------------------------------------------------------

/// Where things are scattered: a box (x0, z0, x1, z1) or a circle round (x, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Area {
    Box([f32; 4]),
    Round { x: f32, z: f32, r: f32 },
}

impl Area {
    pub fn bounds(&self) -> [f32; 4] {
        match *self {
            Area::Box(b) => [b[0].min(b[2]), b[1].min(b[3]), b[0].max(b[2]), b[1].max(b[3])],
            Area::Round { x, z, r } => [x - r, z - r, x + r, z + r],
        }
    }

    pub fn contains(&self, x: f32, z: f32) -> bool {
        match *self {
            Area::Box(_) => {
                let b = self.bounds();
                (b[0]..=b[2]).contains(&x) && (b[1]..=b[3]).contains(&z)
            }
            Area::Round { x: cx, z: cz, r } => (x - cx).hypot(z - cz) <= r,
        }
    }

    /// A point in it, evenly spread (two numbers of the stream).
    fn pick(&self, s: &mut Stream) -> (f32, f32) {
        let (u, v) = (s.unit(), s.unit());
        match *self {
            Area::Box(_) => {
                let b = self.bounds();
                (b[0] + u * (b[2] - b[0]), b[1] + v * (b[3] - b[1]))
            }
            Area::Round { x, z, r } => {
                let (d, a) = (r * u.sqrt(), v * std::f32::consts::TAU);
                (x + d * a.sin(), z + d * a.cos())
            }
        }
    }
}

/// A rectangle on the ground: its middle, half its width (its own x) and depth (its own z), turned by `yaw`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub yaw: f32,
}

impl Rect {
    /// An axis-aligned one from its corners.
    pub fn corners(x0: f32, z0: f32, x1: f32, z1: f32) -> Rect {
        Rect { at: [0.5 * (x0 + x1), 0.5 * (z0 + z1)], half: [0.5 * (x1 - x0).abs(), 0.5 * (z1 - z0).abs()], yaw: 0.0 }
    }

    /// Its own x and z axes on the ground.
    fn axes(&self) -> ([f32; 2], [f32; 2]) {
        let (s, c) = self.yaw.to_radians().sin_cos();
        ([c, -s], [s, c])
    }

    /// How far (x, z) is outside it (0 inside).
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        let (ax, az) = self.axes();
        let d = [x - self.at[0], z - self.at[1]];
        let lx = (d[0] * ax[0] + d[1] * ax[1]).abs() - self.half[0];
        let lz = (d[0] * az[0] + d[1] * az[1]).abs() - self.half[1];
        lx.max(0.0).hypot(lz.max(0.0))
    }

    /// Whether it and another overlap, each grown by `margin` (separating axes).
    pub fn overlaps(&self, o: &Rect, margin: f32) -> bool {
        let (a0, a1) = self.axes();
        let (b0, b1) = o.axes();
        let d = [o.at[0] - self.at[0], o.at[1] - self.at[1]];
        let dot = |p: [f32; 2], q: [f32; 2]| p[0] * q[0] + p[1] * q[1];
        let reach = |r: &Rect, (x, z): ([f32; 2], [f32; 2]), axis: [f32; 2]| (r.half[0] + margin) * dot(x, axis).abs() + (r.half[1] + margin) * dot(z, axis).abs();
        [a0, a1, b0, b1].iter().all(|&axis| dot(d, axis).abs() < reach(self, (a0, a1), axis) + reach(o, (b0, b1), axis))
    }
}

/// How far (x, z) is from the line through `pts` (straight between them).
fn polyline_distance(pts: &[[f32; 2]], x: f32, z: f32) -> f32 {
    if pts.len() == 1 {
        return (pts[0][0] - x).hypot(pts[0][1] - z);
    }
    pts.windows(2).map(|w| segment_distance(w[0], w[1], x, z)).fold(f32::INFINITY, f32::min)
}

fn segment_distance(a: [f32; 2], b: [f32; 2], x: f32, z: f32) -> f32 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dz * dz;
    let t = if l2 < 1e-9 { 0.0 } else { (((x - a[0]) * dx + (z - a[1]) * dz) / l2).clamp(0.0, 1.0) };
    (a[0] + t * dx - x).hypot(a[1] + t * dz - z)
}

// --- The world a layout reads -----------------------------------------------------------------------------------------

/// The ground at a spot: its height, whether the hero walks on it (not deadly ground, not deep water), whether wading
/// water is over it, and its slope in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub y: f32,
    pub walk: bool,
    pub wading: bool,
    pub slope: f32,
}

/// What a layout reads of the world (the app's: the game's ground probe, walls and solids).
pub trait Lay {
    /// The floor at (x, z) the hero's feet near height `near_y` take (the highest at or a little above it, else the
    /// top one), or None where there is no ground.
    fn cell(&mut self, x: f32, z: f32, near_y: f32) -> Option<Cell>;
    /// Whether a body `size` across with its feet at `feet` is clear of walls, solids and placed objects.
    fn clear(&mut self, feet: V3, size: f32) -> bool;
    /// Whether the hero walks straight from `a` to `b` (both on the ground): no wall crossed, no step up over 1.5.
    fn crossable(&mut self, a: V3, b: V3) -> bool;
    /// How far (x, z) is from water (wading or deep), if there is any within `within`.
    fn water_within(&mut self, x: f32, z: f32, within: f32) -> Option<f32>;
    /// Part 79's ground: whether a thing stands somewhere (dry, level-enough ground, clear of walls, solids and the
    /// level's pieces), the catalogue's sizes and where the hero gets to.
    fn placing(&mut self) -> &mut dyn Ground;
}

/// The steepest ground a path or a scattered thing goes on: the guide's 25.8 degrees the hero walks up.
pub const STEEPEST: f32 = le::RAMP_LIMIT_DEGREES;
/// The most a path's ground rises or falls from one spot of the grid to the next (the hero's step).
pub const STEP_UP: f32 = 1.5;
/// How far past half its width a path keeps from deep water and deadly ground.
pub const EDGE_MARGIN: f32 = 1.0;
/// The hero's body across, the narrowest a path is kept clear by when the path's own width finds no way.
pub const BODY: f32 = 1.0;

// --- Ground from a description ----------------------------------------------------------------------------------------

/// The shapes a description is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Valley,
    Hill,
    Ridge,
    Plateau,
    River,
    Lake,
    Flat,
}

impl ShapeKind {
    pub const ALL: [ShapeKind; 7] = [ShapeKind::Valley, ShapeKind::Hill, ShapeKind::Ridge, ShapeKind::Plateau, ShapeKind::River, ShapeKind::Lake, ShapeKind::Flat];

    pub fn word(self) -> &'static str {
        match self {
            ShapeKind::Valley => "valley",
            ShapeKind::Hill => "hill",
            ShapeKind::Ridge => "ridge",
            ShapeKind::Plateau => "plateau",
            ShapeKind::River => "river",
            ShapeKind::Lake => "lake",
            ShapeKind::Flat => "flat",
        }
    }

    pub fn from_word(w: &str) -> Option<ShapeKind> {
        ShapeKind::ALL.into_iter().find(|k| k.word() == w)
    }

    /// Whether it runs along a line (a valley, a ridge, a river), else it is round.
    pub fn is_line(self) -> bool {
        matches!(self, ShapeKind::Valley | ShapeKind::Ridge | ShapeKind::River)
    }

    /// Whether it lowers the ground (its `height` is a depth).
    pub fn lowers(self) -> bool {
        matches!(self, ShapeKind::Valley | ShapeKind::River | ShapeKind::Lake)
    }

    /// Its size (a line's width, a round shape's radius) and height (or depth) for small, medium and large: a share of
    /// the area's smaller side for the big shapes, units for a river's width.
    fn sizes(self) -> ([f32; 3], bool, [f32; 3]) {
        match self {
            ShapeKind::Valley => ([0.25, 0.35, 0.5], true, [4.0, 8.0, 12.0]),
            ShapeKind::Hill => ([0.1, 0.15, 0.22], true, [6.0, 12.0, 20.0]),
            ShapeKind::Ridge => ([0.1, 0.15, 0.22], true, [6.0, 12.0, 20.0]),
            ShapeKind::Plateau => ([0.12, 0.18, 0.25], true, [4.0, 8.0, 12.0]),
            ShapeKind::River => ([10.0, 14.0, 22.0], false, [1.2, 1.6, 2.0]),
            ShapeKind::Lake => ([0.06, 0.09, 0.13], true, [3.0, 4.0, 6.0]),
            ShapeKind::Flat => ([0.15, 0.22, 0.3], true, [0.0, 0.0, 0.0]),
        }
    }
}

/// A part of the area: its thirds each way (north is -z, east is +x), or its middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    North,
    South,
    East,
    West,
    Northeast,
    Northwest,
    Southeast,
    Southwest,
    Middle,
}

impl Part {
    pub const WORDS: [(&'static str, Part); 11] = [
        ("north", Part::North),
        ("south", Part::South),
        ("east", Part::East),
        ("west", Part::West),
        ("northeast", Part::Northeast),
        ("northwest", Part::Northwest),
        ("southeast", Part::Southeast),
        ("southwest", Part::Southwest),
        ("middle", Part::Middle),
        ("centre", Part::Middle),
        ("center", Part::Middle),
    ];

    pub fn from_word(w: &str) -> Option<Part> {
        Part::WORDS.iter().find(|(s, _)| *s == w).map(|(_, p)| *p)
    }

    /// Which third each way: x -1 west, 1 east; z -1 north, 1 south.
    fn thirds(self) -> (f32, f32) {
        match self {
            Part::North => (0.0, -1.0),
            Part::South => (0.0, 1.0),
            Part::East => (1.0, 0.0),
            Part::West => (-1.0, 0.0),
            Part::Northeast => (1.0, -1.0),
            Part::Northwest => (-1.0, -1.0),
            Part::Southeast => (1.0, 1.0),
            Part::Southwest => (-1.0, 1.0),
            Part::Middle => (0.0, 0.0),
        }
    }

    pub fn word(self) -> &'static str {
        Part::WORDS.iter().find(|(_, p)| *p == self).map_or("middle", |(s, _)| s)
    }
}

/// The ways a line runs, by their words, each as the way it runs on the ground (x, z): north to south is +z.
pub const RUNS: [(&str, [f32; 2]); 8] = [
    ("north-south", [0.0, 1.0]),
    ("south-north", [0.0, -1.0]),
    ("east-west", [-1.0, 0.0]),
    ("west-east", [1.0, 0.0]),
    ("northeast-southwest", [-std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2]),
    ("southwest-northeast", [std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2]),
    ("northwest-southeast", [std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2]),
    ("southeast-northwest", [-std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2]),
];

/// The words a description takes, for its errors and the guide.
pub const VOCABULARY: &str = "shapes: valley, hill (hills: three), ridge, plateau, river, lake, flat; how a line runs: north-south, east-west, \
northeast-southwest, northwest-southeast (or \"north to south\"); where: north, south, east, west, northeast, northwest, southeast, southwest, \
middle, \"in it\" (in the shape before), \"at X Z\"; size: small, medium, large (narrow is small, wide and big are large); height: low, high \
(shallow, deep: a river's or a lake's water deep, the hero's death); numbers: width N, radius N, length N, height N, depth N, and a count \
before hills (2 hills, two hills); left out: a, an, the, and, with, of, running, runs, goes, from, to; a comma or a semicolon between shapes";

/// One shape of a description, as given (every field may be left out but its kind).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeSpec {
    pub kind: Option<ShapeKind>,
    /// Hills: how many (several hills in its part).
    pub count: Option<usize>,
    /// The way a line runs (a unit (x, z)), and its words.
    pub run: Option<([f32; 2], String)>,
    pub part: Option<Part>,
    pub at: Option<[f32; 2]>,
    /// In the shape before it: along its line, or at its middle.
    pub in_it: bool,
    /// 0 small, 1 medium, 2 large.
    pub size: Option<usize>,
    /// Low (0.6) or high (1.6): times its height or depth.
    pub scale: Option<f32>,
    pub deep: Option<bool>,
    pub width: Option<f32>,
    pub radius: Option<f32>,
    pub length: Option<f32>,
    pub height: Option<f32>,
    pub depth: Option<f32>,
}

/// A shape worked out: where it is, the way a line runs and how long it is, its size (a line's width, a round
/// shape's radius) and its height (or depth, for a shape that lowers the ground).
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub kind: ShapeKind,
    pub at: [f32; 2],
    pub run: Option<[f32; 2]>,
    pub length: f32,
    pub size: f32,
    pub height: f32,
    /// A river's or a lake's water is deep (the game's deadly water) rather than waded.
    pub deep: bool,
}

const NUMBER_WORDS: [(&str, usize); 8] = [("one", 1), ("two", 2), ("three", 3), ("four", 4), ("five", 5), ("six", 6), ("seven", 7), ("eight", 8)];
const FILLER: [&str; 11] = ["a", "an", "the", "and", "with", "of", "running", "runs", "goes", "from", "to"];

/// A description in words read as shapes: a comma or a semicolon between shapes (a part naming no shape says more of
/// the shape before it), each shape's words from `VOCABULARY`. Any other word is refused, with the words it takes.
pub fn read_words(text: &str) -> Result<Vec<ShapeSpec>, Failed> {
    let mut out = Vec::new();
    for clause in text.split([',', ';']).map(str::trim).filter(|c| !c.is_empty()) {
        let toks: Vec<String> = clause.split_whitespace().map(|w| w.to_ascii_lowercase()).collect();
        // A part with no shape of its own says more of the shape before it ("a lake south, deep").
        let names_one = toks.iter().any(|w| w == "hills" || ShapeKind::from_word(w).is_some());
        let mut s: ShapeSpec = if names_one { None } else { out.pop() }.unwrap_or_default();
        let mut i = 0;
        let number = |k: usize, what: &str| -> Result<f32, Failed> {
            toks.get(k).and_then(|w| w.parse::<f32>().ok()).filter(|v| v.is_finite()).ok_or_else(|| fail(format!("\"{clause}\": {what} needs a number after it"), format!("write \"{what} N\" (the words a description takes: {VOCABULARY})")))
        };
        while i < toks.len() {
            let w = toks[i].as_str();
            let plain = w.trim_end_matches('s');
            if let Some(k) = ShapeKind::from_word(w).or_else(|| (w == "hills").then_some(ShapeKind::Hill)) {
                if s.kind.is_some() {
                    return Err(fail(format!("\"{clause}\" has two shapes ({} and {w})", s.kind.map_or("", ShapeKind::word)), "put a comma between two shapes"));
                }
                s.kind = Some(k);
                if w == "hills" && s.count.is_none() {
                    s.count = Some(3);
                }
            } else if let Some(&(_, n)) = NUMBER_WORDS.iter().find(|(x, _)| *x == w) {
                s.count = Some(n);
            } else if let (Ok(n), Some(next)) = (w.parse::<usize>(), toks.get(i + 1)) {
                if next != "hills" && next != "hill" {
                    return Err(fail(format!("\"{clause}\": a number ({w}) stands alone"), format!("a number goes after width, radius, length, height, depth or at, or before hills ({VOCABULARY})")));
                }
                s.count = Some(n.clamp(1, 12));
            } else if let Some((_, d)) = RUNS.iter().find(|(r, _)| *r == w) {
                s.run = Some((*d, w.to_string()));
            } else if let (Some(a), Some("to"), Some(b)) = (Part::from_word(w), toks.get(i + 1).map(String::as_str), toks.get(i + 2).and_then(|b| Part::from_word(b))) {
                let words = format!("{}-{}", a.word(), b.word());
                let (_, d) = RUNS.iter().find(|(r, _)| *r == words).ok_or_else(|| fail(format!("\"{clause}\": a line can't run {} to {}", a.word(), b.word()), format!("a line runs north-south, east-west, northeast-southwest or northwest-southeast ({VOCABULARY})")))?;
                s.run = Some((*d, words));
                i += 2;
            } else if let Some(p) = Part::from_word(w) {
                s.part = Some(p);
            } else if w == "in" && toks.get(i + 1).map(String::as_str) == Some("it") {
                s.in_it = true;
                i += 1;
            } else if w == "at" {
                s.at = Some([number(i + 1, "at")?, number(i + 2, "at")?]);
                i += 2;
            } else if matches!(w, "width" | "radius" | "length" | "height" | "depth") {
                let v = number(i + 1, w)?;
                if v <= 0.0 {
                    return Err(fail(format!("\"{clause}\": {w} {v} isn't above 0"), format!("give {w} a number above 0")));
                }
                match w {
                    "width" => s.width = Some(v),
                    "radius" => s.radius = Some(v),
                    "length" => s.length = Some(v),
                    "height" => s.height = Some(v),
                    _ => s.depth = Some(v),
                }
                i += 1;
            } else if matches!(w, "small" | "narrow") {
                s.size = Some(0);
            } else if w == "medium" {
                s.size = Some(1);
            } else if matches!(w, "large" | "wide" | "big") {
                s.size = Some(2);
            } else if matches!(w, "low" | "shallow") {
                s.scale = Some(0.6);
                if w == "shallow" {
                    s.deep = Some(false);
                }
            } else if matches!(w, "high" | "tall") {
                s.scale = Some(1.6);
            } else if w == "deep" {
                s.deep = Some(true);
            } else if FILLER.contains(&w) || FILLER.contains(&plain) {
            } else {
                return Err(fail(format!("\"{clause}\": \"{w}\" isn't a word a description takes"), format!("use only these words: {VOCABULARY}; or give the shapes as a list ({{\"shape\": \"valley\", \"run\": \"north-south\", ...}})")));
            }
            i += 1;
        }
        if s.kind.is_none() {
            return Err(fail(format!("\"{clause}\" names no shape"), format!("start each part with a shape: valley, hill, hills, ridge, plateau, river, lake or flat ({VOCABULARY})")));
        }
        out.push(s);
    }
    if out.is_empty() {
        return Err(fail("the description is empty", format!("describe the ground, for example \"valley north-south, river in it, hills east\" ({VOCABULARY})")));
    }
    Ok(out)
}

/// The shapes worked out in `area` (x0, z0, x1, z1), in order: "in it" takes the shape before; hills (several) are
/// spread round their part's middle, each a little lower than the one before.
pub fn resolve(specs: &[ShapeSpec], area: [f32; 4]) -> Result<Vec<Shape>, Failed> {
    let (w, d) = ((area[2] - area[0]).abs(), (area[3] - area[1]).abs());
    if w < 10.0 || d < 10.0 {
        return Err(fail(format!("the area {} {} {} {} is too small", area[0], area[1], area[2], area[3]), "give an area at least 10 across each way (x0, z0, x1, z1)"));
    }
    let side = w.min(d);
    let mid = [0.5 * (area[0] + area[2]), 0.5 * (area[1] + area[3])];
    let mut out: Vec<Shape> = Vec::new();
    for (k, s) in specs.iter().enumerate() {
        let kind = s.kind.ok_or_else(|| fail(format!("shape {k} has no kind"), "give each shape its kind: valley, hill, ridge, plateau, river, lake or flat"))?;
        let prev = out.last().cloned();
        if s.in_it && prev.is_none() {
            return Err(fail(format!("the {} is \"in it\", but nothing comes before it", kind.word()), "put the shape it is in first (\"valley north-south, river in it\")"));
        }
        let (sizes, relative, heights) = kind.sizes();
        let n = s.size.unwrap_or(1).min(2);
        let mut size = if relative { sizes[n] * side } else { sizes[n] };
        if let Some(v) = if kind.is_line() { s.width } else { s.radius.or(s.width.map(|w| 0.5 * w)) } {
            size = v;
        }
        let mut height = s.depth.filter(|_| kind.lowers()).or(s.height).unwrap_or(heights[n] * s.scale.unwrap_or(1.0));
        if kind == ShapeKind::River && s.deep == Some(true) && s.depth.is_none() {
            height = height.max(3.0);
        }
        let deep = match kind {
            ShapeKind::River | ShapeKind::Lake => s.deep.unwrap_or(height > 2.2),
            _ => false,
        };
        // Where: at, in the shape before, or its part's middle (a line through it).
        let third = |p: Part| {
            let (fx, fz) = p.thirds();
            [mid[0] + fx * w / 3.0, mid[1] + fz * d / 3.0]
        };
        let mut at = match (s.at, s.in_it, &prev, s.part) {
            (Some(a), _, _, _) => a,
            (None, true, Some(p), _) => p.at,
            (None, _, _, Some(p)) => third(p),
            _ => mid,
        };
        let mut run = None;
        let mut length = 0.0;
        if kind.is_line() {
            let dir = match (&s.run, s.in_it, &prev) {
                (Some((d, _)), _, _) => *d,
                (None, true, Some(p)) if p.run.is_some() => p.run.unwrap_or([0.0, 1.0]),
                _ => [0.0, 1.0],
            };
            // As long as the area is across the way it runs (through its middle), unless given.
            let span = (w * dir[0].abs() + d * dir[1].abs()).max(1.0);
            length = s.length.unwrap_or(match (s.in_it, &prev) {
                (true, Some(p)) if p.run.is_some() && s.run.is_none() => p.length,
                _ => span,
            });
            if s.in_it && s.at.is_none() {
                if let Some(p) = &prev {
                    at = p.at;
                }
            }
            run = Some(dir);
        }
        let count = if kind == ShapeKind::Hill { s.count.unwrap_or(1).clamp(1, 12) } else { 1 };
        if count == 1 {
            out.push(Shape { kind, at, run, length, size, height, deep });
            continue;
        }
        // Several hills: round the part's middle, each 0.6 of the size, a little lower each.
        let r = 0.6 * size;
        for j in 0..count {
            let a = std::f32::consts::TAU * j as f32 / count as f32 + 0.5;
            let p = [at[0] + 0.9 * size * a.sin(), at[1] + 0.9 * size * a.cos()];
            out.push(Shape { kind, at: p, run: None, length: 0.0, size: r, height: height * (1.0 - 0.12 * j as f32), deep: false });
        }
    }
    Ok(out)
}

/// A smooth bump: 1 at its middle, 0 from `u` = 1 on, flat at both ends.
fn bell(u: f32) -> f32 {
    if u >= 1.0 { 0.0 } else { 0.5 + 0.5 * (std::f32::consts::PI * u.max(0.0)).cos() }
}

/// A bump with a flat top out to `top`, then falling smoothly to 0 at 1.
fn mesa(u: f32, top: f32) -> f32 {
    if u <= top { 1.0 } else { bell((u - top) / (1.0 - top)) }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A sheet of water a shape makes: its middle at its surface, its turn, its size (width, length), deep or waded, and
/// which shape made it.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterSheet {
    pub at: V3,
    pub yaw: f32,
    pub size: [f32; 2],
    pub deep: bool,
    pub shape: usize,
}

impl WaterSheet {
    /// Its line (a river's flowing the way it runs).
    pub fn line(&self, river: bool) -> String {
        let kind = if self.deep { "deep back 0" } else { "wade" };
        let flow = if river { " flow 2" } else { "" };
        format!("water _ {kind}{flow} at {} turn {} 0 0 size {} 1 {}", words3(self.at), num(self.yaw), num(self.size[0]), num(self.size[1]))
    }
}

/// How far a river's water lies under the ground it is cut into, and the most a river's piece of water runs.
const WATER_UNDER: f32 = 0.3;
const RIVER_PIECE: f32 = 50.0;
/// How far across a river's or a lake's bank runs for each unit of its depth: its steepest about 20 degrees (a half
/// cosine `depth` deep over `BANK_RUN * depth` is as steep as pi / (2 * BANK_RUN) at its middle), gentle enough for the
/// hero to walk in and out (where its width leaves room for it).
pub const BANK_RUN: f32 = 4.4;

/// How far down a bed `depth` deep is at `u` of its half width (or radius) `half` from its middle: level across the
/// middle, its banks a half cosine `BANK_RUN * depth` across (or the half width, when narrower).
fn bed(u: f32, half: f32, depth: f32) -> f32 {
    let bank = (BANK_RUN * depth).min(half).max(1e-3);
    depth * mesa(u, (1.0 - bank / half).max(0.0))
}

/// How much the ground beside a river or a lake rises or falls for each unit away from its edge, at the most (20
/// degrees): the banks' tops are walked onto from the ground round them.
pub const BANK_SLOPE: f32 = 0.364;

/// A point `dist` from the middle of a river (or a lake's), its half width (or radius) `half`, its banks' tops at
/// `top`: inside it, its bed; outside, the ground drawn to the banks' tops where it would be steeper than `BANK_SLOPE`
/// to them (cut down where it is higher, raised where it is lower).
fn bank(v: &mut f32, dist: f32, half: f32, top: f32, depth: f32) {
    if dist <= half {
        *v = top - bed(dist / half.max(1e-3), half, depth);
    } else {
        let rise = BANK_SLOPE * (dist - half);
        *v = v.clamp(top - rise, top + rise);
    }
}

/// The heights of `t` made from the shapes (the rules in docs/LEVEL-AI.md, Laying out a place): the ground starts at
/// `base` everywhere (or as it is, with `keep`); a hill, a ridge and a plateau raise it (a smooth bump; a plateau's top
/// flat out to 0.6 of its radius), a valley lowers it (its bottom flat across 0.35 of its width); a river and a lake
/// cut a bed under the ground as it is there (a river's in pieces of up to 50 along it, each level; its banks `bed`'s,
/// about 20 degrees at their steepest where its width leaves room) and put a sheet of water in it 0.3 under the banks'
/// tops, the ground round it drawn to them where it is steeper than 20 degrees to them (`bank`; the beds made before
/// kept); flat draws
/// the ground to `base` (flat out to 0.7 of its radius). They are made in order, each on the ground the ones before
/// made, the rivers and lakes after the others (a hill never fills a bed). The sheets of water, by the shape that made
/// them.
pub fn make_ground(t: &mut Terrain, shapes: &[Shape], base: f32, keep: bool) -> Vec<WaterSheet> {
    let cell = t.cell;
    let last = t.last();
    let n = (2 * last + 1) as usize;
    let idx = |i: i32, j: i32| ((j + last) as usize) * n + (i + last) as usize;
    let mut h: Vec<f32> = vec![0.0; n * n];
    for j in -last..=last {
        for i in -last..=last {
            h[idx(i, j)] = if keep { t.point(i, j) } else { base };
        }
    }
    let height_at = |h: &Vec<f32>, x: f32, z: f32| -> f32 {
        let (i, j) = (((x / cell).round() as i32).clamp(-last, last), ((z / cell).round() as i32).clamp(-last, last));
        h[idx(i, j)]
    };
    let mut water = Vec::new();
    // The points in the beds of the rivers and lakes made so far.
    let mut beds = vec![false; n * n];
    // The land's shapes first, then the water's: a hill made after a river never fills its bed.
    let wet = |s: &Shape| matches!(s.kind, ShapeKind::River | ShapeKind::Lake);
    let order: Vec<usize> = (0..shapes.len()).filter(|&k| !wet(&shapes[k])).chain((0..shapes.len()).filter(|&k| wet(&shapes[k]))).collect();
    for k in order {
        let s = &shapes[k];
        // The points a shape reaches: its middle (or line) and its size, with room for a bank.
        let half_len = 0.5 * s.length;
        let dir = s.run.unwrap_or([0.0, 1.0]);
        let reach = match s.kind {
            // A river's or a lake's banks reach as far as the ground is steeper than BANK_SLOPE to them.
            ShapeKind::River | ShapeKind::Lake => 1e6,
            _ if s.kind.is_line() => 0.5 * s.size + cell,
            _ => s.size + cell,
        };
        let ends = [[s.at[0] - dir[0] * half_len, s.at[1] - dir[1] * half_len], [s.at[0] + dir[0] * half_len, s.at[1] + dir[1] * half_len]];
        let (lo, hi) = if s.kind.is_line() {
            ([ends[0][0].min(ends[1][0]) - reach, ends[0][1].min(ends[1][1]) - reach], [ends[0][0].max(ends[1][0]) + reach, ends[0][1].max(ends[1][1]) + reach])
        } else {
            ([s.at[0] - reach, s.at[1] - reach], [s.at[0] + reach, s.at[1] + reach])
        };
        let range = |a: f32, b: f32| ((a / cell).floor() as i32).max(-last)..=((b / cell).ceil() as i32).min(last);
        // The river's pieces: each its own level, from the ground along its middle before it is cut.
        let mut pieces: Vec<([f32; 2], [f32; 2], f32)> = Vec::new();
        let mut lake_surface = 0.0;
        let mut in_bed: Vec<(usize, bool)> = Vec::new();
        match s.kind {
            ShapeKind::River => {
                let m = (s.length / RIVER_PIECE).ceil().max(1.0) as usize;
                for p in 0..m {
                    let (t0, t1) = (p as f32 / m as f32, (p + 1) as f32 / m as f32);
                    let a = [ends[0][0] + (ends[1][0] - ends[0][0]) * t0, ends[0][1] + (ends[1][1] - ends[0][1]) * t0];
                    let b = [ends[0][0] + (ends[1][0] - ends[0][0]) * t1, ends[0][1] + (ends[1][1] - ends[0][1]) * t1];
                    let steps = ((s.length / m as f32) / cell).ceil().max(1.0) as usize;
                    let low = (0..=steps).map(|q| q as f32 / steps as f32).map(|t| height_at(&h, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)).fold(f32::INFINITY, f32::min);
                    pieces.push((a, b, low - WATER_UNDER));
                }
            }
            ShapeKind::Lake => {
                let mut low = f32::INFINITY;
                for j in range(s.at[1] - 0.8 * s.size, s.at[1] + 0.8 * s.size) {
                    for i in range(s.at[0] - 0.8 * s.size, s.at[0] + 0.8 * s.size) {
                        if (i as f32 * cell - s.at[0]).hypot(j as f32 * cell - s.at[1]) <= 0.8 * s.size {
                            low = low.min(h[idx(i, j)]);
                        }
                    }
                }
                lake_surface = if low.is_finite() { low - WATER_UNDER } else { base - WATER_UNDER };
            }
            _ => {}
        }
        for j in range(lo[1], hi[1]) {
            for i in range(lo[0], hi[0]) {
                let (x, z) = (i as f32 * cell, j as f32 * cell);
                let v = &mut h[idx(i, j)];
                match s.kind {
                    ShapeKind::Hill => *v += s.height * bell((x - s.at[0]).hypot(z - s.at[1]) / s.size),
                    ShapeKind::Plateau => *v += s.height * mesa((x - s.at[0]).hypot(z - s.at[1]) / s.size, 0.6),
                    ShapeKind::Ridge => *v += s.height * bell(segment_distance(ends[0], ends[1], x, z) / (0.5 * s.size)),
                    ShapeKind::Valley => *v -= s.height * mesa(segment_distance(ends[0], ends[1], x, z) / (0.5 * s.size), 0.35),
                    ShapeKind::Flat => {
                        let m = mesa((x - s.at[0]).hypot(z - s.at[1]) / s.size, 0.7);
                        *v += (base - *v) * m;
                    }
                    // The beds of rivers and lakes made before are kept as they are.
                    ShapeKind::River | ShapeKind::Lake if beds[idx(i, j)] => {}
                    ShapeKind::River => {
                        // Each point by the piece nearest it.
                        let near = pieces.iter().map(|&(a, b, surface)| (segment_distance(a, b, x, z), surface)).min_by(|p, q| p.0.total_cmp(&q.0));
                        if let Some((dist, surface)) = near {
                            bank(v, dist, 0.5 * s.size, surface + WATER_UNDER, s.height);
                            in_bed.push((idx(i, j), dist <= 0.5 * s.size));
                        }
                    }
                    ShapeKind::Lake => {
                        let dist = (x - s.at[0]).hypot(z - s.at[1]);
                        bank(v, dist, s.size, lake_surface + WATER_UNDER, s.height);
                        in_bed.push((idx(i, j), dist <= s.size));
                    }
                }
                *v = v.clamp(-HIGHEST, HIGHEST);
            }
        }
        match s.kind {
            ShapeKind::River => {
                for (a, b, surface) in pieces {
                    let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                    water.push(WaterSheet { at: [0.5 * (a[0] + b[0]), surface, 0.5 * (a[1] + b[1])], yaw: yaw_of(b[0] - a[0], b[1] - a[1]), size: [s.size, l + 0.5], deep: s.deep, shape: k });
                }
            }
            ShapeKind::Lake => water.push(WaterSheet { at: [s.at[0], lake_surface, s.at[1]], yaw: 0.0, size: [2.0 * s.size, 2.0 * s.size], deep: s.deep, shape: k }),
            _ => {}
        }
        for (c, b) in in_bed {
            beds[c] |= b;
        }
    }
    for j in -last..=last {
        for i in -last..=last {
            let v = h[idx(i, j)];
            if (v - t.point(i, j)).abs() > 1e-4 {
                t.set_point(i, j, v);
            }
        }
    }
    water
}

/// The ground under each rectangle made level at the height at its middle, blended back into the ground round it over
/// `blend` (a smooth step), one after another (a later one wins where they meet): a sketch's rooms and plots on sloping
/// ground. The heights each was made level at.
pub fn level_under(t: &mut Terrain, rects: &[Rect], blend: f32) -> Vec<f32> {
    let (cell, last) = (t.cell, t.last());
    let blend = blend.max(cell);
    let mut out = Vec::new();
    for r in rects {
        let h = t.height(r.at[0], r.at[1]);
        out.push(h);
        let reach = r.half[0].hypot(r.half[1]) + blend + cell;
        let range = |a: f32| ((((a - reach) / cell).floor() as i32).max(-last))..=((((a + reach) / cell).ceil() as i32).min(last));
        for j in range(r.at[1]) {
            for i in range(r.at[0]) {
                let d = r.distance(i as f32 * cell, j as f32 * cell);
                if d >= blend {
                    continue;
                }
                let v = t.point(i, j);
                let nv = h + (v - h) * smooth(d / blend);
                if (nv - v).abs() > 1e-4 {
                    t.set_point(i, j, nv);
                }
            }
        }
    }
    out
}

// --- Paths between points ---------------------------------------------------------------------------------------------

/// A way for a path: its points on the ground (at most `le::PATH_POINTS`), how long it is, whether only a way narrower
/// than the path was found (`tight`: clear for the hero's body), the ends moved to ground a path can be on (and from
/// where), the steepest slope on it and how much of it is in wading water.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub points: Vec<V3>,
    pub length: f32,
    pub tight: bool,
    pub from_moved: Option<V3>,
    pub to_moved: Option<V3>,
    pub steepest: f32,
    pub wading: f32,
}

/// A grid spot's ground for a route: its height, whether a path of the width asked for can be there, its wading water
/// and slope.
#[derive(Clone, Copy, Debug)]
struct Spot {
    y: f32,
    ok: bool,
    wading: bool,
    slope: f32,
}

/// An entry of the open list, smallest cost first (then the order it came in).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Open {
    f: f32,
    n: u64,
    at: (i32, i32),
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.f.total_cmp(&self.f).then(o.n.cmp(&self.n))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

/// What a step between two spots costs: its length across, more for a slope (gentle ground is taken first) and three
/// times in wading water (dry ground is taken first).
fn step_cost(a: V3, b: V3, wading: bool) -> f32 {
    let d = (b[0] - a[0]).hypot(b[2] - a[2]).max(1e-3);
    let grade = (b[1] - a[1]).abs() / d;
    d * (1.0 + 3.0 * grade) * if wading { 3.0 } else { 1.0 }
}

struct Router<'a> {
    lay: &'a mut dyn Lay,
    origin: [f32; 2],
    step: f32,
    clearance: f32,
    spots: HashMap<(i32, i32), Option<Spot>>,
}

impl Router<'_> {
    fn xz(&self, c: (i32, i32)) -> [f32; 2] {
        [self.origin[0] + c.0 as f32 * self.step, self.origin[1] + c.1 as f32 * self.step]
    }

    /// The ground at a point and whether a path can be on it there: walked on, not too steep, clear of solids for
    /// its width, and no deep water or deadly ground within half its width and `EDGE_MARGIN` more round it (so a hero
    /// a little off the path's middle doesn't step in).
    fn look(&mut self, x: f32, z: f32, near_y: f32) -> Option<Spot> {
        let c = self.lay.cell(x, z, near_y)?;
        let mut ok = c.walk && c.slope <= STEEPEST && self.lay.clear([x, c.y, z], self.clearance);
        if ok {
            let r = 0.5 * self.clearance + EDGE_MARGIN;
            ok = (0..8).all(|k| {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                self.lay.cell(x + r * a.cos(), z + r * a.sin(), c.y).is_some_and(|e| e.walk)
            });
        }
        Some(Spot { y: c.y, ok, wading: c.wading, slope: c.slope })
    }

    fn spot(&mut self, c: (i32, i32), near_y: f32) -> Option<Spot> {
        if let Some(s) = self.spots.get(&c) {
            return *s;
        }
        let p = self.xz(c);
        let s = self.look(p[0], p[1], near_y);
        self.spots.insert(c, s);
        s
    }

    /// The nearest grid spot to `c` within `within` units where a path can be (`c` itself first).
    fn nearest_ok(&mut self, c: (i32, i32), near_y: f32, within: f32) -> Option<(i32, i32)> {
        let n = (within / self.step).ceil() as i32;
        let mut ring: Vec<(f32, i32, i32)> = Vec::new();
        for di in -n..=n {
            for dj in -n..=n {
                let d = (di as f32).hypot(dj as f32) * self.step;
                if d <= within + 1e-3 {
                    ring.push((d, di, dj));
                }
            }
        }
        ring.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        ring.into_iter().map(|(_, di, dj)| (c.0 + di, c.1 + dj)).find(|&q| self.spot(q, near_y).is_some_and(|s| s.ok))
    }

    /// Whether the straight way between two points (on the ground) is all ground a path can be on, each half step, and
    /// what it costs.
    fn straight(&mut self, a: V3, b: V3) -> Option<f32> {
        let d = (b[0] - a[0]).hypot(b[2] - a[2]);
        let n = (2.0 * d / self.step).ceil().max(1.0) as usize;
        let mut last = a;
        let mut cost = 0.0;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let (x, z) = (a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t);
            let s = self.look(x, z, last[1])?;
            let here = [x, s.y, z];
            if !s.ok || (s.y - last[1]).abs() > STEP_UP || !self.lay.crossable(last, here) {
                return None;
            }
            cost += step_cost(last, here, s.wading);
            last = here;
        }
        Some(cost)
    }

    /// A* from `a` to `b` (grid spots), at most `most` spots looked at: the spots of the way.
    fn search(&mut self, a: (i32, i32), b: (i32, i32), a_y: f32, bounds: [i32; 4], most: usize) -> Option<Vec<(i32, i32)>> {
        let goal = self.xz(b);
        let h = |r: &Router, c: (i32, i32)| {
            let p = r.xz(c);
            (p[0] - goal[0]).hypot(p[1] - goal[1])
        };
        let mut open = BinaryHeap::new();
        let mut best: HashMap<(i32, i32), (f32, (i32, i32))> = HashMap::new();
        let mut done: HashMap<(i32, i32), ()> = HashMap::new();
        let mut count = 0u64;
        best.insert(a, (0.0, a));
        open.push(Open { f: h(self, a), n: 0, at: a });
        let _ = self.spot(a, a_y);
        while let Some(Open { at, .. }) = open.pop() {
            if done.insert(at, ()).is_some() {
                continue;
            }
            if at == b {
                let mut way = vec![b];
                let mut c = b;
                while c != a {
                    c = best[&c].1;
                    way.push(c);
                }
                way.reverse();
                return Some(way);
            }
            if done.len() > most {
                return None;
            }
            let g = best[&at].0;
            let Some(here) = self.spots.get(&at).copied().flatten() else { continue };
            let p = self.xz(at);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let q = (at.0 + di, at.1 + dj);
                if q.0 < bounds[0] || q.0 > bounds[2] || q.1 < bounds[1] || q.1 > bounds[3] || done.contains_key(&q) {
                    continue;
                }
                // A diagonal step only where both spots beside it can have the path too.
                if di != 0 && dj != 0 && !(self.spot((at.0 + di, at.1), here.y).is_some_and(|s| s.ok) && self.spot((at.0, at.1 + dj), here.y).is_some_and(|s| s.ok)) {
                    continue;
                }
                let Some(s) = self.spot(q, here.y) else { continue };
                if !s.ok || (s.y - here.y).abs() > STEP_UP {
                    continue;
                }
                let qp = self.xz(q);
                let (pa, pb) = ([p[0], here.y, p[1]], [qp[0], s.y, qp[1]]);
                if !self.lay.crossable(pa, pb) {
                    continue;
                }
                let ng = g + step_cost(pa, pb, s.wading);
                if best.get(&q).is_none_or(|(old, _)| ng < *old - 1e-5) {
                    best.insert(q, (ng, at));
                    count += 1;
                    open.push(Open { f: ng + h(self, q), n: count, at: q });
                }
            }
        }
        None
    }
}

/// The most grid spots a route looks at.
pub const ROUTE_MOST: usize = 250_000;
/// How far an end is moved to ground a path can be on.
pub const END_REACH: f32 = 12.0;

/// A way on the ground from `from` to `to` for a path `width` across (A* on a grid `step` apart), as `Route` says.
/// Refused when an end has no ground a path can be on within `END_REACH`, or no way is found (even one only the hero's
/// body fits along), with what to do.
pub fn route(lay: &mut dyn Lay, from: V3, to: V3, width: f32, step: f32) -> Result<Route, Failed> {
    let step = step.clamp(0.5, 4.0);
    let mut last_why = String::new();
    for (tight, clearance) in [(false, width.max(BODY)), (true, BODY)] {
        if tight && width <= BODY {
            break;
        }
        let mut r = Router { lay: &mut *lay, origin: [from[0], from[2]], step, clearance, spots: HashMap::new() };
        let a0 = (0, 0);
        let b0 = (((to[0] - from[0]) / step).round() as i32, ((to[2] - from[2]) / step).round() as i32);
        let Some(a) = r.nearest_ok(a0, from[1], END_REACH) else {
            last_why = format!("there is no ground a path {} wide can be on within {END_REACH} of its start {}", num(clearance), words3(from));
            continue;
        };
        let a_y = r.spot(a, from[1]).map_or(from[1], |s| s.y);
        let Some(b) = r.nearest_ok(b0, to[1], END_REACH) else {
            last_why = format!("there is no ground a path {} wide can be on within {END_REACH} of its end {}", num(clearance), words3(to));
            continue;
        };
        let reach = (0.75 * (from[0] - to[0]).hypot(from[2] - to[2])).max(40.0);
        let lo = [from[0].min(to[0]) - reach, from[2].min(to[2]) - reach];
        let hi = [from[0].max(to[0]) + reach, from[2].max(to[2]) + reach];
        let bounds = [((lo[0] - from[0]) / step).floor() as i32, ((lo[1] - from[2]) / step).floor() as i32, ((hi[0] - from[0]) / step).ceil() as i32, ((hi[1] - from[2]) / step).ceil() as i32];
        let Some(way) = r.search(a, b, a_y, bounds, ROUTE_MOST) else {
            last_why = format!("no way on the ground was found from {} to {} for a path {} wide (walls, solids, deep water, deadly ground, steep ground or a step over {STEP_UP} in between)", words3(from), words3(to), num(clearance));
            continue;
        };
        let mut pts: Vec<V3> = way
            .iter()
            .map(|&c| {
                let p = r.xz(c);
                [p[0], r.spots.get(&c).copied().flatten().map_or(0.0, |s| s.y), p[1]]
            })
            .collect();
        if pts.len() == 1 {
            let q = pts[0];
            pts.push(q);
        }
        // Pulled straight where the straight way is ground a path can be on and costs no more than the grid's.
        let costs: Vec<f32> = std::iter::once(0.0).chain(pts.windows(2).scan(0.0, |acc, w| {
            *acc += step_cost(w[0], w[1], false);
            Some(*acc)
        })).collect();
        let mut out = vec![pts[0]];
        let mut i = 0;
        while i + 1 < pts.len() {
            let mut j = i + 1;
            let mut k = j + 1;
            while k < pts.len() && k - i <= 80 {
                match r.straight(pts[i], pts[k]) {
                    Some(c) if c <= (costs[k] - costs[i]) * 1.05 + 0.5 => j = k,
                    _ => {}
                }
                k += 1;
            }
            out.push(pts[j]);
            i = j;
        }
        // At most the path's points: fewer, where the way bends least.
        let mut eps = 0.25 * step;
        let mut short = out.clone();
        while short.len() > le::PATH_POINTS {
            short = simplify(&out, eps);
            eps *= 1.5;
        }
        let out = short;
        let mut steepest: f32 = 0.0;
        let mut wading = 0.0;
        for w in out.windows(2) {
            let d = (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]).max(1e-3);
            steepest = steepest.max(((w[1][1] - w[0][1]).abs() / d).atan().to_degrees());
        }
        for (k, c) in way.iter().enumerate().skip(1) {
            if r.spots.get(c).copied().flatten().is_some_and(|s| s.wading) {
                wading += (pts[k][0] - pts[k - 1][0]).hypot(pts[k][2] - pts[k - 1][2]);
            }
            if let Some(s) = r.spots.get(c).copied().flatten() {
                steepest = steepest.max(s.slope.min(STEEPEST));
            }
        }
        let length = out.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]).hypot(w[1][1] - w[0][1])).sum();
        let first = out[0];
        let end = *out.last().unwrap_or(&first);
        let moved = |p: V3, q: V3| ((p[0] - q[0]).hypot(p[2] - q[2]) > 0.5 * step).then_some(q);
        return Ok(Route { from_moved: moved(from, first), to_moved: moved(to, end), points: out, length, tight, steepest, wading });
    }
    Err(fail(last_why, "move the ends onto open ground (--level-query WORLD free X Y Z SIZE finds some), make the path narrower, or open a way: a bridge or steps over what is in between, a gap in a wall"))
}

/// Fewer points (Ramer-Douglas-Peucker on the ground): those within `eps` of the line between their neighbours kept
/// left out. The ends are kept.
fn simplify(pts: &[V3], eps: f32) -> Vec<V3> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let (k, d) = pts[1..pts.len() - 1].iter().enumerate().map(|(k, p)| (k + 1, segment_distance([a[0], a[2]], [b[0], b[2]], p[0], p[2]))).fold((0, -1.0), |m, x| if x.1 > m.1 { x } else { m });
    if d <= eps {
        return vec![a, b];
    }
    let mut left = simplify(&pts[..=k], eps);
    let right = simplify(&pts[k..], eps);
    left.pop();
    left.extend(right);
    left
}

/// A path piece's line through points on the ground (its place the first, the points from it).
pub fn path_line(points: &[V3], look: &str, width: f32) -> String {
    let o = points.first().copied().unwrap_or([0.0; 3]);
    let rest: Vec<String> = points.iter().map(|p| words3([p[0] - o[0], p[1] - o[1], p[2] - o[2]])).collect();
    format!("path _ {look} width {} at {} points {}", num(width), words3(o), rest.join(" "))
}

// --- Scattering by rules ----------------------------------------------------------------------------------------------

/// Near water (within D) or away from it (no water within D).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WaterRule {
    Near(f32),
    Away(f32),
}

/// What a scattered thing is kept near or away from: a piece of the level (a path by its curve, anything else by its
/// place) or a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum From {
    Piece(u32),
    Point([f32; 2]),
}

/// How each scattered thing is turned: as given, a random yaw, or one yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    Keep,
    Random,
    Yaw(f32),
}

/// The rules of a scatter.
#[derive(Clone, Debug, PartialEq)]
pub struct Scatter {
    pub count: usize,
    pub area: Area,
    pub seed: u64,
    /// At least this far apart (their places).
    pub apart: f32,
    /// The thing's footprint across (for the ground it stands on and what it is kept clear of).
    pub size: f32,
    /// Kept off every path of the level, `path_gap` from its edge.
    pub off_paths: bool,
    pub path_gap: f32,
    pub water: Option<WaterRule>,
    /// The steepest ground it goes on, in degrees.
    pub slope: Option<f32>,
    pub near: Vec<(From, f32)>,
    pub away: Vec<(From, f32)>,
    /// Kept out of these (the layout's rooms and plots).
    pub keep_out: Vec<Rect>,
    pub turn: Turn,
    /// Its size times a number from the first to the second.
    pub scale: Option<(f32, f32)>,
    /// How many places are tried at most (else 40 for each asked).
    pub tries: Option<usize>,
    /// Whether each place is tested as part 79's placements are (dry, level-enough ground, clear of walls, solids and
    /// the level's pieces): yes for a piece; plants are only kept on ground.
    pub stand: bool,
}

impl Scatter {
    pub fn new(count: usize, area: Area) -> Self {
        Scatter { count, area, seed: 1, apart: 0.0, size: 1.0, off_paths: true, path_gap: 1.0, water: None, slope: None, near: Vec::new(), away: Vec::new(), keep_out: Vec::new(), turn: Turn::Keep, scale: None, tries: None, stand: true }
    }
}

/// A scattered thing's place, yaw and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scattered {
    pub at: V3,
    pub yaw: f32,
    pub scale: f32,
}

/// What a scatter came to: the places, how many it tried, and how many it turned away by each rule.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScatterOutcome {
    pub spots: Vec<Scattered>,
    pub tried: usize,
    pub refused: BTreeMap<&'static str, usize>,
}

/// The most a scatter puts down.
pub const SCATTER_MOST: usize = 500;

/// How far (x, z) is from what a rule names (None: a piece the level hasn't).
fn from_distance(e: &Edits, f: &From, x: f32, z: f32) -> Option<f32> {
    match f {
        From::Point(p) => Some((p[0] - x).hypot(p[1] - z)),
        From::Piece(id) => match e.pieces.get(id)? {
            Piece::Path(p) => {
                let c: Vec<[f32; 2]> = p.curve(0.5).iter().map(|q| [q[0], q[2]]).collect();
                Some((polyline_distance(&c, x, z) - 0.5 * p.width).max(0.0))
            }
            p => {
                let at = p.place().at;
                Some((at[0] - x).hypot(at[2] - z))
            }
        },
    }
}

/// N places by the rules, from the seed (the same rules on the same world give the same places): places are drawn
/// evenly over the area, one after another, each tried against the rules in a fixed order (the cheap ones first: kept
/// apart, kept out, off paths, near and away from pieces, then the ground: slope, standing, water) until N are found or
/// the tries run out. Each draw takes four numbers of the stream (x, z, yaw, scale), whether it is kept or not.
pub fn scatter(s: &Scatter, e: &Edits, lay: &mut dyn Lay) -> Result<ScatterOutcome, Failed> {
    if s.count == 0 || s.count > SCATTER_MOST {
        return Err(fail(format!("a scatter puts down 1 to {SCATTER_MOST} things, not {}", s.count), format!("give \"count\" from 1 to {SCATTER_MOST}")));
    }
    for (f, _) in s.near.iter().chain(&s.away) {
        if let From::Piece(id) = f {
            if !e.pieces.contains_key(id) {
                return Err(fail(format!("there is no piece {id} to keep things near or away from"), "name a piece the world has (or a point [x, z])"));
            }
        }
    }
    let paths: Vec<(Vec<[f32; 2]>, f32)> = if s.off_paths {
        e.pieces.values().filter_map(|p| if let Piece::Path(x) = p { Some((x.curve(0.5).iter().map(|q| [q[0], q[2]]).collect(), 0.5 * x.width)) } else { None }).collect()
    } else {
        Vec::new()
    };
    let mut rng = Stream::new(s.seed);
    let mut out = ScatterOutcome::default();
    let tries = s.tries.unwrap_or(40 * s.count).max(s.count);
    let r = 0.5 * s.size;
    let no = |out: &mut ScatterOutcome, why: &'static str| *out.refused.entry(why).or_default() += 1;
    while out.spots.len() < s.count && out.tried < tries {
        out.tried += 1;
        let (x, z) = s.area.pick(&mut rng);
        let (yaw_u, scale_u) = (rng.unit(), rng.unit());
        if !s.area.contains(x, z) {
            no(&mut out, "area");
            continue;
        }
        if out.spots.iter().any(|q| (q.at[0] - x).hypot(q.at[2] - z) < s.apart) {
            no(&mut out, "apart");
            continue;
        }
        if s.keep_out.iter().any(|k| k.distance(x, z) < r) {
            no(&mut out, "kept out");
            continue;
        }
        if paths.iter().any(|(c, half)| polyline_distance(c, x, z) < half + s.path_gap + r) {
            no(&mut out, "path");
            continue;
        }
        if !s.near.iter().all(|(f, d)| from_distance(e, f, x, z).is_some_and(|v| v <= *d)) {
            no(&mut out, "near");
            continue;
        }
        if s.away.iter().any(|(f, d)| from_distance(e, f, x, z).is_some_and(|v| v < *d)) {
            no(&mut out, "away");
            continue;
        }
        let Some(c) = lay.cell(x, z, 1.0e4) else {
            no(&mut out, "ground");
            continue;
        };
        if !c.walk || c.wading {
            no(&mut out, "water");
            continue;
        }
        if c.slope > s.slope.unwrap_or(STEEPEST) {
            no(&mut out, "slope");
            continue;
        }
        let feet = if s.stand {
            match lay.placing().stand(e, x, z, c.y, s.size) {
                Ok(f) => f,
                Err(_) => {
                    no(&mut out, "ground");
                    continue;
                }
            }
        } else {
            [x, c.y, z]
        };
        match s.water {
            Some(WaterRule::Near(d)) if lay.water_within(x, z, d).is_none() => {
                no(&mut out, "water");
                continue;
            }
            Some(WaterRule::Away(d)) if lay.water_within(x, z, d).is_some() => {
                no(&mut out, "water");
                continue;
            }
            _ => {}
        }
        let yaw = match s.turn {
            Turn::Keep => 0.0,
            Turn::Random => tidy_yaw((yaw_u * 360.0 - 180.0).round()),
            Turn::Yaw(y) => tidy_yaw(y),
        };
        let scale = s.scale.map_or(1.0, |(a, b)| ((a + (b - a) * scale_u) * 100.0).round() / 100.0);
        out.spots.push(Scattered { at: [(feet[0] * 100.0).round() / 100.0, (feet[1] * 100.0).round() / 100.0, (feet[2] * 100.0).round() / 100.0], yaw, scale });
    }
    Ok(out)
}

// --- Rooms and streets from a sketch ----------------------------------------------------------------------------------

/// A side of an axis-aligned room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    North,
    South,
    East,
    West,
}

impl Side {
    pub fn word(self) -> &'static str {
        match self {
            Side::North => "north",
            Side::South => "south",
            Side::East => "east",
            Side::West => "west",
        }
    }

    pub fn from_word(w: &str) -> Option<Side> {
        [Side::North, Side::South, Side::East, Side::West].into_iter().find(|s| s.word() == w)
    }

    /// The way out through it (north is -z).
    fn out(self) -> [f32; 2] {
        match self {
            Side::North => [0.0, -1.0],
            Side::South => [0.0, 1.0],
            Side::East => [1.0, 0.0],
            Side::West => [-1.0, 0.0],
        }
    }
}

/// A room: its box (x0, z0, x1, z1) and its door (a side, and where along it: x for north and south, z for east and
/// west; None: the side's middle). No door side: the side nearest a street.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub rect: [f32; 4],
    pub door: Option<(Side, Option<f32>)>,
}

/// A street: its points on the ground (x, z) and its width.
#[derive(Clone, Debug, PartialEq)]
pub struct Street {
    pub points: Vec<[f32; 2]>,
    pub width: f32,
}

/// A plot for a house: its middle, its size (width along its front, depth back from it), its yaw (its front faces the
/// street), and the street it is on.
#[derive(Clone, Debug, PartialEq)]
pub struct Plot {
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub yaw: f32,
    pub street: Option<usize>,
}

impl Plot {
    pub fn rect(&self) -> Rect {
        Rect { at: self.at, half: [0.5 * self.size[0], 0.5 * self.size[1]], yaw: self.yaw }
    }

    /// The middle of its front edge (toward the street).
    pub fn front(&self) -> [f32; 2] {
        let (s, c) = self.yaw.to_radians().sin_cos();
        [self.at[0] + s * 0.5 * self.size[1], self.at[1] + c * 0.5 * self.size[1]]
    }
}

/// What a sketch makes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub rooms: Vec<Room>,
    pub streets: Vec<Street>,
    pub plots: Vec<Plot>,
}

/// The characters a sketch's grid takes.
pub const GRID_WORDS: &str = "'-' or '=' a street running east-west, '|' one running north-south, '+' where they cross, '#' a room, 'D' a room's door \
(on its outline), 'P' a plot, '.' or a space open ground; the first row is the north (-z), the first column the west (-x)";

/// The 4-joined groups of the cells holding one of `chars`, each as its cells.
fn groups(rows: &[Vec<char>], chars: &[char]) -> Vec<Vec<(usize, usize)>> {
    let h = rows.len();
    let mut seen = vec![vec![false; rows.iter().map(Vec::len).max().unwrap_or(0)]; h];
    let mut out = Vec::new();
    for r in 0..h {
        for c in 0..rows[r].len() {
            if seen[r][c] || !chars.contains(&rows[r][c]) {
                continue;
            }
            let mut group = Vec::new();
            let mut stack = vec![(r, c)];
            seen[r][c] = true;
            while let Some((y, x)) = stack.pop() {
                group.push((y, x));
                let mut near = vec![(y + 1, x), (y, x + 1)];
                if y > 0 {
                    near.push((y - 1, x));
                }
                if x > 0 {
                    near.push((y, x - 1));
                }
                for (ny, nx) in near {
                    if ny < h && nx < rows[ny].len() && !seen[ny][nx] && chars.contains(&rows[ny][nx]) {
                        seen[ny][nx] = true;
                        stack.push((ny, nx));
                    }
                }
            }
            group.sort();
            out.push(group);
        }
    }
    out
}

/// A grid sketch read (`GRID_WORDS`): each character a square `cell` across, the grid's middle at `at`. Rooms are each
/// group of `#` and `D` (its box; a `D` on its outline puts its door there), plots each group of `P` (facing the
/// nearest street), streets each run of street characters along a row (east-west) or a column (north-south) two or more
/// long, over its squares (on to the middle of the square past an end where a street the other way is); runs side by
/// side over the same squares are one street as wide as they are together, else a street is `street_width` wide (the
/// cell when None).
pub fn read_grid(lines: &[String], at: [f32; 2], cell: f32, street_width: Option<f32>) -> Result<Plan, Failed> {
    if !(0.5..=50.0).contains(&cell) {
        return Err(fail(format!("a sketch's cell {cell} isn't from 0.5 to 50"), "give \"cell\": how many units each character is (4 when left out)"));
    }
    let rows: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();
    let (h, w) = (rows.len(), rows.iter().map(Vec::len).max().unwrap_or(0));
    if h == 0 || w == 0 {
        return Err(fail("the sketch's grid is empty", format!("give \"grid\": a list of rows of characters ({GRID_WORDS})")));
    }
    for (r, row) in rows.iter().enumerate() {
        if let Some(ch) = row.iter().find(|c| !matches!(c, '-' | '=' | '|' | '+' | '#' | 'D' | 'P' | '.' | ' ')) {
            return Err(fail(format!("row {r} of the sketch has a '{ch}', which a sketch doesn't take"), format!("use only: {GRID_WORDS}")));
        }
    }
    let middle = |r: usize, c: usize| [at[0] + (c as f32 - 0.5 * (w as f32 - 1.0)) * cell, at[1] + (r as f32 - 0.5 * (h as f32 - 1.0)) * cell];
    let get = |r: i64, c: i64| -> char { if r < 0 || c < 0 { ' ' } else { rows.get(r as usize).and_then(|x| x.get(c as usize)).copied().unwrap_or(' ') } };
    let ew = |ch: char| matches!(ch, '-' | '=' | '+');
    let ns = |ch: char| matches!(ch, '|' | '+');
    let mut plan = Plan::default();
    // Runs along rows (east-west) and columns (north-south): (fixed row or column, first, last).
    let mut runs_ew: Vec<(usize, usize, usize)> = Vec::new();
    for (r, row) in rows.iter().enumerate() {
        let mut c = 0;
        while c < row.len() {
            if ew(row[c]) {
                let s = c;
                while c < row.len() && ew(row[c]) {
                    c += 1;
                }
                if c - s >= 2 {
                    runs_ew.push((r, s, c - 1));
                }
            } else {
                c += 1;
            }
        }
    }
    let mut runs_ns: Vec<(usize, usize, usize)> = Vec::new();
    for c in 0..w {
        let mut r = 0;
        while r < h {
            if ns(get(r as i64, c as i64)) {
                let s = r;
                while r < h && ns(get(r as i64, c as i64)) {
                    r += 1;
                }
                if r - s >= 2 {
                    runs_ns.push((c, s, r - 1));
                }
            } else {
                r += 1;
            }
        }
    }
    // Side by side over the same squares: one street.
    let merge = |runs: Vec<(usize, usize, usize)>| -> Vec<(usize, usize, usize, usize)> {
        let mut out: Vec<(usize, usize, usize, usize)> = Vec::new();
        for (k, s, e) in runs {
            match out.iter_mut().find(|o| o.1 + 1 == k && o.2 == s && o.3 == e) {
                Some(o) => o.1 = k,
                None => out.push((k, k, s, e)),
            }
        }
        out
    };
    // An end that meets a street the other way (its square just past the end) goes on to that square's middle; a free
    // end goes on half a square, to the edge of its last square.
    let width_of = |k0: usize, k1: usize| if k1 > k0 { cell * (k1 - k0 + 1) as f32 } else { street_width.unwrap_or(cell) };
    for (k0, k1, s, e) in merge(runs_ew) {
        let z = 0.5 * (middle(k0, 0)[1] + middle(k1, 0)[1]);
        let meets = |c: i64| (k0..=k1).any(|r| ns(get(r as i64, c)));
        let x0 = middle(0, s)[0] - if meets(s as i64 - 1) { cell } else { 0.5 * cell };
        let x1 = middle(0, e)[0] + if meets(e as i64 + 1) { cell } else { 0.5 * cell };
        plan.streets.push(Street { points: vec![[x0, z], [x1, z]], width: width_of(k0, k1) });
    }
    for (k0, k1, s, e) in merge(runs_ns) {
        let x = 0.5 * (middle(0, k0)[0] + middle(0, k1)[0]);
        let meets = |r: i64| (k0..=k1).any(|c| ew(get(r, c as i64)));
        let z0 = middle(s, 0)[1] - if meets(s as i64 - 1) { cell } else { 0.5 * cell };
        let z1 = middle(e, 0)[1] + if meets(e as i64 + 1) { cell } else { 0.5 * cell };
        plan.streets.push(Street { points: vec![[x, z0], [x, z1]], width: width_of(k0, k1) });
    }
    let bounds = |g: &[(usize, usize)]| {
        let (r0, r1) = (g.iter().map(|q| q.0).min().unwrap_or(0), g.iter().map(|q| q.0).max().unwrap_or(0));
        let (c0, c1) = (g.iter().map(|q| q.1).min().unwrap_or(0), g.iter().map(|q| q.1).max().unwrap_or(0));
        let (a, b) = (middle(r0, c0), middle(r1, c1));
        ([a[0] - 0.5 * cell, a[1] - 0.5 * cell, b[0] + 0.5 * cell, b[1] + 0.5 * cell], (r0, r1, c0, c1))
    };
    for g in groups(&rows, &['#', 'D']) {
        let (rect, (r0, r1, c0, c1)) = bounds(&g);
        let door = g.iter().find(|&&(r, c)| rows[r][c] == 'D').map(|&(r, c)| {
            let m = middle(r, c);
            if r == r0 && r1 > r0 || (r == r0 && r == r1 && c != c0 && c != c1) {
                (Side::North, Some(m[0]))
            } else if r == r1 && r1 > r0 {
                (Side::South, Some(m[0]))
            } else if c == c0 {
                (Side::West, Some(m[1]))
            } else {
                (Side::East, Some(m[1]))
            }
        });
        plan.rooms.push(Room { rect, door });
    }
    for g in groups(&rows, &['P']) {
        let (rect, _) = bounds(&g);
        let at = [0.5 * (rect[0] + rect[2]), 0.5 * (rect[1] + rect[3])];
        let (w, d) = (rect[2] - rect[0], rect[3] - rect[1]);
        // Facing the nearest street: its width along the side that faces it.
        let near = plan.streets.iter().enumerate().map(|(k, s)| (k, polyline_distance(&s.points, at[0], at[1]))).min_by(|a, b| a.1.total_cmp(&b.1));
        let (yaw, street) = match near {
            Some((k, _)) => {
                let q = nearest_point(&plan.streets[k].points, at[0], at[1]);
                let (dx, dz) = (q[0] - at[0], q[1] - at[1]);
                let yaw = if dx.abs() > dz.abs() { if dx > 0.0 { 90.0 } else { -90.0 } } else if dz > 0.0 { 0.0 } else { 180.0 };
                (yaw, Some(k))
            }
            None => (0.0, None),
        };
        let size = if yaw == 0.0 || yaw == 180.0 { [w, d] } else { [d, w] };
        plan.plots.push(Plot { at, size, yaw, street });
    }
    Ok(plan)
}

/// The nearest point to (x, z) on the line through `pts`.
pub fn nearest_point(pts: &[[f32; 2]], x: f32, z: f32) -> [f32; 2] {
    let mut best = (f32::INFINITY, pts.first().copied().unwrap_or([x, z]));
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dz * dz;
        let t = if l2 < 1e-9 { 0.0 } else { (((x - a[0]) * dx + (z - a[1]) * dz) / l2).clamp(0.0, 1.0) };
        let q = [a[0] + t * dx, a[1] + t * dz];
        let d = (q[0] - x).hypot(q[1] - z);
        if d < best.0 {
            best = (d, q);
        }
    }
    best.1
}

/// Plots put along streets: each `size` (its width along the street, its depth back from it), one every `every` units
/// (its width and the gap when None) along each straight piece of a street, `gap` back from the street's edge and from
/// each other, on both sides (`side` 0), or only its left (1) or right (-1) as it runs, facing it; none where it would
/// overlap a room, another plot or a street (with `gap` round it). At most `most`.
pub fn plots_along(plan: &Plan, size: [f32; 2], gap: f32, every: Option<f32>, side: i32, most: usize) -> Vec<Plot> {
    let mut out: Vec<Plot> = Vec::new();
    let every = every.unwrap_or(size[0] + gap).max(0.5);
    let rooms: Vec<Rect> = plan.rooms.iter().map(|r| Rect::corners(r.rect[0], r.rect[1], r.rect[2], r.rect[3])).collect();
    for (k, s) in plan.streets.iter().enumerate() {
        for w in s.points.windows(2) {
            let (a, b) = (w[0], w[1]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            if l < size[0] {
                continue;
            }
            let dir = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            let left = [dir[1], -dir[0]];
            let mut t = 0.5 * size[0] + gap;
            while t + 0.5 * size[0] <= l - gap + 1e-3 {
                for sgn in [1.0f32, -1.0] {
                    if (side == 1 && sgn < 0.0) || (side == -1 && sgn > 0.0) {
                        continue;
                    }
                    let off = 0.5 * s.width + gap + 0.5 * size[1];
                    let at = [a[0] + dir[0] * t + sgn * left[0] * off, a[1] + dir[1] * t + sgn * left[1] * off];
                    let plot = Plot { at, size, yaw: yaw_of(-sgn * left[0], -sgn * left[1]), street: Some(k) };
                    let r = plot.rect();
                    let clear = !rooms.iter().any(|q| q.overlaps(&r, 0.5 * gap))
                        && !out.iter().chain(&plan.plots).any(|p| p.rect().overlaps(&r, 0.5 * gap - 1e-3))
                        && !plan.streets.iter().any(|st| street_hits(st, &r, 0.5 * gap));
                    if clear && out.len() < most {
                        out.push(plot);
                    }
                }
                t += every;
            }
        }
    }
    out
}

/// Whether a street (its strip) comes within `margin` of a rectangle.
fn street_hits(s: &Street, r: &Rect, margin: f32) -> bool {
    s.points.windows(2).any(|w| {
        let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let n = (l / 0.5).ceil().max(1.0) as usize;
        (0..=n).any(|k| {
            let t = k as f32 / n as f32;
            r.distance(w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t) < 0.5 * s.width + margin - 1e-3
        })
    })
}

/// The door side of a room: its own, else the side whose middle is nearest a street (south with none).
pub fn door_side(room: &Room, streets: &[Street]) -> (Side, f32) {
    let [x0, z0, x1, z1] = room.rect;
    let along = |s: Side| match s {
        Side::North | Side::South => 0.5 * (x0 + x1),
        _ => 0.5 * (z0 + z1),
    };
    if let Some((s, at)) = room.door {
        return (s, at.unwrap_or(along(s)));
    }
    let mids = [(Side::North, [0.5 * (x0 + x1), z0]), (Side::South, [0.5 * (x0 + x1), z1]), (Side::East, [x1, 0.5 * (z0 + z1)]), (Side::West, [x0, 0.5 * (z0 + z1)])];
    let best = mids.iter().map(|(s, m)| (*s, streets.iter().map(|st| polyline_distance(&st.points, m[0], m[1])).fold(f32::INFINITY, f32::min))).min_by(|a, b| a.1.total_cmp(&b.1));
    let s = match best {
        Some((s, d)) if d.is_finite() => s,
        _ => Side::South,
    };
    (s, along(s))
}

/// A building kit's piece (part 56): the thing (scenery or a model of a disc world) and its box (width along its own
/// x, height, depth along its own z) at size 1.
#[derive(Clone, Debug, PartialEq)]
pub struct KitPart {
    pub thing: Thing,
    pub size: V3,
}

impl KitPart {
    /// Its words after `add ID`.
    pub fn words(&self) -> String {
        match self.thing {
            Thing::Scenery { pack, tree, leaf, piece } => format!("scenery {pack} {tree} {leaf} {piece}"),
            Thing::Model { pack, object } => format!("model {pack} {object}"),
            Thing::Character { region, ordinal } => format!("character {region} {ordinal}"),
            Thing::Item { id } => format!("item {id}"),
            Thing::SceneryNear { .. } => String::new(),
        }
    }
}

/// A building kit: its wall, and its floor and roof if it has them.
#[derive(Clone, Debug, PartialEq)]
pub struct Kit {
    pub wall: KitPart,
    pub floor: Option<KitPart>,
    pub roof: Option<KitPart>,
}

/// What a room's line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Wall,
    Floor,
    Roof,
    Door,
}

impl Role {
    pub fn word(self) -> &'static str {
        match self {
            Role::Wall => "wall",
            Role::Floor => "floor",
            Role::Roof => "roof",
            Role::Door => "door",
        }
    }
}

/// The widest a room's door gap is, and the least.
pub const DOOR_GAP: f32 = 3.5;

/// A room's lines from a kit, on ground at height `y`: its walls round its box, each side as few of the kit's walls as
/// cover it, stretched along to fit (solid by their boxes), with a gap of `DOOR_GAP` for its door on its door side
/// (`door`: the side and where along it); its floor (stretched over its box) and, with `roof`, its roof on the walls,
/// a little wider; and a point just outside its door, facing out. Each with what it is.
pub fn room_lines(room: &Room, door: (Side, f32), kit: &Kit, y: f32, roof: bool) -> Vec<(Role, String)> {
    let [x0, z0, x1, z1] = room.rect;
    let (w, d) = (x1 - x0, z1 - z0);
    let mut out = Vec::new();
    let wall = &kit.wall;
    let ww = wall.size[0].max(0.25);
    let piece = |part: &KitPart, at: V3, yaw: f32, size: V3| format!("add _ {} at {} turn {} 0 0 size {} solid box", part.words(), words3(at), num(yaw), words3(size));
    for side in [Side::North, Side::South, Side::West, Side::East] {
        // The side's ends along it, the fixed coordinate, and the yaw its walls take (along x: 0; along z: 90).
        let (a, b, fixed, yaw) = match side {
            Side::North => (x0, x1, z0, 0.0),
            Side::South => (x0, x1, z1, 0.0),
            Side::West => (z0, z1, x0, 90.0),
            Side::East => (z0, z1, x1, 90.0),
        };
        let mut runs = vec![(a, b)];
        if side == door.0 {
            let gap = DOOR_GAP.min(0.8 * (b - a));
            let m = door.1.clamp(a + 0.5 * gap, b - 0.5 * gap);
            runs = vec![(a, m - 0.5 * gap), (m + 0.5 * gap, b)];
        }
        for (s, e) in runs {
            let l = e - s;
            if l < 0.25 {
                continue;
            }
            let n = (l / ww).round().max(1.0);
            let stretch = l / (n * ww);
            for k in 0..n as usize {
                let c = s + (k as f32 + 0.5) * l / n;
                let at = if yaw == 0.0 { [c, y, fixed] } else { [fixed, y, c] };
                out.push((Role::Wall, piece(wall, at, yaw, [stretch, 1.0, 1.0])));
            }
        }
    }
    if let Some(f) = &kit.floor {
        out.push((Role::Floor, piece(f, [0.5 * (x0 + x1), y, 0.5 * (z0 + z1)], 0.0, [w / f.size[0].max(0.1), 1.0, d / f.size[2].max(0.1)])));
    }
    if let (true, Some(r)) = (roof, &kit.roof) {
        out.push((Role::Roof, piece(r, [0.5 * (x0 + x1), y + wall.size[1], 0.5 * (z0 + z1)], 0.0, [(w + 2.0) / r.size[0].max(0.1), 1.0, (d + 2.0) / r.size[2].max(0.1)])));
    }
    let o = door.0.out();
    let (mx, mz) = match door.0 {
        Side::North | Side::South => (door.1, if door.0 == Side::North { z0 } else { z1 }),
        _ => (if door.0 == Side::West { x0 } else { x1 }, door.1),
    };
    let at = [mx + o[0] * (0.5 * wall.size[2] + 2.0), y, mz + o[1] * (0.5 * wall.size[2] + 2.0)];
    out.push((Role::Door, format!("point _ at {} turn {} 0 0", words3(at), num(yaw_of(o[0], o[1])))));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_place::Wall;

    /// A synthetic world: ground at `height(x, z)`, solid boxes (x0, z0, x1, z1), a pond of deep water and a ford of
    /// wading water (each x, z, radius), and a wall along x = 60 from z -100 to 100 with a gap at z 0 to 6.
    struct Synth {
        boxes: Vec<[f32; 4]>,
        deep: Vec<(f32, f32, f32)>,
        wade: Vec<(f32, f32, f32)>,
        wall: bool,
        hill: Option<(f32, f32, f32, f32)>,
    }

    impl Synth {
        fn new() -> Self {
            Synth { boxes: Vec::new(), deep: Vec::new(), wade: Vec::new(), wall: false, hill: None }
        }

        fn height(&self, x: f32, z: f32) -> f32 {
            self.hill.map_or(0.0, |(hx, hz, r, h)| h * bell((x - hx).hypot(z - hz) / r))
        }

        fn in_box(&self, x: f32, z: f32, r: f32) -> bool {
            self.boxes.iter().any(|b| Rect::corners(b[0], b[1], b[2], b[3]).distance(x, z) < r)
        }
    }

    impl Ground for Synth {
        fn floor(&mut self, x: f32, z: f32, _: f32) -> Option<f32> {
            Some(self.height(x, z))
        }
        fn stand(&mut self, e: &Edits, x: f32, z: f32, _: f32, size: f32) -> Result<V3, String> {
            if self.in_box(x, z, 0.5 * size) {
                return Err("a solid is there".into());
            }
            for (id, p) in &e.pieces {
                if matches!(p, Piece::Lamp(_)) && (p.place().at[0] - x).hypot(p.place().at[2] - z) < 0.5 + 0.5 * size {
                    return Err(format!("piece {id} is there"));
                }
            }
            Ok([x, self.height(x, z), z])
        }
        fn wall(&mut self, _: &Edits, _: V3, _: f32) -> Option<Wall> {
            None
        }
        fn catalog_size(&mut self, _: &Thing) -> Option<V3> {
            None
        }
    }

    impl Lay for Synth {
        fn cell(&mut self, x: f32, z: f32, _: f32) -> Option<Cell> {
            let deep = self.deep.iter().any(|&(px, pz, r)| (x - px).hypot(z - pz) < r);
            let wading = self.wade.iter().any(|&(px, pz, r)| (x - px).hypot(z - pz) < r);
            let e = 0.5;
            let gx = (self.height(x + e, z) - self.height(x - e, z)) / (2.0 * e);
            let gz = (self.height(x, z + e) - self.height(x, z - e)) / (2.0 * e);
            Some(Cell { y: self.height(x, z), walk: !deep, wading, slope: gx.hypot(gz).atan().to_degrees() })
        }
        fn clear(&mut self, p: V3, size: f32) -> bool {
            !self.in_box(p[0], p[2], 0.5 * size)
        }
        fn crossable(&mut self, a: V3, b: V3) -> bool {
            if !self.wall {
                return true;
            }
            // The wall along x = 60, its gap at z 0 to 6.
            let crosses = (a[0] - 60.0) * (b[0] - 60.0) < 0.0 || ((a[0] - 60.0).abs() < 1e-4) != ((b[0] - 60.0).abs() < 1e-4);
            let z = 0.5 * (a[2] + b[2]);
            !(crosses && !(0.0..=6.0).contains(&z) && z.abs() < 100.0)
        }
        fn water_within(&mut self, x: f32, z: f32, within: f32) -> Option<f32> {
            self.deep.iter().chain(&self.wade).map(|&(px, pz, r)| ((x - px).hypot(z - pz) - r).max(0.0)).filter(|d| *d <= within).min_by(f32::total_cmp)
        }
        fn placing(&mut self) -> &mut dyn Ground {
            self
        }
    }

    fn level(text: &str) -> Edits {
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        e
    }

    // --- Scatter ---

    #[test]
    fn a_scatter_keeps_its_things_apart_and_the_same_seed_gives_the_same_places() {
        let mut g = Synth::new();
        let e = level("neo-rs level 1\n");
        let mut s = Scatter::new(30, Area::Box([-50.0, -50.0, 50.0, 50.0]));
        s.apart = 8.0;
        s.seed = 7;
        let a = scatter(&s, &e, &mut g).unwrap();
        assert_eq!(a.spots.len(), 30, "{a:?}");
        for (i, p) in a.spots.iter().enumerate() {
            assert!((-50.0..=50.0).contains(&p.at[0]) && (-50.0..=50.0).contains(&p.at[2]));
            for q in &a.spots[i + 1..] {
                assert!((p.at[0] - q.at[0]).hypot(p.at[2] - q.at[2]) >= 8.0 - 1e-3, "{p:?} {q:?}");
            }
        }
        assert!(a.refused.get("apart").copied().unwrap_or(0) > 0);
        // The same seed: the same places, every time; another seed: others.
        assert_eq!(scatter(&s, &e, &mut g).unwrap(), a);
        let other = scatter(&Scatter { seed: 8, ..s.clone() }, &e, &mut g).unwrap();
        assert_ne!(other.spots, a.spots);
        // Too many to fit: as many as do, said by how many it tried.
        let crowded = scatter(&Scatter { count: 200, apart: 20.0, ..s.clone() }, &e, &mut g).unwrap();
        assert!(crowded.spots.len() < 200 && crowded.tried == 8000, "{}", crowded.spots.len());
        assert!(scatter(&Scatter { count: 0, ..s }, &e, &mut g).is_err());
    }

    #[test]
    fn a_scatter_keeps_off_paths_water_slopes_solids_and_what_it_is_kept_out_of() {
        let mut g = Synth::new();
        g.boxes.push([-10.0, -10.0, 10.0, 10.0]);
        g.deep.push((30.0, 30.0, 8.0));
        g.hill = Some((-30.0, 30.0, 15.0, 12.0));
        let e = level("neo-rs level 1\npath 1 dirt width 4 at -50 0 -30 points 0 0 0 100 0 0\nlamp 2 at 30 0 -10\n");
        let mut s = Scatter::new(60, Area::Box([-50.0, -50.0, 50.0, 50.0]));
        s.seed = 3;
        s.slope = Some(10.0);
        s.size = 2.0;
        s.keep_out.push(Rect::corners(20.0, -50.0, 50.0, -40.0));
        let a = scatter(&s, &e, &mut g).unwrap();
        assert_eq!(a.spots.len(), 60);
        for p in &a.spots {
            let (x, z) = (p.at[0], p.at[2]);
            assert!((z + 30.0).abs() >= 2.0 + 1.0 + 1.0 - 1e-3, "on the path: {p:?}");
            assert!(Rect::corners(-10.0, -10.0, 10.0, 10.0).distance(x, z) >= 1.0 - 1e-3, "in the box: {p:?}");
            assert!((x - 30.0).hypot(z - 30.0) >= 8.0, "in the pond: {p:?}");
            assert!(Rect::corners(20.0, -50.0, 50.0, -40.0).distance(x, z) >= 1.0 - 1e-3, "kept out: {p:?}");
            let mut c = g.clone_cell(x, z);
            assert!(c.slope <= 10.0 + 1e-3, "too steep: {p:?} {c:?}");
            c.y = 0.0;
        }
        for k in ["path", "slope", "water", "ground", "kept out"] {
            assert!(a.refused.get(k).copied().unwrap_or(0) > 0, "{k}: {:?}", a.refused);
        }
        // Near water (within 6 of the pond's edge), away from it, near the lamp, away from the path.
        let near = scatter(&Scatter { count: 10, water: Some(WaterRule::Near(6.0)), ..s.clone() }, &e, &mut g).unwrap();
        assert_eq!(near.spots.len(), 10);
        assert!(near.spots.iter().all(|p| (p.at[0] - 30.0).hypot(p.at[2] - 30.0) <= 14.0 + 1e-3), "{near:?}");
        let away = scatter(&Scatter { count: 20, water: Some(WaterRule::Away(15.0)), ..s.clone() }, &e, &mut g).unwrap();
        assert!(away.spots.iter().all(|p| (p.at[0] - 30.0).hypot(p.at[2] - 30.0) > 23.0 - 1e-3), "{away:?}");
        let lamp = scatter(&Scatter { count: 5, near: vec![(From::Piece(2), 8.0)], ..s.clone() }, &e, &mut g).unwrap();
        assert!(lamp.spots.iter().all(|p| (p.at[0] - 30.0).hypot(p.at[2] + 10.0) <= 8.0 + 1e-3), "{lamp:?}");
        let far = scatter(&Scatter { count: 10, away: vec![(From::Piece(1), 25.0)], ..s.clone() }, &e, &mut g).unwrap();
        assert!(far.spots.iter().all(|p| (p.at[2] + 30.0).abs() >= 25.0 + 2.0 - 1e-3), "{far:?}");
        // A turn at random and a scale, from the seed.
        let turned = scatter(&Scatter { count: 10, turn: Turn::Random, scale: Some((0.8, 1.2)), ..s.clone() }, &e, &mut g).unwrap();
        assert!(turned.spots.iter().any(|p| p.yaw != 0.0) && turned.spots.iter().all(|p| (0.8..=1.2).contains(&p.scale)));
        assert!(scatter(&Scatter { count: 5, near: vec![(From::Piece(99), 8.0)], ..s }, &e, &mut g).is_err());
    }

    impl Synth {
        fn clone_cell(&mut self, x: f32, z: f32) -> Cell {
            self.cell(x, z, 0.0).unwrap()
        }
    }

    // --- The ground from a description ---

    #[test]
    fn a_description_in_words_reads_as_shapes_and_other_words_are_refused() {
        let s = read_words("valley north-south, river in it, hills east").unwrap();
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].kind, Some(ShapeKind::Valley));
        assert_eq!(s[0].run.as_ref().map(|r| r.0), Some([0.0, 1.0]));
        assert!(s[1].kind == Some(ShapeKind::River) && s[1].in_it);
        assert!(s[2].kind == Some(ShapeKind::Hill) && s[2].count == Some(3) && s[2].part == Some(Part::East));
        let s = read_words("a large lake to the southwest, depth 5; ridge east to west north, high; two hills at 40 -20; flat middle radius 30").unwrap();
        assert!(s[0].kind == Some(ShapeKind::Lake) && s[0].size == Some(2) && s[0].part == Some(Part::Southwest) && s[0].depth == Some(5.0));
        assert!(s[1].run.as_ref().is_some_and(|r| r.1 == "east-west") && s[1].part == Some(Part::North) && s[1].scale == Some(1.6));
        assert!(s[2].count == Some(2) && s[2].at == Some([40.0, -20.0]));
        assert!(s[3].kind == Some(ShapeKind::Flat) && s[3].radius == Some(30.0));
        for bad in ["a mountain north", "valley north-south river", "hills east, 7", "valley width", "ridge north to east", "", "river in it", "north, valley"] {
            let r = read_words(bad).and_then(|s| resolve(&s, [-100.0, -100.0, 100.0, 100.0]));
            assert!(r.is_err(), "{bad}");
            let f = r.unwrap_err();
            assert!(!f.error.is_empty() && !f.fix.is_empty(), "{bad}: {f:?}");
        }
        assert!(read_words("a mountain north").unwrap_err().fix.contains("valley"));
    }

    #[test]
    fn the_shapes_are_worked_out_in_the_area_and_in_it_follows_the_shape_before() {
        let area = [-150.0, -150.0, 150.0, 150.0];
        let s = resolve(&read_words("valley north-south, river in it, hills east, plateau northwest small, lake south deep").unwrap(), area).unwrap();
        // The valley through the middle, north to south, as long as the area, 0.35 of 300 wide, 8 deep.
        assert!(s[0].at == [0.0, 0.0] && s[0].run == Some([0.0, 1.0]) && s[0].length == 300.0 && (s[0].size - 105.0).abs() < 1e-3 && s[0].height == 8.0);
        // The river along it, waded.
        assert!(s[1].kind == ShapeKind::River && s[1].at == [0.0, 0.0] && s[1].run == Some([0.0, 1.0]) && s[1].length == 300.0 && !s[1].deep);
        // Three hills round the east third's middle (100, 0), each lower.
        let hills: Vec<&Shape> = s.iter().filter(|x| x.kind == ShapeKind::Hill).collect();
        assert_eq!(hills.len(), 3);
        assert!(hills.iter().all(|h| h.at[0] > 40.0) && hills[0].height > hills[2].height);
        let p = s.iter().find(|x| x.kind == ShapeKind::Plateau).unwrap();
        assert!(p.at == [-100.0, -100.0] && (p.size - 36.0).abs() < 1e-3);
        let l = s.iter().find(|x| x.kind == ShapeKind::Lake).unwrap();
        assert!(l.at == [0.0, 100.0] && l.deep);
    }

    #[test]
    fn the_ground_is_made_by_the_rules_with_water_in_the_river_and_the_lake() {
        let area = [-150.0, -150.0, 150.0, 150.0];
        let shapes = resolve(&read_words("valley north-south, river in it, hill east height 15, lake west deep radius 20, flat at 40 -120 radius 20").unwrap(), area).unwrap();
        let mut t = Terrain::new(2.0);
        let water = make_ground(&mut t, &shapes, 0.0, false);
        // The valley's bottom is flat at -8 out to 0.35 of its half width (18), the river cut into it 1.6 more.
        assert!((t.height(15.0, 40.0) + 8.0).abs() < 0.05, "{}", t.height(15.0, 40.0));
        assert!(t.height(0.0, 40.0) < -8.0 - 1.0, "{}", t.height(0.0, 40.0));
        assert!(t.height(70.0, 40.0) > -0.5, "out of the valley");
        // The hill: its top at its middle, 15 up.
        assert!((t.height(100.0, 0.0) - 15.0).abs() < 0.2, "{}", t.height(100.0, 0.0));
        // Flat by the area's north edge: the valley's side drawn back to 0 at its middle; the river, made after it, cut
        // through all the valley.
        assert!(t.height(40.0, -120.0).abs() < 0.05, "{}", t.height(40.0, -120.0));
        assert!(t.height(0.0, -120.0) < -9.0, "{}", t.height(0.0, -120.0));
        // The river's water: pieces along it, each 0.3 under the valley's bottom, waded; the lake's deep, under its rim.
        let river: Vec<&WaterSheet> = water.iter().filter(|w| w.shape == 1).collect();
        assert!(river.len() >= 6 && river.iter().all(|w| !w.deep && w.size[0] == 14.0 && w.at[0] == 0.0 && w.yaw == 0.0), "{river:?}");
        assert!(river.iter().filter(|w| w.at[2].abs() < 60.0).all(|w| (w.at[1] + 8.3).abs() < 0.05), "{river:?}");
        let lake = water.iter().find(|w| w.shape == 3).unwrap();
        assert!(lake.deep && lake.size == [40.0, 40.0] && (lake.at[1] + 0.3).abs() < 0.05 && t.height(-100.0, 0.0) < lake.at[1] - 3.5, "{lake:?} {}", t.height(-100.0, 0.0));
        assert!(lake.line(false).starts_with("water _ deep back 0 at -100 -0.3 0 turn 0 0 0 size 40 1 40"), "{}", lake.line(false));
        assert!(river[0].line(true).starts_with("water _ wade flow 2 at 0 "), "{}", river[0].line(true));
        // The river's banks no steeper than about 20 degrees: the hero walks in and out.
        for x in [-8.0f32, -6.0, -4.0, -2.0, 2.0, 4.0, 6.0] {
            let rise = (t.height(x + 2.0, 40.0) - t.height(x, 40.0)).abs() / 2.0;
            assert!(rise.atan().to_degrees() < 21.0, "{x}: {rise}");
        }
        // Kept: added to the heights there are.
        let mut k = Terrain::new(2.0);
        k.set_point(0, 0, 5.0);
        make_ground(&mut k, &resolve(&read_words("hill at 0 0 radius 10 height 3").unwrap(), area).unwrap(), 0.0, true);
        assert!((k.height(0.0, 0.0) - 8.0).abs() < 1e-3);
        make_ground(&mut k, &resolve(&read_words("hill at 0 0 radius 10 height 3").unwrap(), area).unwrap(), 0.0, false);
        assert!((k.height(0.0, 0.0) - 3.0).abs() < 1e-3);
    }

    #[test]
    fn the_ground_under_a_rectangle_is_made_level_and_blended_into_the_slope() {
        let mut t = Terrain::new(1.0);
        for j in -40..=40 {
            for i in -40..=40 {
                t.set_point(i, j, 0.25 * i as f32);
            }
        }
        let r = Rect::corners(0.0, -5.0, 10.0, 5.0);
        assert_eq!(level_under(&mut t, &[r], 4.0), vec![1.25]);
        for (x, z) in [(0.0, -5.0), (10.0, 5.0), (5.0, 0.0), (2.0, 3.0)] {
            assert!((t.height(x, z) - 1.25).abs() < 1e-3, "{x} {z}: {}", t.height(x, z));
        }
        // Out of the blend the slope is as it was; in it, between.
        assert!((t.height(20.0, 0.0) - 5.0).abs() < 1e-3 && (t.height(-10.0, 0.0) + 2.5).abs() < 1e-3);
        let h = t.height(12.0, 0.0);
        assert!(h > 1.25 && h < 3.0, "{h}");
    }

    // --- Paths ---

    fn route_ok(g: &mut Synth, from: V3, to: V3, width: f32) -> Route {
        route(g, from, to, width, 1.0).unwrap()
    }

    #[test]
    fn a_path_goes_round_solids_and_deep_water_and_through_a_gap_in_a_wall() {
        // Round a box in the way: every point of the way keeps half the path's width off it.
        let mut g = Synth::new();
        g.boxes.push([-5.0, -20.0, 5.0, 20.0]);
        let r = route_ok(&mut g, [-30.0, 0.0, 0.0], [30.0, 0.0, 0.0], 4.0);
        assert!(!r.tight && r.points.len() >= 3 && r.points.len() <= le::PATH_POINTS, "{r:?}");
        assert!(r.points.first() == Some(&[-30.0, 0.0, 0.0]) && r.points.last() == Some(&[30.0, 0.0, 0.0]));
        for w in r.points.windows(2) {
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                let (x, z) = (w[0][0] + (w[1][0] - w[0][0]) * t, w[0][2] + (w[1][2] - w[0][2]) * t);
                assert!(Rect::corners(-5.0, -20.0, 5.0, 20.0).distance(x, z) >= 2.0 - 1e-3, "{x} {z} {r:?}");
            }
        }
        assert!(r.length > 60.0 && r.length < 110.0, "{}", r.length);
        // Round deep water; through wading water only where it saves a lot (dry ground first).
        let mut g = Synth::new();
        g.deep.push((0.0, 0.0, 10.0));
        let r = route_ok(&mut g, [-30.0, 0.0, 0.0], [30.0, 0.0, 0.0], 2.0);
        for w in r.points.windows(2) {
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                assert!((w[0][0] + (w[1][0] - w[0][0]) * t).hypot(w[0][2] + (w[1][2] - w[0][2]) * t) >= 10.0 - 0.1, "{r:?}");
            }
        }
        let mut g = Synth::new();
        g.wade.push((0.0, 0.0, 6.0));
        let r = route_ok(&mut g, [-30.0, 0.0, 0.0], [30.0, 0.0, 0.0], 2.0);
        assert!(r.wading == 0.0, "went through the ford: {r:?}");
        // A wall with a gap: through it.
        let mut g = Synth::new();
        g.wall = true;
        let r = route_ok(&mut g, [40.0, 0.0, -30.0], [80.0, 0.0, -30.0], 2.0);
        assert!(r.points.iter().any(|p| (0.0..=6.0).contains(&p[2]) && (p[0] - 60.0).abs() < 4.0), "{r:?}");
        // Round a hill rather than over it, where that costs less.
        let mut g = Synth::new();
        g.hill = Some((0.0, 0.0, 12.0, 8.0));
        let r = route_ok(&mut g, [-25.0, 0.0, 0.0], [25.0, 0.0, 0.0], 2.0);
        assert!(r.points.iter().all(|p| p[1] < 4.0), "{r:?}");
    }

    #[test]
    fn a_path_with_no_way_is_refused_and_a_narrow_gap_is_tight() {
        // Shut in by boxes all round: no way.
        let mut g = Synth::new();
        g.boxes.extend([[-20.0, -20.0, 20.0, -18.0], [-20.0, 18.0, 20.0, 20.0], [-20.0, -20.0, -18.0, 20.0], [18.0, -20.0, 20.0, 20.0]]);
        let f = route(&mut g, [0.0, 0.0, 0.0], [50.0, 0.0, 0.0], 2.0, 1.0).unwrap_err();
        assert!(f.error.contains("no way") && f.fix.contains("bridge"), "{f:?}");
        // A gap 2 wide in a long wall: a path 6 wide only finds the hero's way through it (tight).
        let mut g = Synth::new();
        g.boxes.extend([[-1.0, -200.0, 1.0, -1.0], [-1.0, 1.0, 1.0, 200.0]]);
        let r = route(&mut g, [-15.0, 0.0, 0.0], [15.0, 0.0, 0.0], 6.0, 1.0).unwrap();
        assert!(r.tight, "{r:?}");
        // An end in a solid moves to ground a path can be on, and says so.
        let mut g = Synth::new();
        g.boxes.push([28.0, -3.0, 34.0, 3.0]);
        let r = route(&mut g, [0.0, 0.0, 0.0], [31.0, 0.0, 0.0], 2.0, 1.0).unwrap();
        assert!(r.to_moved.is_some(), "{r:?}");
        let line = path_line(&r.points, "cobbles", 2.0);
        assert!(line.starts_with("path _ cobbles width 2 at 0 0 0 points 0 0 0 "), "{line}");
        let mut e = Edits::default();
        le::read_line(&mut e, &line.replace(" _ ", " 1 ")).unwrap();
        assert!(matches!(e.pieces.get(&1), Some(Piece::Path(p)) if p.points.len() == r.points.len()));
    }

    // --- Sketches ---

    #[test]
    fn a_grid_sketch_makes_rooms_streets_and_plots_facing_the_streets() {
        let rows: Vec<String> = ["..P...|...P..", "------+-------", "......|..###.", "..PP..|..#.D.", "......|..###."].iter().map(|s| s.to_string()).collect();
        let plan = read_grid(&rows, [0.0, 0.0], 4.0, Some(3.0)).unwrap();
        // One street east-west along row 1, one north-south down column 6 (crossing it), each over its squares.
        assert_eq!(plan.streets.len(), 2, "{:?}", plan.streets);
        let ew = &plan.streets[0];
        assert!(ew.points[0][1] == -4.0 && ew.points[1][1] == -4.0 && ew.width == 3.0, "{ew:?}");
        assert!(ew.points[0][0] == -28.0 && ew.points[1][0] == 28.0, "{ew:?}");
        let ns = &plan.streets[1];
        assert!(ns.points[0][0] == -2.0 && ns.points[0][1] == -10.0 && ns.points[1][1] == 10.0, "{ns:?}");
        // A street that ends at one the other way goes on to its middle.
        let t = read_grid(&["|...".to_string(), "|---".to_string(), "|...".to_string()], [0.0, 0.0], 2.0, None).unwrap();
        assert!(t.streets.iter().any(|s| s.points == vec![[-3.0, 0.0], [4.0, 0.0]]), "{:?}", t.streets);
        // The room: its box over the #s and D, its door on the east side (the D is on its east column... its outline).
        assert_eq!(plan.rooms.len(), 1);
        let room = &plan.rooms[0];
        assert_eq!(room.rect, [8.0, -2.0, 20.0, 10.0]);
        assert!(matches!(room.door, Some((Side::East, Some(z))) if z == 4.0), "{room:?}");
        // The plots: two single squares facing the street south of them, and a two-square one facing it to the north.
        assert_eq!(plan.plots.len(), 3, "{:?}", plan.plots);
        assert!(plan.plots.iter().filter(|p| p.size == [4.0, 4.0]).count() == 2);
        assert!(plan.plots.iter().any(|p| p.size == [8.0, 4.0] && p.yaw == 180.0 && p.at == [-16.0, 4.0]), "{:?}", plan.plots);
        assert!(plan.plots.iter().filter(|p| p.at[1] < -4.0).all(|p| p.yaw == 0.0));
        assert!(read_grid(&["..x..".to_string()], [0.0, 0.0], 4.0, None).unwrap_err().fix.contains("street"));
    }

    #[test]
    fn plots_along_streets_stay_off_streets_rooms_and_each_other() {
        let plan = Plan {
            rooms: vec![Room { rect: [10.0, 4.0, 30.0, 20.0], door: None }],
            streets: vec![Street { points: vec![[-50.0, 0.0], [50.0, 0.0]], width: 4.0 }, Street { points: vec![[0.0, -50.0], [0.0, 50.0]], width: 4.0 }],
            plots: Vec::new(),
        };
        let plots = plots_along(&plan, [8.0, 10.0], 2.0, None, 0, 100);
        assert!(plots.len() >= 12, "{}", plots.len());
        let rooms = [Rect::corners(10.0, 4.0, 30.0, 20.0)];
        for (i, p) in plots.iter().enumerate() {
            assert!(!rooms[0].overlaps(&p.rect(), 0.0), "{p:?}");
            for q in &plots[i + 1..] {
                assert!(!p.rect().overlaps(&q.rect(), 0.0), "{p:?} {q:?}");
            }
            for s in &plan.streets {
                assert!(!street_hits(s, &p.rect(), 0.0), "{p:?}");
            }
            // Its front toward the street it is on, 2 back from its edge.
            let s = &plan.streets[p.street.unwrap()];
            let f = p.front();
            assert!((polyline_distance(&s.points, f[0], f[1]) - 4.0).abs() < 0.05, "{p:?} {f:?}");
        }
        assert_eq!(plots_along(&plan, [8.0, 10.0], 2.0, None, 1, 3).len(), 3);
        // The room's door faces the nearest street: its north side (z 4) is 2 from the east-west street's edge.
        assert_eq!(door_side(&plan.rooms[0], &plan.streets).0, Side::North);
    }

    #[test]
    fn a_room_is_the_kits_walls_round_it_with_a_door_gap_its_floor_and_roof() {
        let kit = Kit {
            wall: KitPart { thing: Thing::Scenery { pack: 684, tree: 0, leaf: 100, piece: 0 }, size: [9.0, 9.0, 0.8] },
            floor: Some(KitPart { thing: Thing::Model { pack: 684, object: 3 }, size: [16.0, 0.4, 16.0] }),
            roof: Some(KitPart { thing: Thing::Scenery { pack: 684, tree: 0, leaf: 200, piece: 0 }, size: [23.0, 6.0, 23.0] }),
        };
        let room = Room { rect: [0.0, 0.0, 18.0, 12.0], door: None };
        let lines = room_lines(&room, (Side::South, 9.0), &kit, 0.0, true);
        let walls: Vec<&String> = lines.iter().filter(|(r, _)| *r == Role::Wall).map(|(_, l)| l).collect();
        // North: 18 long, two walls of 9; south: two runs of 7.25 round the door's 3.5 gap, one wall each (stretched);
        // west and east: 12 long, one wall each.
        assert_eq!(walls.len(), 6, "{walls:#?}");
        assert!(walls.iter().all(|l| l.starts_with("add _ scenery 684 0 100 0 at ") && l.ends_with(" solid box")));
        assert!(walls.iter().any(|l| l.contains("at 4.5 0 0 turn 0 0 0 size 1 1 1")), "{walls:#?}");
        assert!(walls.iter().any(|l| l.contains("at 3.63 0 12 turn 0 0 0 size 0.81 1 1")), "{walls:#?}");
        assert!(walls.iter().any(|l| l.contains("at 0 0 6 turn 90 0 0 size 1.33 1 1")), "{walls:#?}");
        let mut e = Edits::default();
        for (k, (_, l)) in lines.iter().enumerate() {
            le::read_line(&mut e, &l.replacen(" _ ", &format!(" {} ", k + 1), 1)).unwrap_or_else(|m| panic!("{l}: {m}"));
        }
        assert!(lines.iter().any(|(r, l)| *r == Role::Floor && l.contains("model 684 3 at 9 0 6 turn 0 0 0 size 1.13 1 0.75")), "{lines:#?}");
        assert!(lines.iter().any(|(r, l)| *r == Role::Roof && l.contains("at 9 9 6")));
        // The point outside its door, facing out (south, +z).
        assert!(lines.iter().any(|(r, l)| *r == Role::Door && l == "point _ at 9 0 14.4 turn 0 0 0"), "{lines:#?}");
    }
}
