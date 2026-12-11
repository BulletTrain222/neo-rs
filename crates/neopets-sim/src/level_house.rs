//! Houses you can enter (docs/EDITOR-ROADMAP.md part 104): the engine-free half of the user's interiors and of the
//! user's worlds joined edge to edge.
//!
//! - **The way back out** (`door_side`, `door_landing`): which side of a door piece the hero stood on when he took it,
//!   and where he comes back out in front of it, facing away from it, as the game's leave-interior job puts him on the
//!   door's landing 5 out from it (SPEC-0006 Hero placement; SPEC-0026 Leave interior).
//! - **Measuring a house** (`footprints`, `measure_house`): the piece a door belongs to (a disc house model, or a
//!   building kit's floor or roof over walls, part 56), found behind the door, and its width along the door, its depth
//!   away from it and its height. This build's own rule: the disc names no houses.
//! - **An interior's lines** (`interior_lines`): a room of a kit's walls round a box of the size asked, with its floor
//!   and a ceiling, a gap in its front wall with a door out (`exit`) in it and an invisible wall behind that, the point
//!   the hero arrives at just inside, and lamps under the ceiling (part 52). The room is this build's own; what makes
//!   it an interior is the world's `interior` line.
//! - **Worlds joined edge to edge** (`level_edit::Edge`): where the hero comes into the world beyond an edge.
//!
//! The app (`neopets-app`'s houses.rs) reads the catalogue for the things' sizes and the kits, and writes the files,
//! all or none.

use crate::level_edit::{Edge, Edits, Piece, Place, Thing};
use crate::level_layout::{num, Kit, KitPart, DOOR_GAP};

type V3 = [f32; 3];

/// How far in front of a door the hero comes back out: the game's upright door landing is 5 out from the door's plane
/// (SPEC-0006 Hero placement, the teleport plane landing).
pub const OUT_STEP: f32 = 5.0;

/// An interior's size when nothing gives one: width (along its door), depth (away from it) and height.
pub const INTERIOR_SIZE: V3 = [16.0, 12.0, 8.0];
/// The least and most an interior's width or depth may be (at least 10, so the camera 9 behind the hero has room to
/// turn), and its height (at least 7: the interior camera's eye is about 5.7 up, SPEC-0027 profile 1, 9.0 behind at
/// 0.25).
pub const INTERIOR_ACROSS: (f32, f32) = (10.0, 80.0);
pub const INTERIOR_HEIGHT: (f32, f32) = (7.0, 16.0);
/// The door out's size (the user's doors are about 3 wide and 4 high).
pub const WAY_OUT_SIZE: V3 = [3.0, 4.0, 1.0];
/// An interior's own light (this build's own: a dim warm ambient, and lamps of a warm colour under the ceiling).
pub const INTERIOR_AMBIENT: [u8; 3] = [78, 70, 62];
pub const LAMP_WARM: [u8; 3] = [255, 214, 160];
pub const LAMP_SPACING: f32 = 16.0;
/// The lamps' strength (softer than a lamp's own 1: in a small room they light the walls close by).
pub const LAMP_INSIDE: f32 = 0.6;
/// How far the ceiling comes down over the walls' tops (a kit wall's top edge isn't straight: no sky shows between).
pub const CEILING_OVERLAP: f32 = 0.5;

fn add(a: V3, b: V3, s: f32) -> V3 {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}

/// A door's forward on the ground (the way its turn faces), of length 1.
fn forward(door: &Place) -> V3 {
    let f = door.axes()[2];
    let l = f[0].hypot(f[2]).max(1e-6);
    [f[0] / l, 0.0, f[2] / l]
}

/// Which side of a door the hero is on: 1 its front (the way its turn faces), -1 its back. A hero on its plane is on
/// the side he faces away from (he walks into it).
pub fn door_side(door: &Place, at: V3, facing: V3) -> i8 {
    let f = forward(door);
    let d = (at[0] - door.at[0]) * f[0] + (at[2] - door.at[2]) * f[2];
    if d.abs() > 0.05 {
        return if d > 0.0 { 1 } else { -1 };
    }
    if facing[0] * f[0] + facing[2] * f[2] > 0.0 { -1 } else { 1 }
}

/// Where the hero comes back out of a door on its side `side`: `OUT_STEP` out from its middle, at its foot, facing
/// away from it.
pub fn door_landing(door: &Place, side: i8) -> (V3, V3) {
    let f = forward(door).map(|c| c * f32::from(side.signum()));
    (add(door.at, f, OUT_STEP), f)
}

/// The yaw a door landing's facing is (0 faces +z, 90 +x).
pub fn yaw_of(f: V3) -> f32 {
    let a = f[0].atan2(f[2]).to_degrees();
    let a = (a * 100.0).round() / 100.0;
    if a == 0.0 { 0.0 } else { a }
}

/// Where a hero past world `from`'s edge `edge` stands in the world joined there: the point moved by the edge's
/// offset (the two floors meet edge to edge).
pub fn across(edge: Edge, at: V3) -> V3 {
    let o = edge.offset();
    [at[0] - o[0], at[1], at[2] - o[1]]
}

// --- Measuring a house -----------------------------------------------------------------------------------------------

/// A piece's box on the ground: its middle-of-bottom, its yaw, and its size (width along its own x, height, depth
/// along its own z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    pub id: u32,
    pub at: V3,
    pub yaw: f32,
    pub size: V3,
}

impl Footprint {
    fn axes(&self) -> ([f32; 2], [f32; 2]) {
        let (s, c) = self.yaw.to_radians().sin_cos();
        ([c, -s], [s, c])
    }

    /// Its four corners (x, z).
    pub fn corners(&self) -> [[f32; 2]; 4] {
        let (x, z) = self.axes();
        let (hw, hd) = (0.5 * self.size[0], 0.5 * self.size[2]);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| [self.at[0] + a * hw * x[0] + b * hd * z[0], self.at[2] + a * hw * x[1] + b * hd * z[1]])
    }

    /// Whether (x, z) is inside it, seen from above.
    pub fn contains(&self, px: f32, pz: f32) -> bool {
        let (x, z) = self.axes();
        let (dx, dz) = (px - self.at[0], pz - self.at[2]);
        (dx * x[0] + dz * x[1]).abs() <= 0.5 * self.size[0] && (dx * z[0] + dz * z[1]).abs() <= 0.5 * self.size[2]
    }

    pub fn area(&self) -> f32 {
        self.size[0] * self.size[2]
    }

    pub fn top(&self) -> f32 {
        self.at[1] + self.size[1]
    }
}

/// The boxes of a level's pieces a house is made of: its added models and scenery (their size from the catalogue,
/// `size_of`, times their own size) and its solids.
pub fn footprints(e: &Edits, size_of: &mut dyn FnMut(&Thing) -> Option<V3>) -> Vec<Footprint> {
    let mut out = Vec::new();
    for (&id, p) in &e.pieces {
        let (place, size) = match p {
            Piece::Added(a) => match a.thing {
                Thing::Model { .. } | Thing::Scenery { .. } => match size_of(&a.thing) {
                    Some(s) => (a.place, [s[0] * a.place.size[0], s[1] * a.place.size[1], s[2] * a.place.size[2]]),
                    None => continue,
                },
                _ => continue,
            },
            Piece::Solid(s) => (s.place, s.place.size),
            _ => continue,
        };
        out.push(Footprint { id, at: place.at, yaw: place.turn[0], size });
    }
    out
}

/// A house a door belongs to, measured from its door: the piece it was found by, its width along the door, its depth
/// away from it, its height, where the door is along its front (from its middle, along the door's own x), and which
/// side of the door it is on (1 the door's front, -1 its back).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct House {
    pub id: u32,
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    pub along: f32,
    pub inward: i8,
}

/// How far behind a door a house is looked for.
const PROBE: f32 = 2.0;

/// The house door `door` (a door piece's place) belongs to: of the boxes (`footprints`) that cover a point 2 behind it
/// (on either side; seen from above) and are at least 3 by 3, the smallest (a kit house's floor rather than its roof,
/// a house model itself); measured along the door. Its height is the tallest box standing on its floor over it (its
/// walls; its own when none), from its floor. None when nothing covers either point.
pub fn measure_house(door: &Place, prints: &[Footprint]) -> Option<House> {
    let f = forward(door);
    let r = [f[2], 0.0, -f[0]];
    let mut best: Option<(f32, i8, &Footprint)> = None;
    for side in [1i8, -1] {
        let p = add(door.at, f, PROBE * f32::from(side));
        for q in prints.iter().filter(|q| q.size[0] >= 3.0 && q.size[2] >= 3.0 && q.contains(p[0], p[2])) {
            if best.is_none_or(|b| q.area() < b.0) {
                best = Some((q.area(), side, q));
            }
        }
    }
    let (_, side, q) = best?;
    let inward = [f[0] * f32::from(side), 0.0, f[2] * f32::from(side)];
    // Its corners along the door (r) and away from it (inward), from the door.
    let (mut r0, mut r1, mut i0, mut i1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for c in q.corners() {
        let (dx, dz) = (c[0] - door.at[0], c[1] - door.at[2]);
        let (a, b) = (dx * r[0] + dz * r[2], dx * inward[0] + dz * inward[2]);
        (r0, r1, i0, i1) = (r0.min(a), r1.max(a), i0.min(b), i1.max(b));
    }
    // Its walls: the boxes over it standing on its floor (not its roof, which starts high up).
    let floor = q.at[1];
    let grown = Footprint { size: [q.size[0] + 2.0, q.size[1], q.size[2] + 2.0], ..*q };
    let walls = prints
        .iter()
        .filter(|w| w.id != q.id && w.at[1] < floor + 2.0 && w.corners().iter().all(|c| grown.contains(c[0], c[1])))
        .map(|w| w.top() - floor)
        .fold(None, |m: Option<f32>, h| Some(m.map_or(h, |m| m.max(h))));
    let height = walls.unwrap_or(q.size[1]);
    Some(House { id: q.id, width: r1 - r0, depth: i1 - i0.max(-1.0).min(i1 - 1.0), height, along: -0.5 * (r0 + r1), inward: side })
}

/// An interior's size from what was asked: the size given, else a game interior's (`like`), else the house's, else
/// `INTERIOR_SIZE`; held to `INTERIOR_ACROSS` and `INTERIOR_HEIGHT`. With where it came from.
pub fn interior_size(given: Option<V3>, like: Option<V3>, house: Option<&House>) -> (V3, &'static str) {
    let (s, from) = match (given, like, house) {
        (Some(s), _, _) => (s, "size"),
        (None, Some(s), _) => (s, "like"),
        (None, None, Some(h)) => ([h.width, h.depth, h.height], "house"),
        _ => (INTERIOR_SIZE, "default"),
    };
    let (a, b) = INTERIOR_ACROSS;
    ([s[0].clamp(a, b), s[1].clamp(a, b), s[2].clamp(INTERIOR_HEIGHT.0, INTERIOR_HEIGHT.1)], from)
}

/// A game interior's size from its scenery's boxes (each lowest and highest corner): across and along, from the
/// 5-in-100 lowest of their low sides to the 5-in-100 highest of their high sides (so a far backdrop or one great
/// piece doesn't count), and the height of the boxes standing on its lowest floor. None with no boxes.
pub fn size_of_scenery(boxes: &[(V3, V3)]) -> Option<V3> {
    if boxes.is_empty() {
        return None;
    }
    let pick = |k: usize| -> (f32, f32) {
        let mut lows: Vec<f32> = boxes.iter().map(|(lo, _)| lo[k]).collect();
        let mut highs: Vec<f32> = boxes.iter().map(|(_, hi)| hi[k]).collect();
        lows.sort_by(f32::total_cmp);
        highs.sort_by(f32::total_cmp);
        let n = boxes.len();
        let (i, j) = ((n as f32 * 0.05) as usize, ((n as f32 * 0.95).ceil() as usize).clamp(1, n) - 1);
        (lows[i], highs[j])
    };
    let ((x0, x1), (z0, z1)) = (pick(0), pick(2));
    let floor = boxes.iter().map(|(lo, _)| lo[1]).fold(f32::MAX, f32::min);
    let mut tops: Vec<f32> = boxes.iter().filter(|(lo, _)| lo[1] < floor + 2.0).map(|(_, hi)| hi[1] - floor).collect();
    tops.sort_by(f32::total_cmp);
    let height = tops.get((tops.len() as f32 * 0.9) as usize).copied().unwrap_or(INTERIOR_SIZE[2]);
    Some([x1 - x0, z1 - z0, height])
}

// --- An interior's lines ---------------------------------------------------------------------------------------------

/// What an interior's line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The point the hero arrives at (the outside door goes to it).
    Entry,
    /// The door out.
    WayOut,
    /// The invisible wall behind the door out.
    Keep,
    Wall,
    Floor,
    Ceiling,
    Lamp,
}

impl Part {
    pub fn word(self) -> &'static str {
        match self {
            Part::Entry => "entry",
            Part::WayOut => "way out",
            Part::Keep => "keep",
            Part::Wall => "wall",
            Part::Floor => "floor",
            Part::Ceiling => "ceiling",
            Part::Lamp => "lamp",
        }
    }

    /// The name it is given in the editor's Hierarchy.
    pub fn name(self) -> &'static str {
        match self {
            Part::Entry => "Entry",
            Part::WayOut => "Way out",
            Part::Keep => "Way out wall",
            Part::Wall => "Wall",
            Part::Floor => "Floor",
            Part::Ceiling => "Ceiling",
            Part::Lamp => "Lamp",
        }
    }
}

/// An interior to lay out: its size (width along its door, depth, height), where its door is along its front wall
/// (from its middle), its kit, the world and point its door out goes to, and whether it has a ceiling.
#[derive(Clone, Debug, PartialEq)]
pub struct Interior {
    pub size: V3,
    pub along: f32,
    pub kit: Kit,
    pub outside: u32,
    pub back: u32,
    pub ceiling: bool,
}

impl Interior {
    /// Where its door out stands along x (inside the front wall, clear of the corners).
    pub fn door_x(&self) -> f32 {
        let m = (0.5 * self.size[0] - 0.5 * DOOR_GAP - 0.5).max(0.0);
        self.along.clamp(-m, m)
    }

    /// The point the hero arrives at: `OUT_STEP` in from the door (at most halfway), facing in (-z).
    pub fn entry(&self) -> V3 {
        let d = self.size[1];
        [self.door_x(), 0.0, 0.5 * d - OUT_STEP.min(0.5 * d)]
    }

    /// The lamps' places: one for each `LAMP_SPACING` across and along (1 to 3 each way), 1.2 under the ceiling.
    pub fn lamp_spots(&self) -> Vec<V3> {
        let [w, d, h] = self.size;
        let (nx, nz) = ((w / LAMP_SPACING).ceil().clamp(1.0, 3.0) as usize, (d / LAMP_SPACING).ceil().clamp(1.0, 3.0) as usize);
        let y = (h - 1.2).max(2.5);
        let mut out = Vec::new();
        for i in 0..nx {
            for k in 0..nz {
                out.push([-0.5 * w + (i as f32 + 0.5) * w / nx as f32, y, -0.5 * d + (k as f32 + 0.5) * d / nz as f32]);
            }
        }
        out
    }

    /// The lamps' radius: enough to reach the walls from each.
    pub fn lamp_radius(&self) -> f32 {
        let n = self.lamp_spots().len().max(1) as f32;
        let cell = (self.size[0] * self.size[2] / n).sqrt();
        (1.4 * cell).clamp(10.0, 60.0)
    }

    /// Its lines, each with what it is, its id `_` (the next free one). The room's front is +z (its south side): its
    /// walls of the kit's wall stretched along each side and up to its height (solid by their boxes), a gap of
    /// `DOOR_GAP` in the front wall for the door out (`exit`, going to the outside world's point `back`), an
    /// invisible wall just outside the gap, the floor (the kit's, stretched over it), a ceiling (the kit's floor
    /// turned over at its height) and the entry point, then its lamps.
    pub fn lines(&self) -> Vec<(Part, String)> {
        let [w, d, h] = self.size;
        let (x0, x1, z0, z1) = (-0.5 * w, 0.5 * w, -0.5 * d, 0.5 * d);
        let wall = &self.kit.wall;
        // A wall piece long along its own z is turned a quarter more and stretched along z.
        let along_z = wall.size[2] > wall.size[0];
        let (ww, t) = if along_z { (wall.size[2].max(0.25), wall.size[0].max(0.1)) } else { (wall.size[0].max(0.25), wall.size[2].max(0.1)) };
        // Rows of walls up to the ceiling, each stretched a little to fit.
        let rows = (h / wall.size[1].max(0.5)).round().clamp(1.0, 6.0);
        let sy = h / (rows * wall.size[1].max(0.1));
        let piece = |part: &KitPart, at: V3, turn: V3, size: V3| {
            format!("add _ {} at {} {} {} turn {} {} {} size {} {} {} solid box", part.words(), num(at[0]), num(at[1]), num(at[2]), num(turn[0]), num(turn[1]), num(turn[2]), num(size[0]), num(size[1]), num(size[2]))
        };
        let gap_x = self.door_x();
        let mut out = Vec::new();
        let e = self.entry();
        out.push((Part::Entry, format!("point _ at {} 0 {} turn 180 0 0", num(e[0]), num(e[2]))));
        out.push((
            Part::WayOut,
            format!("door _ go {} {} exit at {} 0 {} size {} {} {}", self.outside, self.back, num(gap_x), num(z1), num(WAY_OUT_SIZE[0]), num(WAY_OUT_SIZE[1].min(h)), num(WAY_OUT_SIZE[2])),
        ));
        out.push((Part::Keep, format!("solid _ box at {} 0 {} size {} {} 1 invisible", num(gap_x), num(z1 + 0.5 * t + 0.6), num(DOOR_GAP + 1.0), num(h))));
        for (fixed, yaw, a, b, front) in [(z0, 0.0, x0, x1, false), (z1, 0.0, x0, x1, true), (x0, 90.0, z0, z1, false), (x1, 90.0, z0, z1, false)] {
            // Each run goes a wall's thickness past the corners, so no light shows where two walls meet.
            let (a, b) = (a - t, b + t);
            let runs = if front { vec![(a, gap_x - 0.5 * DOOR_GAP), (gap_x + 0.5 * DOOR_GAP, b)] } else { vec![(a, b)] };
            for (s, e) in runs {
                let l = e - s;
                if l < 0.25 {
                    continue;
                }
                let n = (l / ww).round().max(1.0);
                let stretch = l / (n * ww);
                for r in 0..rows as usize {
                    let y = r as f32 * h / rows;
                    for k in 0..n as usize {
                        let c = s + (k as f32 + 0.5) * l / n;
                        let at = if yaw == 0.0 { [c, y, fixed] } else { [fixed, y, c] };
                        let (turn, size) = if along_z { ([yaw + 90.0, 0.0, 0.0], [1.0, sy, stretch]) } else { ([yaw, 0.0, 0.0], [stretch, sy, 1.0]) };
                        out.push((Part::Wall, piece(wall, at, turn, size)));
                    }
                }
            }
        }
        if let Some(f) = &self.kit.floor {
            let size = [w / f.size[0].max(0.1), 1.0, d / f.size[2].max(0.1)];
            out.push((Part::Floor, piece(f, [0.0, 0.0, 0.0], [0.0; 3], size)));
            if self.ceiling {
                // Turned over (pitch 180) about its bottom: it hangs down from h plus its thickness, a little over the walls.
                out.push((Part::Ceiling, piece(f, [0.0, h + f.size[1] - CEILING_OVERLAP, 0.0], [0.0, 180.0, 0.0], size)));
            }
        }
        for p in self.lamp_spots() {
            let [r, g, b] = LAMP_WARM;
            out.push((Part::Lamp, format!("lamp _ colour {r} {g} {b} strength {} radius {} at {} {} {}", num(LAMP_INSIDE), num(self.lamp_radius()), num(p[0]), num(p[1]), num(p[2]))));
        }
        out
    }

    /// The interior's settings lines: its name, its floor's look, `interior`, its light (`ambient`, and a game
    /// interior's `light` and `haze` when given), its start (the entry point's place).
    pub fn settings(&self, name: &str, light: Option<u32>, haze: Option<u32>) -> String {
        let e = self.entry();
        let [r, g, b] = INTERIOR_AMBIENT;
        let mut s = format!("name {}\nground stone\nsky 1\ninterior\nambient {r} {g} {b}\n", crate::level_edit::quote(name));
        if let Some(p) = light {
            s.push_str(&format!("light {p}\n"));
        }
        if let Some(p) = haze {
            s.push_str(&format!("haze {p}\n"));
        }
        s.push_str(&format!("start at {} 0 {} turn 180 0 0\n", num(e[0]), num(e[2])));
        s
    }
}

#[cfg(test)]
mod format_tests {
    use crate::level_edit::{check, Edge, Edits, Progress, HEADER};
    use crate::level_ops::{self as ops, Op, Target, Value};

    #[test]
    fn interior_and_join_read_and_write_back() {
        let text = format!("{HEADER}
name \"Inn\"
interior
join 91002 east
join 91003 north
start at 0 0 0
");
        let (e, errors) = Edits::parse(&text);
        assert!(errors.is_empty(), "{errors:?}");
        let l = e.level.as_ref().unwrap();
        assert!(l.interior);
        assert_eq!(l.joins.get(&Edge::East), Some(&91002));
        assert_eq!(l.joins.get(&Edge::North), Some(&91003));
        let back = e.write();
        assert!(back.contains("
interior
") && back.contains("join 91003 north
") && back.contains("join 91002 east
"), "{back}");
        assert_eq!(Edits::parse(&back).0, e);
        // Two joins on one edge, an edge that isn't one, words after interior.
        for bad in ["join 91002 east
join 91004 east", "join 91002 up", "interior now"] {
            assert_eq!(Edits::parse(&format!("{HEADER}
{bad}
")).1.len(), 1, "{bad}");
        }
    }

    #[test]
    fn the_checker_says_where_interior_and_join_dont_belong() {
        let errors = |text: &str, user: bool| check(&format!("{HEADER}
{text}
"), 91000, user).1;
        // A world of the disc has neither.
        assert!(errors("interior", false).iter().any(|p| p.error && p.message.contains("interior is a setting of the user's")));
        assert!(errors("join 91001 west", false).iter().any(|p| p.error && p.message.contains("join is a setting of the user's")));
        // A join on a land, on an interior, to itself.
        assert!(errors("base 1023
join 91001 west", true).iter().any(|p| p.error && p.message.contains("no edges to join")));
        assert!(errors("interior
join 91001 west", true).iter().any(|p| p.error && p.message.contains("an interior has no edges")));
        assert!(errors("join 91000 west", true).iter().any(|p| p.error && p.message.contains("joins the world itself")));
        // An interior with no door out is warned of; with one it isn't.
        assert!(errors("interior", true).iter().any(|p| !p.error && p.message.contains("can't leave it")));
        let fine = errors("interior
point 1 at 0 0 0
door 2 go 91001 4 exit at 0 0 6 size 3 4 1", true);
        assert!(fine.iter().all(|p| !p.message.contains("can't leave")), "{fine:?}");
    }

    #[test]
    fn the_door_he_came_in_by_is_kept_with_the_game() {
        let p = Progress { came_in: Some((91000, 8, -1)), ..Default::default() };
        assert!(!p.is_empty());
        let text = Progress::write_slots(&[(3, p.clone())]);
        assert!(text.contains("camein 91000 8 back"), "{text}");
        let (slots, errors) = Progress::parse_slots(&text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(slots, vec![(3, p)]);
        let front = Progress { came_in: Some((91000, 8, 1)), ..Default::default() };
        assert!(Progress::write_slots(&[(1, front)]).contains("camein 91000 8 front"));
    }

    #[test]
    fn operations_set_and_take_away_interior_and_join() {
        let text = format!("{HEADER}
name \"Shop\"
start at 0 0 0
");
        let set = |field: &str, value: Value| Op::Set { target: Target::World, field: field.into(), value };
        let out = ops::run(&text, 91001, true, &[set("interior", Value::Flag(true))], &|_, _| Vec::new());
        assert!(out.ok, "{:?}", out.answers);
        assert!(out.text.contains("
interior
"), "{}", out.text);
        // A join on an interior is an error: refused, nothing changed.
        let refused = ops::run(&out.text, 91001, true, &[set("join", Value::Words("91002 south".into()))], &|_, _| Vec::new());
        assert!(!refused.ok && refused.text == out.text, "{:?}", refused.answers);
        let joined = ops::run(&text, 91001, true, &[set("join", Value::Words("91002 south".into()))], &|_, _| Vec::new());
        assert!(joined.ok, "{:?}", joined.answers);
        assert_eq!(Edits::parse(&joined.text).0.level.unwrap().joins.get(&Edge::South), Some(&91002));
        let off = ops::run(&out.text, 91001, true, &[set("interior", Value::Remove)], &|_, _| Vec::new());
        assert!(off.ok && !off.text.contains("interior"), "{}", off.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_edit::{Action, HEADER};

    fn place(at: V3, yaw: f32) -> Place {
        Place { at, turn: [yaw, 0.0, 0.0], size: [3.0, 4.0, 1.0] }
    }

    fn kit() -> Kit {
        Kit {
            wall: KitPart { thing: Thing::Scenery { pack: 7, tree: 0, leaf: 1, piece: 0 }, size: [4.0, 5.0, 0.5] },
            floor: Some(KitPart { thing: Thing::Scenery { pack: 7, tree: 0, leaf: 2, piece: 0 }, size: [8.0, 0.4, 8.0] }),
            roof: None,
        }
    }

    #[test]
    fn the_side_of_a_door_and_the_way_back_out() {
        // A door facing +z at 10 0 20: the hero in front of it, behind it, and on its plane facing into it.
        let d = place([10.0, 0.0, 20.0], 0.0);
        assert_eq!(door_side(&d, [10.0, 0.0, 21.0], [0.0, 0.0, -1.0]), 1);
        assert_eq!(door_side(&d, [10.5, 0.0, 19.0], [0.0, 0.0, 1.0]), -1);
        assert_eq!(door_side(&d, [10.0, 0.0, 20.0], [0.0, 0.0, -1.0]), 1);
        assert_eq!(door_side(&d, [10.0, 0.0, 20.0], [0.0, 0.0, 1.0]), -1);
        // Back out 5 in front, facing away from the door.
        let (at, f) = door_landing(&d, 1);
        assert!((at[2] - 25.0).abs() < 1e-4 && (at[0] - 10.0).abs() < 1e-4 && f[2] > 0.99);
        let (at, f) = door_landing(&d, -1);
        assert!((at[2] - 15.0).abs() < 1e-4 && f[2] < -0.99 && yaw_of(f).abs() == 180.0);
        // A door turned 90 faces +x.
        let (at, f) = door_landing(&place([0.0, 2.0, 0.0], 90.0), 1);
        assert!((at[0] - 5.0).abs() < 1e-4 && (at[1] - 2.0).abs() < 1e-4 && (yaw_of(f) - 90.0).abs() < 1e-3);
    }

    #[test]
    fn across_an_edge_the_hero_is_in_the_joined_worlds_frame() {
        assert_eq!(Edge::past(0.0, 0.0), None);
        assert_eq!(Edge::past(601.0, 10.0), Some(Edge::East));
        assert_eq!(Edge::past(-5.0, -603.0), Some(Edge::North));
        assert_eq!(Edge::past(-610.0, 605.0), Some(Edge::West));
        assert_eq!(across(Edge::East, [601.0, 2.0, 10.0]), [-599.0, 2.0, 10.0]);
        assert_eq!(across(Edge::North, [3.0, 0.0, -601.0]), [3.0, 0.0, 599.0]);
        for e in Edge::ALL {
            assert_eq!(e.opposite().opposite(), e);
            let o = e.offset();
            let b = e.opposite().offset();
            assert_eq!([o[0] + b[0], o[1] + b[1]], [0.0, 0.0]);
        }
    }

    #[test]
    fn a_kit_house_is_measured_by_its_floor_and_a_model_by_itself() {
        // A kit house 20 wide (x) and 10 deep (z), its front at z = -5 with the door in it at x 3, facing -z (out):
        // walls 9 high, a floor and a roof 2 wider at 9.
        let text = format!(
            "{HEADER}\n\
             solid 1 box at 0 0 5 size 20 9 0.8\n\
             solid 2 box at -10 0 0 turn 90 0 0 size 10 9 0.8\n\
             solid 3 box at 10 0 0 turn 90 0 0 size 10 9 0.8\n\
             solid 4 box at -3 0 -5 size 12 9 0.8\n\
             solid 5 box at 0 0 0 size 20 0.4 10\n\
             solid 6 box at 0 9 0 size 22 5.8 12\n\
             add 7 model 1 2 at 60 0 0 turn 90 0 0\n\
             door 8 go 91001 1 at 3 0 -5 turn 180 0 0 size 3 4 1\n\
             door 9 go 91001 1 at 60 0 -6 turn 0 0 0 size 3 4 1\n\
             door 10 go 91001 1 at -200 0 0 size 3 4 1\n"
        );
        let (e, errors) = Edits::parse(&text);
        assert!(errors.is_empty(), "{errors:?}");
        // The model is 8 wide by 12 deep by 10 high, turned 90: 12 along x, 8 along z.
        let prints = footprints(&e, &mut |t| matches!(t, Thing::Model { pack: 1, object: 2 }).then_some([8.0, 10.0, 12.0]));
        assert_eq!(prints.len(), 7);
        let door = |id: u32| match &e.pieces[&id] {
            Piece::Door(d) => d.place,
            _ => unreachable!(),
        };
        let h = measure_house(&door(8), &prints).expect("the kit house");
        // The floor (5), not the roof (6); behind the door (its back, +z). The door at x 3 is 3 the other way along
        // its own right (-x, as it faces -z): -3, where the interior (seen turned round, its front +z) puts it too.
        assert_eq!((h.id, h.inward), (5, -1));
        assert!((h.width - 20.0).abs() < 1e-3 && (h.depth - 10.0).abs() < 1e-3 && (h.height - 9.0).abs() < 1e-3, "{h:?}");
        assert!((h.along + 3.0).abs() < 1e-3, "{h:?}");
        // Door 9 faces the model (+z): the house is on its front side this time.
        let m = measure_house(&door(9), &prints).expect("the model house");
        assert_eq!((m.id, m.inward), (7, 1));
        assert!((m.width - 12.0).abs() < 1e-3 && (m.depth - 8.0).abs() < 1e-3 && (m.height - 10.0).abs() < 1e-3, "{m:?}");
        assert!(measure_house(&door(10), &prints).is_none());
        // The size asked wins, then a game interior's, then the house's; held to the limits.
        assert_eq!(interior_size(Some([30.0, 20.0, 7.0]), Some([9.0, 9.0, 5.0]), Some(&h)), ([30.0, 20.0, 7.0], "size"));
        assert_eq!(interior_size(None, Some([9.0, 9.0, 5.0]), Some(&h)).1, "like");
        let (s, from) = interior_size(None, None, Some(&h));
        assert!(from == "house" && s.iter().zip([20.0, 10.0, 9.0]).all(|(a, b)| (a - b).abs() < 1e-3), "{s:?} {from}");
        assert_eq!(interior_size(None, None, None), (INTERIOR_SIZE, "default"));
        assert_eq!(interior_size(Some([2.0, 500.0, 50.0]), None, None).0, [INTERIOR_ACROSS.0, INTERIOR_ACROSS.1, INTERIOR_HEIGHT.1]);
    }

    #[test]
    fn a_game_interiors_size_leaves_out_a_far_backdrop() {
        // Twenty boxes over a room 20 by 12 with walls 6 high, and one far off.
        let mut boxes: Vec<(V3, V3)> = (0..20).map(|k| ([-10.0 + k as f32, 0.0, -6.0], [-9.0 + k as f32, 6.0, 6.0])).collect();
        boxes.push(([300.0, 0.0, 300.0], [320.0, 40.0, 320.0]));
        let s = size_of_scenery(&boxes).unwrap();
        assert!((s[0] - 20.0).abs() < 1.01 && (s[1] - 12.0).abs() < 1e-3 && (s[2] - 6.0).abs() < 1e-3, "{s:?}");
        assert_eq!(size_of_scenery(&[]), None);
    }

    #[test]
    fn an_interiors_lines_read_and_check_with_its_door_out_and_lamps() {
        let room = Interior { size: [20.0, 12.0, 6.0], along: 3.0, kit: kit(), outside: 91000, back: 4, ceiling: true };
        let lines = room.lines();
        let mut text = format!("{HEADER}\n{}", room.settings("Inside", Some(1140), Some(1140)));
        for (k, (_, l)) in lines.iter().enumerate() {
            text.push_str(&l.replacen(" _ ", &format!(" {} ", k + 1), 1));
            text.push('\n');
        }
        let (e, problems) = crate::level_edit::check(&text, 91001, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}\n{text}");
        let level = e.level.as_ref().unwrap();
        assert!(level.interior && level.light == Some(1140) && level.ambient == Some(INTERIOR_AMBIENT));
        // The entry point 5 in from the door, facing in; the start there.
        assert!(matches!(&e.pieces[&1], Piece::Point(p) if p.place.at == [3.0, 0.0, 1.0] && p.place.turn[0] == 180.0));
        assert_eq!(e.start.map(|s| s.at), Some([3.0, 0.0, 1.0]));
        // The door out in the front wall's gap, an Exit door to point 4 of world 91000.
        assert!(matches!(&e.pieces[&2], Piece::Door(d) if d.exit && d.to == Action::Go { pack: 91000, point: 4 } && d.place.at == [3.0, 0.0, 6.0]));
        assert!(matches!(&e.pieces[&3], Piece::Solid(s) if s.invisible));
        // Walls: 5 along the back, 2 + 3 along the front either side of the gap (3.5 wide at x 3), 3 a side.
        assert_eq!(lines.iter().filter(|(p, _)| *p == Part::Wall).count(), 5 + 2 + 2 + 3 + 3);
        let front: Vec<&String> = lines.iter().filter(|(p, l)| *p == Part::Wall && l.contains(" at ") && l.split(" at ").nth(1).is_some_and(|r| r.split_whitespace().nth(2) == Some("6"))).map(|(_, l)| l).collect();
        assert!(!front.is_empty() && front.iter().all(|l| l.contains("size ") && l.contains(" 1.2 1 solid box")), "{front:?}");
        assert_eq!(lines.iter().filter(|(p, _)| *p == Part::Lamp).count(), 2);
        assert_eq!(lines.iter().filter(|(p, _)| matches!(p, Part::Floor | Part::Ceiling)).count(), 2);
        // A door at the very edge is kept clear of the corner.
        let edge = Interior { along: 50.0, ..room.clone() };
        assert!((edge.door_x() - (10.0 - 0.5 * DOOR_GAP - 0.5)).abs() < 1e-4);
    }
}
