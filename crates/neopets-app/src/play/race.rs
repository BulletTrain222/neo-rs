//! Whinny races (the user's request of 2026-12-09): a built-in mod, off by default, and not in
//! the original game. With it on, a door in the cliff north of the tents beside Meridell's spin
//! wheel (world 1023) leads to a racetrack world of this build's own (`RACE_WORLD`), made of the level
//! editor's pieces: rolling grass, a round dirt track inside the farm's wooden fence (909's object 11),
//! trees, boulders and flowers copied from Meridell's worlds, the game's cliffs round the edge, a pond,
//! the hawker Gamzan as the bookie, and a gate back. Square beside the bookie opens the betting
//! screen (race_view.rs): a Whinny, and win, place or show, for a fixed stake. Then six Whinnies
//! in six colours run one lap (neopets_sim::race draws their paces again each race), the camera
//! follows the one in front, and a winning bet is paid in coins.
use super::*;
use neopets_sim::level_edit::{self as le, Piece, Place};
use neopets_sim::race::{Bet, Race, RUNNERS, STAKE};
use neopets_sim::whinny;
use std::sync::atomic::{AtomicBool, Ordering};

/// The racetrack world's pack number: outside the user's own worlds (91000 to 91999).
pub const RACE_WORLD: u32 = 92_000;
/// Meridell Village, where the way in stands beside the spin wheel.
pub const MERIDELL: u32 = 1023;
/// The character slot the racers are loaded into.
pub(super) const RACE_SLOT: u8 = 248;
/// The racers' colours (hero_colour.rs's choices 1 to 6) and their names on the screen.
pub const NAMES: [&str; RUNNERS] = ["Red", "Blue", "Green", "Purple", "Pink", "White"];
/// The track: an oval around the world's middle, its half-widths across x and z. A lap is
/// about 670 long: at the nominal pace (52 seconds a lap) a Whinny's run plays at about its own
/// speed (it runs 0.225 a tick, read from its run clip's travel on the disc).
const AXES: [f32; 2] = [122.0, 90.0];
/// The dirt's width, a lane's width (six lanes across the middle), and the fence's and the inner
/// rail's distance from the centre line.
const TRACK_WIDTH: f32 = 13.0;
const LANE: f32 = 1.7;
const FENCE_OUT: f32 = 7.6;
const RAIL_IN: f32 = -7.6;
/// The farm's fence section (909's object 11) and its length.
const FENCE: (u32, u32) = (909, 11);
const FENCE_LONG: f32 = 5.9;
/// The farm's gate halves (909's objects 15 and 16, each 5.4 long), set this far out from the
/// gate's middle they meet in it, closed; the closed gate is about this wide each side.
const GATE_HALVES: [(u32, u32); 2] = [(909, 15), (909, 16)];
const GATE_SET: f32 = 4.5;
const GATE_HALF_WIDTH: f32 = 4.7;
/// The bookie: the hawker Gamzan (region 1035's first character).
const BOOKIE: (u32, u32) = (1035, 0);
/// How near the bookie the hero must stand to bet.
const BOOKIE_REACH: f32 = 4.5;
/// Meridell's music (Meridell Plains' record) and lights, and the Farm Road's haze (its cliffs, copied round the
/// edge, keep their colour in it at the distance they stand here).
const MUSIC: i32 = 32;
const LIGHT: u32 = 719;
const FARM_ROAD: u32 = 934;
/// Copies of the disc's scenery (level_edit's `SceneryNear`: a world, a point there and how far round it
/// reaches): Meridell Outskirts' (1066) three big trees, the Farm Road's (934) farm tree, its blue bellflowers,
/// its mossy and its grey boulder, the Outskirts' small grey boulder, tall grass and signpost, Meridell's (1023)
/// pot of flowers and its house's arched side door.
type Near = (u32, [f32; 2], f32);
const BIG_TREES: [Near; 3] = [(1066, [-602.4, 417.5], 18.0), (1066, [-779.4, 654.7], 19.0), (1066, [-735.1, 526.9], 14.0)];
const FARM_TREE: Near = (934, [-1110.0, 1192.0], 9.0);
const FLOWERS: Near = (934, [-1345.1, 1103.0], 2.0);
/// The boulders, and the size each is copied at (they are of very different sizes on the disc).
const BOULDERS: [(Near, f32); 3] = [((934, [-1197.0, 976.3], 8.0), 0.4), ((934, [-1429.0, 1305.0], 12.0), 0.3), ((1066, [-648.7, 527.3], 5.0), 1.1)];
const GRASS: Near = (1066, [-608.8, 459.0], 3.0);
const SIGN: Near = (1066, [-620.0, 418.3], 3.0);
const POT: Near = (MERIDELL, [295.8, 381.3], 2.4);
const DOOR_LOOK: Near = (MERIDELL, [286.4, 365.1], 2.5);
/// The way in, in Meridell (report 363: "make the whinny thing to this wall. I want a pathway to it too. I just
/// want a normal door, but make it look good like add stuff around it"): a door in the cliff north of the spin
/// wheel's tents, behind the big tree between the grey rocks and the house. The door's foot against the cliff
/// (the ground's height there); its look is the house's arched side door turned to face +z (it faces -x on the
/// house) and made smaller. A dirt path runs to it from the village's road.
const DOOR_AT: [f32; 3] = [279.0, 27.47, 321.6];
const DOOR_TURN: f32 = 90.0;
const DOOR_SIZE: f32 = 0.65;
const DOOR_PATH: [[f32; 2]; 4] = [[280.5, 392.0], [279.5, 368.0], [278.5, 346.0], [279.0, 323.5]];
const DOOR_PATH_WIDTH: f32 = 3.6;
/// The ids of the way in's pieces in Meridell (far above any the user gives), and the point the way
/// back arrives at.
const WAY_IN_IDS: u32 = 900_001;
const WAY_BACK_POINT: u32 = WAY_IN_IDS + 100;
/// The countdown's steps and how long the result stays (ticks).
const COUNT_STEP: u32 = 60;
const RESULT_TICKS: u32 = 7 * 60;
/// How quickly the race camera follows its target: a share of the gap each tick.
const CAMERA_EASE: f32 = 0.06;
/// Where the race camera sits from the Whinny it follows: behind it along the track, outward
/// from the track's middle, and above the ground (the user: "a bit more out, but not that much").
const CAMERA_BACK: f32 = 16.0;
const CAMERA_OUT: f32 = 8.5;
const CAMERA_UP: f32 = 7.5;
/// The pond in the middle of the track, toward the line so it is seen from there: its middle,
/// the dip it lies in (width, depth, length), its water (as deep as the hero wades) and the
/// water's look (Illusen's Glade's), with a small fall down a rock at its far side.
const POND: [f32; 2] = [10.0, 30.0];
const POND_DIP: [f32; 3] = [44.0, 3.0, 30.0];
const POND_WATER: [f32; 3] = [36.0, -0.9, 24.0];
const WATER_LOOK: u32 = 956;
/// The rock behind the pond (width, height, depth) and its fall's width.
const POND_ROCK: [f32; 3] = [26.0, 9.0, 12.0];
const FALL_WIDE: f32 = 5.0;
/// The edge of the racetrack's land: an oval this far out past the track's half-widths, closed by
/// an invisible wall (the cliffs along it are looks only).
const BOUND_OUT: f32 = 80.0;
/// How a strip of the disc's scenery is laid round the land's edge (`bend_points`): the oval's distance past the
/// track's half-widths, its foot's height over the ground, and its top's: `lift` plus its own height there on the
/// disc times `tall`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bend {
    pub out: f32,
    pub foot: f32,
    pub lift: f32,
    pub tall: f32,
}
/// The cliffs round the land's edge (the user asked for walls "like the walls thats the whole game uses to close in
/// open places"): the Farm Road's (934) cliff face, its scenery piece 0 1680752 0 (a strip of cliff with no top, its
/// full height at both ends), bent round an oval just outside the invisible wall; and its row of pines, piece 0
/// 1726560 2, bent round behind it, its foot hidden behind the cliff so the pines stand over its top.
pub(crate) const EDGE_LOOKS: [(u32, [u32; 3], Bend); 2] = [
    (934, [0, 1_680_752, 0], Bend { out: BOUND_OUT + 6.0, foot: -3.0, lift: 0.0, tall: 1.5 }),
    (934, [0, 1_726_560, 2], Bend { out: BOUND_OUT + 11.0, foot: 16.0, lift: 16.0, tall: 2.0 }),
];
/// How many stretches of each go round, and where the first starts (radians from +x toward +z).
pub(crate) const EDGE_STRETCHES: usize = 6;
const EDGE_START: f32 = 0.3;
/// The coin that adds its count to the purse (SPEC-0021 Coin pickups), for the winnings.
const COIN: u16 = 135;
/// The betting screen's sounds: a move, a bet (the text box's choice and read-on cues) and a
/// refusal or back.
const MENU_MOVE_CUE: i32 = 0x98;
const MENU_OPEN_CUE: i32 = 0x97;
const MENU_BACK_CUE: i32 = 0xA2;

/// The mod on this run and not online, for the world loads (`level_editor::stored`), which have
/// no `Play`: set each frame (`race_sync`).
static ON: AtomicBool = AtomicBool::new(false);

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Where a race stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// The racers wait at the line; the bookie takes bets.
    #[default]
    Idle,
    /// "3", "2", "1", "Go!".
    Countdown,
    Running,
    /// The first three are over the line: the result shows, the bet is paid.
    Result,
    /// The screen goes dark while the racers go back to the line.
    Back,
}

/// The racetrack's state on `Play`.
#[derive(Clone, Debug, Default)]
pub struct RaceState {
    /// The racers' character ids, in lane order (empty until they arrive).
    pub runners: Vec<u64>,
    wanted: bool,
    /// The betting screen while it is open: the Whinny picked and the bet's kind (index into
    /// `Bet::ALL`).
    pub screen: Option<(usize, usize)>,
    /// The bet placed for the race under way.
    pub bet: Option<(usize, Bet)>,
    /// The last Whinny and bet picked (the screen opens on them).
    pick: (usize, usize),
    pub race: Option<Race>,
    pub phase: Phase,
    clock: u32,
    /// The race camera's eye and focus, eased toward the target each tick.
    cam: Option<([f32; 3], [f32; 3])>,
    /// The Whinny the camera follows because the user picked it (Left or Right during a race);
    /// None follows the one in front. Each race starts on the one in front.
    pub watch: Option<usize>,
    /// The way in's switch last frame.
    was_on: bool,
}

/// The track's centre line, sampled evenly around the oval, with the distance run at each
/// sample. Distance 0 is the line (the oval's +z end); the racers run toward -x from there.
#[derive(Clone, Debug)]
pub struct Track {
    points: Vec<[f32; 2]>,
    run: Vec<f32>,
    pub length: f32,
}

impl Track {
    pub fn new() -> Track {
        const N: usize = 720;
        let points: Vec<[f32; 2]> = (0..N)
            .map(|i| {
                let t = std::f32::consts::FRAC_PI_2 + i as f32 / N as f32 * std::f32::consts::TAU;
                [AXES[0] * t.cos(), AXES[1] * t.sin()]
            })
            .collect();
        let mut run = Vec::with_capacity(N + 1);
        let mut d = 0.0;
        for i in 0..N {
            run.push(d);
            let (a, b) = (points[i], points[(i + 1) % N]);
            d += (b[0] - a[0]).hypot(b[1] - a[1]);
        }
        run.push(d);
        Track { points, run, length: d }
    }

    /// The centre line at distance `d` (wrapping): the point and the way along (of unit length).
    pub fn at(&self, d: f32) -> ([f32; 2], [f32; 2]) {
        let d = d.rem_euclid(self.length);
        let n = self.points.len();
        let i = self.run.partition_point(|&r| r <= d).saturating_sub(1).min(n - 1);
        let (a, b) = (self.points[i], self.points[(i + 1) % n]);
        let seg = self.run[i + 1] - self.run[i];
        let f = if seg > 0.0 { (d - self.run[i]) / seg } else { 0.0 };
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dz).max(1e-6);
        ([a[0] + dx * f, a[1] + dz * f], [dx / l, dz / l])
    }

    /// The way out from the oval's middle at distance `d`, square to the line.
    pub fn outward(&self, d: f32) -> [f32; 2] {
        let (p, t) = self.at(d);
        let n = [t[1], -t[0]];
        if n[0] * p[0] + n[1] * p[1] >= 0.0 { n } else { [-n[0], -n[1]] }
    }

    /// The point `off` out from the centre line at distance `d` (inward when negative).
    pub fn beside(&self, d: f32, off: f32) -> [f32; 2] {
        let (p, _) = self.at(d);
        let n = self.outward(d);
        [p[0] + n[0] * off, p[1] + n[1] * off]
    }
}

/// Lane `k`'s distance out from the centre line.
fn lane(k: usize) -> f32 {
    (k as f32 - (RUNNERS as f32 - 1.0) / 2.0) * LANE
}

/// The yaw (degrees about y) that faces along `(x, z)`: 0 faces +z, 90 faces +x.
fn yaw_of(x: f32, z: f32) -> f32 {
    x.atan2(z).to_degrees()
}

/// The yaw that lays a model's own x axis along `(x, z)`.
fn yaw_along(x: f32, z: f32) -> f32 {
    (-z).atan2(x).to_degrees()
}

/// A number in 0..1 from `k` (spreading the hills; this build's own, no game data).
fn spread(k: u32, salt: f32) -> f32 {
    ((k as f32 * 12.9898 + salt * 78.233).sin() * 43_758.547).rem_euclid(1.0)
}

/// The racetrack world's hills: long low swells under the track (it is nearly flat, not quite),
/// a ring of rolling hills outside the fence (leaving the view from the line open), and bigger
/// ones further out.
fn hills() -> Vec<le::Hill> {
    let mut v = Vec::new();
    let round = |at: [f32; 2], yaw: f32, size: [f32; 3]| le::Hill { place: Place { at: [at[0], 0.0, at[1]], turn: [yaw, 0.0, 0.0], size }, shape: 0 };
    let ellipse = |a: f32| [AXES[0] * a.cos(), AXES[1] * a.sin()];
    for k in 0..4 {
        let a = (k as f32 * 90.0 + 25.0).to_radians();
        v.push(round(ellipse(a), -a.to_degrees(), [110.0, 0.45, 60.0]));
    }
    for k in 0..18u32 {
        let deg = k as f32 * 20.0 + (spread(k, 1.0) - 0.5) * 10.0;
        // The line's side (the oval's +z end, about 90 degrees) stays open.
        if (60.0..=120.0).contains(&deg) {
            continue;
        }
        let a = deg.to_radians();
        let w = 50.0 + 40.0 * spread(k, 2.0);
        let h = 2.0 + 4.0 * spread(k, 3.0);
        let r = AXES[0] * AXES[1] / ((AXES[1] * a.cos()).hypot(AXES[0] * a.sin()));
        let d = r + FENCE_OUT + 14.0 + w / 2.0;
        v.push(round([d * a.cos(), d * a.sin()], spread(k, 4.0) * 180.0, [w, h, w * (0.7 + 0.5 * spread(k, 5.0))]));
    }
    for k in 0..10u32 {
        let a = (k as f32 * 36.0 + 18.0 * spread(k, 6.0)).to_radians();
        let d = AXES[0] * 2.6 + 100.0 * spread(k, 7.0);
        let w = 150.0 + 80.0 * spread(k, 8.0);
        v.push(round([d * a.cos(), d * a.sin()], spread(k, 9.0) * 180.0, [w, 8.0 + 8.0 * spread(k, 10.0), w * 0.8]));
    }
    // The pond's dip.
    v.push(le::Hill { place: Place { at: [POND[0], 0.0, POND[1]], turn: [0.0; 3], size: POND_DIP }, shape: 2 });
    v
}

/// A point on the oval `out` past the track's half-widths, at angle `a` (radians from +x toward
/// +z), and the way in from it (toward the middle, square to the oval).
fn rim(out: f32, a: f32) -> ([f32; 2], [f32; 2]) {
    let (rx, rz) = (AXES[0] + out, AXES[1] + out);
    let p = [rx * a.cos(), rz * a.sin()];
    let n = [-p[0] / (rx * rx), -p[1] / (rz * rz)];
    let l = n[0].hypot(n[1]).max(1e-6);
    (p, [n[0] / l, n[1] / l])
}

/// The invisible wall round the land's edge: boxes along the oval `BOUND_OUT` out, each a little
/// longer than its stretch so they meet.
fn bound(pieces: &mut Vec<Piece>) {
    const N: usize = 72;
    for i in 0..N {
        let (a, b) = (i as f32 / N as f32 * std::f32::consts::TAU, (i + 1) as f32 / N as f32 * std::f32::consts::TAU);
        let (p, _) = rim(BOUND_OUT, a);
        let (q, _) = rim(BOUND_OUT, b);
        let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
        let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
        pieces.push(Piece::Solid(le::Solid { shape: le::Shape::Box, place: Place { at: [mid[0], -4.0, mid[1]], turn: [yaw_along(dx, dz), 0.0, 0.0], size: [dx.hypot(dz) + 1.0, 60.0, 2.0] }, invisible: true }));
    }
}

/// The pond: sand round the water's edge, the water, a rock at its far side (-z, so it faces the
/// line) and a fall down the rock's face into the water.
fn pond(pieces: &mut Vec<Piece>) {
    let [x, z] = POND;
    pieces.push(Piece::Paint(le::Paint { place: Place { at: [x, -POND_DIP[1] - 0.5, z], turn: [0.0; 3], size: [POND_DIP[0] + 8.0, POND_DIP[1] + 1.5, POND_DIP[2] + 8.0] }, look: 2, square: false }));
    pieces.push(Piece::Water(le::Water { place: Place { at: [x, POND_WATER[1], z], turn: [0.0; 3], size: [POND_WATER[0], 1.0, POND_WATER[2]] }, deep: false, back: None, look: Some(WATER_LOOK) }));
    // The rock's front (its own -z) turned to face +z; its face stands a little inside the water.
    let face = z - POND_WATER[2] / 2.0 + 2.0;
    pieces.push(Piece::Hill(le::Hill { place: Place { at: [x, 0.0, face - POND_ROCK[2] / 2.0], turn: [180.0, 0.0, 0.0], size: POND_ROCK }, shape: 4 }));
    pieces.push(Piece::Fall(le::Fall {
        place: Place { at: [x, POND_WATER[1] - 0.2, face + 0.6], turn: [0.0; 3], size: [FALL_WIDE, POND_ROCK[1] - POND_WATER[1] + 0.2, 1.2] },
        look: Some(WATER_LOOK),
        speed: le::FALL_SPEED,
        sound: None,
    }));
}

/// The ground's height in the racetrack world at (x, z): the floor and the hills.
fn ground(hills: &[le::Hill], x: f32, z: f32) -> f32 {
    hills.iter().map(|h| h.lift(x, z)).sum()
}

/// Stretch `k` of a strip bent round the edge by `b` (`EDGE_LOOKS`): where each of the strip's corners `points` (as
/// read from the disc, in any frame that keeps them upright) goes, and its normal (toward the middle). The strip's
/// two ends (its corners furthest apart seen from above) go to the stretch's ends on the oval and every corner
/// between to the point on the oval as far along; each upright edge of the strip (its corners standing over one
/// spot) runs from the ground plus `b.foot` to its top. Every other stretch is turned end for end, so where two meet
/// they show the same end. None when the strip has no length.
pub(crate) fn bend_points(points: &[[f32; 3]], k: usize, b: Bend) -> Option<Vec<([f32; 3], [f32; 3])>> {
    // The upright edges: the corners over one spot (within half a unit), and each edge's foot and top.
    let mut edges: Vec<([f32; 2], f32, f32)> = Vec::new();
    let edge_of = |edges: &[([f32; 2], f32, f32)], p: &[f32; 3]| edges.iter().position(|e| (e.0[0] - p[0]).hypot(e.0[1] - p[2]) < 0.5);
    for p in points {
        match edge_of(&edges, p) {
            Some(i) => {
                edges[i].1 = edges[i].1.min(p[1]);
                edges[i].2 = edges[i].2.max(p[1]);
            }
            None => edges.push(([p[0], p[2]], p[1], p[1])),
        }
    }
    let mut ends = (0.0f32, [0.0f32; 2], [0.0f32; 2]);
    for e in &edges {
        for f in &edges {
            let d = (f.0[0] - e.0[0]).hypot(f.0[1] - e.0[1]);
            if d > ends.0 {
                ends = (d, e.0, f.0);
            }
        }
    }
    let (len, a, c) = ends;
    if len < 1.0 {
        return None;
    }
    let along = [(c[0] - a[0]) / len, (c[1] - a[1]) / len];
    let hills = hills();
    Some(
        points
            .iter()
            .map(|p| {
                let t = (((p[0] - a[0]) * along[0] + (p[2] - a[1]) * along[1]) / len).clamp(0.0, 1.0);
                let t = if k % 2 == 1 { 1.0 - t } else { t };
                let angle = EDGE_START + (k as f32 + t) / EDGE_STRETCHES as f32 * std::f32::consts::TAU;
                let (q, n) = rim(b.out, angle);
                let g = ground(&hills, q[0], q[1]);
                let (lo, hi) = edge_of(&edges, p).map_or((p[1], p[1]), |i| (edges[i].1, edges[i].2));
                let h = if hi - lo > 0.01 { (p[1] - lo) / (hi - lo) } else { 0.0 };
                let (foot, top) = (g + b.foot, g + b.lift + (hi - lo) * b.tall);
                ([q[0], foot + h * (top - foot), q[1]], [n[0], 0.0, n[1]])
            })
            .collect(),
    )
}

/// A copy of the disc's scenery standing at `at` (its point there at the bottom of its lowest piece), turned `yaw`
/// and sized `s`.
fn near_at((pack, point, radius): Near, at: [f32; 3], yaw: f32, s: f32) -> Piece {
    Piece::Added(le::Added { thing: le::Thing::SceneryNear { pack, at: point, radius }, place: Place { at, turn: [yaw, 0.0, 0.0], size: [s; 3] }, hidden: false, walks: None, emerge: None })
}

/// The same on the racetrack's ground at (x, z), sunk `sink` into it.
fn grown(hills: &[le::Hill], look: Near, p: [f32; 2], yaw: f32, s: f32, sink: f32) -> Piece {
    near_at(look, [p[0], ground(hills, p[0], p[1]) - sink, p[1]], yaw, s)
}

/// The land's trees, boulders, flowers and grass (copies of the disc's scenery, laid out by this build, spread by
/// `spread`): trees in a ring outside the fence, clear of the race camera (it runs just outside the fence) and of
/// the gate, the bookie and the hero's place; a few in the infield; boulders along the cliffs' foot, among the
/// trees and round the pond; bellflowers in clumps at trees' feet, along the fence and by the pond; tall grass.
fn plants(pieces: &mut Vec<Piece>, hills: &[le::Hill], track: &Track) {
    use std::f32::consts::TAU;
    let keep = [track.beside(24.0, FENCE_OUT + 16.0), bookie_at(track), track.beside(-2.5, FENCE_OUT + 5.5)];
    let clear = |p: [f32; 2], r: f32| keep.iter().all(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > r);
    let clump = |pieces: &mut Vec<Piece>, p: [f32; 2], k: u32| {
        for i in 0..3 {
            let j = k * 7 + i;
            let a = (i as f32 / 3.0 + 0.3 * spread(j, 20.0)) * TAU;
            let d = 0.8 + 1.6 * spread(j, 21.0);
            pieces.push(grown(hills, FLOWERS, [p[0] + d * a.cos(), p[1] + d * a.sin()], 360.0 * spread(j, 22.0), 1.1 + 0.5 * spread(j, 23.0), 0.1));
        }
    };
    let boulder = |pieces: &mut Vec<Piece>, p: [f32; 2], k: u32| {
        let (look, s) = BOULDERS[(k % 3) as usize];
        pieces.push(grown(hills, look, p, 360.0 * spread(k, 30.0), s * (0.7 + 0.6 * spread(k, 31.0)), 0.6));
    };
    // Trees outside the fence.
    const TREES: u32 = 26;
    for k in 0..TREES {
        let a = (k as f32 + 0.6 * spread(k, 11.0)) / TREES as f32 * TAU;
        let (p, n) = rim(34.0 + 36.0 * spread(k, 12.0), a);
        if !clear(p, 24.0) {
            continue;
        }
        let yaw = 360.0 * spread(k, 13.0);
        pieces.push(match k % 4 {
            3 => grown(hills, FARM_TREE, p, yaw, 0.8 + 0.3 * spread(k, 14.0), 0.5),
            i => grown(hills, BIG_TREES[i as usize], p, yaw, 0.5 + 0.25 * spread(k, 14.0), 0.5),
        });
        if k % 3 == 0 {
            clump(pieces, [p[0] + n[0] * 8.0, p[1] + n[1] * 8.0], k);
        }
        if k % 4 == 1 {
            boulder(pieces, [p[0] - n[0] * 9.0 + n[1] * 4.0, p[1] - n[1] * 9.0 - n[0] * 4.0], k + 100);
        }
    }
    // A few in the infield, beyond the pond from the line.
    for (k, p) in [[-78.0f32, -12.0], [82.0, 8.0], [40.0, -50.0]].into_iter().enumerate() {
        pieces.push(grown(hills, BIG_TREES[k], p, 120.0 * k as f32, 0.45, 0.5));
    }
    // Boulders along the cliffs' foot.
    for k in 0..12u32 {
        let a = (k as f32 + spread(k, 32.0)) / 12.0 * TAU;
        let (p, _) = rim(BOUND_OUT - 4.0 - 3.0 * spread(k, 33.0), a);
        boulder(pieces, p, k);
    }
    // Bellflowers along the fence, outside it.
    for k in 0..8u32 {
        let p = track.beside((k as f32 + 0.5 * spread(k, 34.0)) / 8.0 * track.length, FENCE_OUT + 4.0);
        if clear(p, 5.0) {
            clump(pieces, p, k + 200);
        }
    }
    // Tall grass.
    for k in 0..24u32 {
        let a = (k as f32 + spread(k, 35.0)) / 24.0 * TAU;
        let (p, _) = rim(12.0 + 62.0 * spread(k, 36.0), a);
        if clear(p, 6.0) {
            pieces.push(grown(hills, GRASS, p, 360.0 * spread(k, 37.0), 0.6 + 0.4 * spread(k, 38.0), 0.2));
        }
    }
    // Round the pond: bellflowers and reeds on the line's side, boulders at the sides.
    let [x, z] = POND;
    for (k, d) in [[-12.0f32, 14.5], [10.0, 14.5], [22.0, 6.0]].into_iter().enumerate() {
        clump(pieces, [x + d[0], z + d[1]], 300 + k as u32);
    }
    for (k, d) in [[-20.0f32, 9.0], [19.5, 11.0], [-4.0, 14.0], [21.5, -4.0]].into_iter().enumerate() {
        pieces.push(grown(hills, GRASS, [x + d[0], z + d[1]], 90.0 * k as f32, 0.7, 0.2));
    }
    for (k, d) in [[-21.0f32, -5.0], [23.0, 4.0], [-15.5, -13.0]].into_iter().enumerate() {
        boulder(pieces, [x + d[0], z + d[1]], 400 + k as u32);
    }
}

/// A model added from the disc.
fn model(at: [f32; 3], yaw: f32, size: [f32; 3], (pack, object): (u32, u32)) -> Piece {
    Piece::Added(le::Added { thing: le::Thing::Model { pack, object }, place: Place { at, turn: [yaw, 0.0, 0.0], size }, hidden: false, walks: None, emerge: None })
}

/// Fence sections along the line `off` out from the centre line, `high` their height scale, and
/// an invisible wall along each two, so the hero walks around the track, not onto it.
fn fence(pieces: &mut Vec<Piece>, track: &Track, hills: &[le::Hill], off: f32, high: f32) {
    let line: f32 = (0..360)
        .map(|i| {
            let (a, b) = (track.beside(i as f32 / 360.0 * track.length, off), track.beside((i + 1) as f32 / 360.0 * track.length, off));
            (b[0] - a[0]).hypot(b[1] - a[1])
        })
        .sum();
    let n = ((line / FENCE_LONG / 2.0).ceil().max(4.0) * 2.0) as usize;
    for i in 0..n {
        let (d0, d1) = (i as f32 / n as f32 * track.length, (i + 1) as f32 / n as f32 * track.length);
        let (a, b) = (track.beside(d0, off), track.beside(d1, off));
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let long = dx.hypot(dz);
        let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let y = ground(hills, mid[0], mid[1]);
        let yaw = yaw_along(dx, dz);
        pieces.push(model([mid[0], y, mid[1]], yaw, [long / FENCE_LONG * 1.02, high, 1.0], FENCE));
    }
    for i in (0..n).step_by(2) {
        let (d0, d1) = (i as f32 / n as f32 * track.length, (i + 2) as f32 / n as f32 * track.length);
        let (a, b) = (track.beside(d0, off), track.beside(d1, off));
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let y = ground(hills, mid[0], mid[1]);
        pieces.push(Piece::Solid(le::Solid { shape: le::Shape::Box, place: Place { at: [mid[0], y - 0.5, mid[1]], turn: [yaw_along(dx, dz), 0.0, 0.0], size: [dx.hypot(dz) + 0.6, 7.0, 0.8] }, invisible: true }));
    }
}

/// The farm's closed gate with a fence section each side (`fence` their length scale), its middle
/// at `at` and turned `yaw` (it faces its own +z; the fences run along its x), an invisible wall
/// along it all, and a door in the gate to `to`.
fn gate_line(at: [f32; 3], yaw: f32, fence: f32, to: le::Action, exit: bool) -> Vec<Piece> {
    let f = yaw.to_radians();
    let along = [f.cos(), -f.sin()];
    let at_off = |s: f32| [at[0] + along[0] * s, at[1], at[2] + along[1] * s];
    let mut v = Vec::new();
    for (k, &half) in GATE_HALVES.iter().enumerate() {
        let s = if k == 0 { -GATE_SET } else { GATE_SET };
        v.push(model(at_off(s), yaw_of(along[0], along[1]), [1.0; 3], half));
    }
    let side = GATE_HALF_WIDTH + FENCE_LONG * fence / 2.0;
    for s in [-side, side] {
        v.push(model(at_off(s), yaw, [fence, 1.0, 1.0], FENCE));
    }
    let wide = 2.0 * (GATE_HALF_WIDTH + FENCE_LONG * fence);
    v.push(Piece::Solid(le::Solid { shape: le::Shape::Box, place: Place { at: [at[0], at[1] - 0.5, at[2]], turn: [yaw, 0.0, 0.0], size: [wide, 7.0, 0.8] }, invisible: true }));
    v.push(Piece::Door(le::Door { place: Place { at, turn: [yaw, 0.0, 0.0], size: [2.0 * GATE_HALF_WIDTH - 1.0, 4.0, 1.0] }, to, exit }));
    v
}

/// Where the bookie stands: outside the fence, a little past the line.
fn bookie_at(track: &Track) -> [f32; 2] {
    track.beside(-6.0, FENCE_OUT + 3.5)
}

/// The racetrack world, made of the level editor's pieces (rebuilt the same each time).
pub fn world_edits() -> le::Edits {
    let track = Track::new();
    let hills = hills();
    let mut e = le::Edits { level: Some(le::NewLevel { name: "Whinny Racetrack".into(), ground: 1, sky: 1, music: Some(MUSIC), light: Some(LIGHT), haze: Some(le::Haze::From(FARM_ROAD)) }), ..Default::default() };
    // The hero arrives outside the fence at the line, beside the bookie, facing the track.
    let stand = track.beside(-2.5, FENCE_OUT + 5.5);
    let n = track.outward(-2.5);
    e.start = Some(Place { at: [stand[0], ground(&hills, stand[0], stand[1]), stand[1]], turn: [yaw_of(-n[0], -n[1]), 0.0, 0.0], size: [1.0; 3] });
    let mut pieces = Vec::new();
    // The track: a closed dirt path through 48 points of the oval.
    let points: Vec<[f32; 3]> = (0..48)
        .map(|i| {
            let p = track.at(i as f32 / 48.0 * track.length).0;
            [p[0], 0.0, p[1]]
        })
        .collect();
    pieces.push(Piece::Path(le::Path { place: Place::default(), points, look: 0, width: TRACK_WIDTH, closed: true }));
    for h in &hills {
        pieces.push(Piece::Hill(*h));
    }
    fence(&mut pieces, &track, &hills, FENCE_OUT, 1.0);
    fence(&mut pieces, &track, &hills, RAIL_IN, 0.55);
    pond(&mut pieces);
    bound(&mut pieces);
    plants(&mut pieces, &hills, &track);
    // The bookie, facing the hero's side.
    let b = bookie_at(&track);
    let nb = track.outward(-6.0);
    pieces.push(Piece::Added(le::Added {
        thing: le::Thing::Character { region: BOOKIE.0, ordinal: BOOKIE.1 },
        place: Place { at: [b[0], ground(&hills, b[0], b[1]), b[1]], turn: [yaw_of(nb[0], nb[1]), 0.0, 0.0], size: [1.0; 3] },
        hidden: false,
        walks: None,
        emerge: None,
    }));
    // The way back: the farm's gate in a short fence out in the field behind the hero's place,
    // facing the track.
    let g = track.beside(24.0, FENCE_OUT + 16.0);
    let ng = track.outward(24.0);
    pieces.extend(gate_line([g[0], ground(&hills, g[0], g[1]), g[1]], yaw_of(-ng[0], -ng[1]), 1.0, le::Action::Go { pack: MERIDELL, point: WAY_BACK_POINT }, true));
    for (k, p) in pieces.into_iter().enumerate() {
        e.pieces.insert(k as u32 + 1, p);
    }
    e
}

/// The way in, added to Meridell's own edits while the mod is on (`DOOR_AT`): the path from the road, the door in
/// the cliff and the way through it (the editor's door: the game's prompt and fade), with pots of flowers each side,
/// bellflowers along the path, tall grass and a boulder at the cliff's foot, and a signpost where the path leaves
/// the road.
pub fn add_way_in(pack: u32, e: &mut le::Edits) {
    if pack != MERIDELL || !on() {
        return;
    }
    let [x, y, z] = DOOR_AT;
    // The path's x at z (between its points).
    let path_x = |pz: f32| {
        let w = DOOR_PATH.windows(2).find(|w| (w[1][1]..=w[0][1]).contains(&pz)).unwrap_or(&DOOR_PATH[..2]);
        let t = (pz - w[0][1]) / (w[1][1] - w[0][1]);
        w[0][0] + t * (w[1][0] - w[0][0])
    };
    let mut v = vec![
        Piece::Path(le::Path { place: Place::default(), points: DOOR_PATH.iter().map(|p| [p[0], y, p[1]]).collect(), look: 0, width: DOOR_PATH_WIDTH, closed: false }),
        near_at(DOOR_LOOK, [x, y, z], DOOR_TURN, DOOR_SIZE),
        Piece::Door(le::Door { place: Place { at: [x, y, z + 1.0], turn: [0.0; 3], size: [3.0, 4.0, 1.6] }, to: le::Action::Go { pack: RACE_WORLD, point: 0 }, exit: false }),
        near_at(BOULDERS[2].0, [x - 9.5, y - 0.3, z + 3.0], 40.0, 0.9),
        near_at(SIGN, [path_x(388.0) + 3.4, y, 388.0], 200.0, 1.2),
    ];
    for s in [-1.0f32, 1.0] {
        v.push(near_at(POT, [x + s * 3.0, y, z + 1.6], 0.0, 1.0));
        v.push(near_at(GRASS, [x + s * 6.5, y - 0.2, z + 1.4], 90.0 + s * 40.0, 0.8));
    }
    for (k, pz) in [331.0f32, 343.0, 355.0, 367.0, 379.0].into_iter().enumerate() {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        v.push(near_at(FLOWERS, [path_x(pz) + s * (DOOR_PATH_WIDTH / 2.0 + 0.9), y, pz], 70.0 * k as f32, 1.3));
        v.push(near_at(FLOWERS, [path_x(pz + 2.0) + s * (DOOR_PATH_WIDTH / 2.0 + 1.6), y, pz + 2.0], 70.0 * k as f32 + 35.0, 1.1));
    }
    for (k, p) in v.into_iter().enumerate() {
        e.pieces.insert(WAY_IN_IDS + k as u32, p);
    }
    // Coming back, the hero stands a few steps out from the door, facing away from it.
    let back = Place { at: [x, y, z + 4.5], turn: [0.0; 3], size: [1.0; 3] };
    e.pieces.insert(WAY_BACK_POINT, Piece::Point(le::Point { place: back, sound: None }));
}

impl Play {
    /// The race's banner.
    fn race_banner(&mut self, text: String, ticks: u64) {
        self.quest_banner = Some((text, ticks));
    }

    /// Each frame (main.rs, after the Mods page's switch is copied): the way in is there while
    /// the mod is on and the game isn't online, and comes or goes at once when that changes.
    pub fn race_sync(&mut self) {
        let on = self.whinny_races && !self.net_follow && !self.net_apart && !self.coop_remote;
        ON.store(on, Ordering::Relaxed);
        if on != self.race.was_on {
            self.race.was_on = on;
            if self.world.pack == MERIDELL {
                self.world.apply_edits(&crate::level_editor::stored(MERIDELL));
            }
        }
    }

    /// Each tick in the racetrack world: the racers arrive, and the countdown, the race, the
    /// result and the way back to the line run. Elsewhere the race is put away.
    pub(super) fn race_step(&mut self) {
        let pack = self.world.pack;
        if pack != RACE_WORLD {
            if !self.race.runners.is_empty() || self.race.wanted || self.race.phase != Phase::Idle || self.race.screen.is_some() {
                let was = self.race.was_on;
                self.race = RaceState { was_on: was, ..Default::default() };
            }
            return;
        }
        self.race.runners.retain(|id| self.characters.iter().any(|c| c.id == *id));
        if self.race.runners.is_empty() && !self.race.wanted {
            self.race.wanted = true;
            self.region_wanted.push((RACE_WORLD, RACE_SLOT, WHINNY_REGION));
        }
        let track = Track::new();
        match self.race.phase {
            Phase::Idle => {}
            Phase::Countdown => {
                let t = self.race.clock;
                if t % COUNT_STEP == 0 && t < 3 * COUNT_STEP {
                    self.race_banner((3 - t / COUNT_STEP).to_string(), COUNT_STEP as u64);
                    self.cue(MENU_MOVE_CUE);
                }
                if t >= 3 * COUNT_STEP {
                    self.race_banner("Go!".into(), COUNT_STEP as u64);
                    self.race.phase = Phase::Running;
                    self.race.clock = 0;
                }
            }
            Phase::Running => {
                if let Some(r) = self.race.race.as_mut() {
                    r.step();
                }
                if self.race.race.as_ref().is_some_and(|r| r.order.len() >= 3) {
                    self.race_result();
                }
            }
            Phase::Result => {
                if let Some(r) = self.race.race.as_mut() {
                    r.step();
                }
                if self.race.clock >= RESULT_TICKS {
                    self.fade.out([0; 3], 20);
                    self.race.phase = Phase::Back;
                    self.race.clock = 0;
                }
            }
            Phase::Back => {
                if self.fade.alpha >= 128.0 || self.race.clock > 90 {
                    self.race.race = None;
                    self.race.bet = None;
                    self.race.cam = None;
                    self.race.watch = None;
                    self.race.phase = Phase::Idle;
                    self.fade.fade_in([0; 3], 20);
                }
            }
        }
        self.race.clock += 1;
        self.race_place_runners(&track);
        self.race_camera_step(&track);
    }

    /// The first three are over the line: the result, and a winning bet paid in coins.
    fn race_result(&mut self) {
        let Some(r) = self.race.race.as_ref() else { return };
        let o = &r.order;
        let mut text = format!("1st {}, 2nd {}, 3rd {}", NAMES[o[0]], NAMES[o[1]], NAMES[o[2]]);
        if let Some((pick, bet)) = self.race.bet {
            let won = r.payout(pick, bet);
            if won > 0 {
                text += &format!("\nYour {} to {} pays {won} NP!", NAMES[pick], bet.name().to_lowercase());
                self.party_add(COIN, won);
            } else {
                text += &format!("\nYour {} to {} lost. Better luck next race!", NAMES[pick], bet.name().to_lowercase());
            }
        }
        self.race_banner(text, RESULT_TICKS as u64);
        self.race.phase = Phase::Result;
        self.race.clock = 0;
    }

    /// The racers at their places: at the line in their lanes before a race, else where the race
    /// has them, each on the ground, facing along the track, running, walking or standing at its
    /// pace (the run's own speed sets the clip's rate, as the ride does).
    fn race_place_runners(&mut self, track: &Track) {
        let pack = self.world.pack;
        for (k, &id) in self.race.runners.clone().iter().enumerate() {
            let (d, speed) = self.race.race.as_ref().map_or((0.0, 0.0), |r| (r.runners[k].run, r.runners[k].speed));
            let p = track.beside(d, lane(k));
            let t = track.at(d).1;
            let y = self.ground_in(pack, p[0], p[1], 40.0).unwrap_or(0.0);
            let Some(c) = self.characters.iter_mut().find(|c| c.id == id) else { continue };
            let pos = [p[0], y, p[1]];
            let f = [t[0], 0.0, t[1]];
            c.position = pos;
            c.facing = f;
            if let Some(wk) = c.walker.as_mut() {
                wk.place(pos);
                wk.facing = f;
            }
            let (walk, run) = (c.anim.travel(whinny::WALK), c.anim.travel(whinny::RUN));
            let (clip, rate) = if speed <= 0.0 {
                (whinny::IDLE, 1.0)
            } else if walk > 1e-3 && speed < 0.5 * (walk + run) {
                (whinny::WALK, speed / walk)
            } else {
                (whinny::RUN, speed / run.max(1e-3))
            };
            if c.anim.clip_state().action != clip {
                c.anim.play(clip);
            }
            c.anim.set_rate(rate.clamp(0.4, 3.0));
        }
    }

    /// The race camera: on the line from outside the fence for the countdown, then behind and
    /// beside the racer in front (the winner once over the line), easing toward its place, so it
    /// glides from one racer to the next when the lead changes.
    fn race_camera_step(&mut self, track: &Track) {
        let target = match (self.race.phase, self.race.race.as_ref()) {
            (Phase::Countdown, _) => {
                let g = track.at(0.0).0;
                let n = track.outward(0.0);
                let t = track.at(0.0).1;
                let y = self.ground_in(RACE_WORLD, g[0], g[1], 40.0).unwrap_or(0.0);
                Some(([g[0] + n[0] * 20.0 - t[0] * 6.0, y + 7.0, g[1] + n[1] * 20.0 - t[1] * 6.0], [g[0], y + 1.0, g[1]]))
            }
            (Phase::Running | Phase::Result, Some(r)) => {
                let k = self.race.watch.unwrap_or_else(|| r.leader());
                let d = r.runners[k].run;
                let p = track.beside(d, lane(k));
                let (_, t) = track.at(d);
                let n = track.outward(d);
                let y = self.ground_in(RACE_WORLD, p[0], p[1], 40.0).unwrap_or(0.0);
                Some((
                    [p[0] - t[0] * CAMERA_BACK + n[0] * CAMERA_OUT, y + CAMERA_UP, p[1] - t[1] * CAMERA_BACK + n[1] * CAMERA_OUT],
                    [p[0] + t[0] * 5.0, y + 1.5, p[1] + t[1] * 5.0],
                ))
            }
            (Phase::Back, _) => self.race.cam,
            _ => None,
        };
        self.race.cam = match (target, self.race.cam) {
            (Some(t), Some(c)) => {
                let ease = |a: [f32; 3], b: [f32; 3]| [a[0] + (b[0] - a[0]) * CAMERA_EASE, a[1] + (b[1] - a[1]) * CAMERA_EASE, a[2] + (b[2] - a[2]) * CAMERA_EASE];
                Some((ease(c.0, t.0), ease(c.1, t.1)))
            }
            (t, _) => t,
        };
    }

    /// The race camera while one runs: eye, forward, up and focal length (`camera`).
    pub(super) fn race_camera(&self) -> Option<([f32; 3], [f32; 3], [f32; 3], f32)> {
        if self.world.pack != RACE_WORLD {
            return None;
        }
        let (e, f) = self.race.cam?;
        Some((e, [f[0] - e[0], f[1] - e[1], f[2] - e[2]], [0.0, 1.0, 0.0], self.follow_focal))
    }

    /// Whether the betting screen is open or a race is under way (the menus' D-pad shortcuts
    /// wait).
    pub fn race_busy(&self) -> bool {
        self.world.pack == RACE_WORLD && (self.race.screen.is_some() || self.race.phase != Phase::Idle)
    }

    /// Whether the race camera is up (co-op shows it full screen).
    pub fn race_camera_on(&self) -> bool {
        self.world.pack == RACE_WORLD && self.race.cam.is_some()
    }

    /// The racers arrive: six copies of the Whinny, each in its colour, at the line in its lane,
    /// held (their own routine doesn't run; the race moves them).
    #[allow(clippy::type_complexity)]
    pub(super) fn race_loaded(&mut self, pack: u32, loaded: Vec<(neopets_data::region::Placement, ModelData, HeroAnim, Option<neopets_data::monster::Row>, Option<neopets_data::monster::Tuning>)>) {
        self.race.wanted = false;
        if pack != RACE_WORLD || self.world.pack != RACE_WORLD || !self.race.runners.is_empty() {
            return;
        }
        let Some((pl, model, anim, row, tuning)) = loaded.into_iter().find(|l| l.3.as_ref().is_some_and(|r| r.class == Some(7))) else {
            bevy::log::warn!("whinny races: no Whinny in region {WHINNY_REGION}");
            return;
        };
        let track = Track::new();
        for k in 0..RUNNERS {
            let mut pl = pl.clone();
            let p = track.beside(0.0, lane(k));
            let t = track.at(0.0).1;
            pl.position = [p[0], self.ground_in(pack, p[0], p[1], 40.0).unwrap_or(0.0), p[1]];
            pl.facing = [t[0], 0.0, t[1]];
            pl.summon = false;
            pl.ai_code = 0;
            pl.emerge_distance = 0.0;
            pl.words = [u32::MAX, 0, 0, 0, 0, 0, 0, 0];
            pl.alarm = 0xFF;
            pl.drop = -1;
            let coat = crate::hero_colour::whinny_coloured(&model, k as u8 + 1);
            let id = self.bind_character(pack, RACE_SLOT, u32::MAX, pl, (coat, anim.clone(), row.clone(), tuning.clone()), None);
            if let Some(c) = self.characters.iter_mut().find(|c| c.id == id) {
                c.held = true;
                c.ctl_free = false;
                c.script_walk = None;
                c.anim.play(whinny::IDLE);
                if k == 0 {
                    bevy::log::info!("whinny races: the Whinny walks {:.3} and runs {:.3} a tick; the lap is {:.1} long ({:.3} a tick at the nominal pace)", c.anim.travel(whinny::WALK), c.anim.travel(whinny::RUN), track.length, track.length / (neopets_sim::race::TARGET_SECONDS * neopets_sim::race::TICKS));
                }
            }
            self.race.runners.push(id);
        }
    }

    /// The chooser's bet test: beside the bookie, between races, "Bet on a race" claims Square,
    /// which opens the betting screen. Returns whether it claimed.
    pub(super) fn race_offer_step(&mut self) -> bool {
        if self.world.pack != RACE_WORLD || self.race.phase != Phase::Idle || self.race.screen.is_some() || self.race.runners.len() < RUNNERS {
            return false;
        }
        let b = bookie_at(&Track::new());
        let h = self.player.loco.position();
        if (h[0] - b[0]).hypot(h[2] - b[1]) > BOOKIE_REACH {
            return false;
        }
        self.buyable = None;
        if self.square_now {
            self.buy_caption = None;
            self.race.screen = Some(self.race.pick);
            self.cue(MENU_OPEN_CUE);
        } else {
            self.buy_caption = Some(b"Bet on a race".to_vec());
        }
        true
    }

    /// The hero's input in the racetrack world: the betting screen takes the D-pad and the face
    /// buttons while it is open, and the hero stands still from the bet to the racers' return.
    pub(super) fn race_input(&mut self, input: &mut HeroInput) {
        if self.world.pack != RACE_WORLD {
            return;
        }
        if let Some((mut k, mut b)) = self.race.screen {
            let panel = std::mem::take(&mut self.panel_latch);
            let moved = panel.left || panel.right || panel.up || panel.down;
            if panel.left {
                k = (k + RUNNERS - 1) % RUNNERS;
            }
            if panel.right {
                k = (k + 1) % RUNNERS;
            }
            if panel.up {
                b = (b + Bet::ALL.len() - 1) % Bet::ALL.len();
            }
            if panel.down {
                b = (b + 1) % Bet::ALL.len();
            }
            if moved {
                self.cue(MENU_MOVE_CUE);
            }
            self.race.screen = Some((k, b));
            self.race.pick = (k, b);
            if panel.triangle {
                self.race.screen = None;
                self.cue(MENU_BACK_CUE);
            } else if input.attack || input.jump || panel.circle || panel.cross {
                self.race_bet(k, Bet::ALL[b]);
            }
            *input = HeroInput::default();
            return;
        }
        if self.race.phase != Phase::Idle {
            let panel = std::mem::take(&mut self.panel_latch);
            // While they run: Left and Right follow the Whinny one place ahead or behind the one
            // followed now (round the field), Up the one in front again.
            if let (Phase::Running | Phase::Result, Some(r)) = (self.race.phase, self.race.race.as_ref()) {
                let order = r.standings();
                let now = self.race.watch.unwrap_or_else(|| r.leader());
                let place = order.iter().position(|&k| k == now).unwrap_or(0);
                let pick = if panel.left {
                    Some(order[(place + RUNNERS - 1) % RUNNERS])
                } else if panel.right {
                    Some(order[(place + 1) % RUNNERS])
                } else {
                    None
                };
                if pick.is_some() {
                    self.race.watch = pick;
                    self.cue(MENU_MOVE_CUE);
                } else if panel.up && self.race.watch.is_some() {
                    self.race.watch = None;
                    self.cue(MENU_MOVE_CUE);
                }
            }
            *input = HeroInput::default();
        }
    }

    /// The bet: the stake taken, the paces drawn, the countdown begun.
    fn race_bet(&mut self, k: usize, bet: Bet) {
        self.race.screen = None;
        if !neopets_sim::race::can_bet(self.state.neopoints) {
            self.race_banner(format!("You need {STAKE} NP to bet"), 180);
            self.cue(MENU_BACK_CUE);
            return;
        }
        self.state.neopoints -= STAKE;
        self.race.bet = Some((k, bet));
        self.race.watch = None;
        self.race.race = Some(Race::new(Track::new().length, &mut self.rng));
        self.race.phase = Phase::Countdown;
        self.race.clock = 0;
        self.cue(MENU_OPEN_CUE);
    }

    /// The betting screen while it is open (race_view.rs): the Whinny and the bet's kind picked,
    /// and the purse.
    pub fn race_screen(&self) -> Option<(usize, usize, i32)> {
        self.race.screen.filter(|_| self.world.pack == RACE_WORLD).map(|(k, b)| (k, b, self.state.neopoints))
    }

    /// The race's lines at the top right while one runs: the bet, then the places.
    pub fn race_lines(&self) -> Vec<String> {
        let (Some(r), true) = (self.race.race.as_ref(), self.world.pack == RACE_WORLD) else { return Vec::new() };
        let mut v = Vec::new();
        if let Some((k, b)) = self.race.bet {
            v.push(format!("Your bet: {} to {}", NAMES[k], b.name().to_lowercase()));
        }
        if self.race.phase == Phase::Countdown {
            return v;
        }
        let watched = self.race.watch.unwrap_or_else(|| r.leader());
        for (place, &k) in r.standings().iter().enumerate() {
            let mine = self.race.bet.is_some_and(|(p, _)| p == k);
            let seen = if k == watched { "  (watching)" } else { "" };
            v.push(format!("{}. {}{}{seen}", place + 1, NAMES[k], if mine { "  <" } else { "" }));
        }
        v.push(if self.race.watch.is_some() { "Left/Right: watch another   Up: the one in front".into() } else { "Left/Right: watch another".into() });
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_track_is_one_closed_line() {
        let t = Track::new();
        let (a, _) = t.at(0.0);
        let (b, _) = t.at(t.length);
        assert!((a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3);
        assert!((a[0]).abs() < 1e-3 && (a[1] - AXES[1]).abs() < 1e-3, "the line is at the oval's +z end");
        // Half a lap away is the other end.
        let (c, _) = t.at(t.length / 2.0);
        assert!((c[1] + AXES[1]).abs() < 0.5);
        // Out is away from the middle.
        let n = t.outward(0.0);
        assert!(n[1] > 0.9);
        assert!(t.beside(10.0, 5.0)[0].hypot(t.beside(10.0, 5.0)[1]) > t.at(10.0).0[0].hypot(t.at(10.0).0[1]));
    }

    #[test]
    fn the_lanes_fit_inside_the_fence() {
        assert!(lane(0) - LANE / 2.0 > RAIL_IN && lane(RUNNERS - 1) + LANE / 2.0 < FENCE_OUT);
        assert!(FENCE_OUT > TRACK_WIDTH / 2.0 && -RAIL_IN > TRACK_WIDTH / 2.0);
    }

    #[test]
    fn the_hills_leave_the_track_nearly_flat() {
        let t = Track::new();
        let h = hills();
        for i in 0..200 {
            let d = i as f32 / 200.0 * t.length;
            for off in [RAIL_IN, 0.0, FENCE_OUT] {
                let p = t.beside(d, off);
                let y = ground(&h, p[0], p[1]);
                assert!((0.0..1.0).contains(&y), "the ground at {d}, {off} is {y}");
            }
        }
    }

    #[test]
    fn the_way_in_is_there_only_while_the_mod_is_on() {
        let mut e = le::Edits::default();
        ON.store(false, Ordering::Relaxed);
        add_way_in(MERIDELL, &mut e);
        assert!(e.pieces.is_empty());
        ON.store(true, Ordering::Relaxed);
        add_way_in(MERIDELL, &mut e);
        add_way_in(909, &mut e);
        ON.store(false, Ordering::Relaxed);
        let to_track = |p: &Piece| matches!(p, Piece::Door(d) if d.to == le::Action::Go { pack: RACE_WORLD, point: 0 });
        assert_eq!(e.pieces.values().filter(|p| to_track(p)).count(), 1);
        assert!(e.pieces.contains_key(&WAY_BACK_POINT));
        assert!(e.pieces.keys().all(|&k| (WAY_IN_IDS..=WAY_BACK_POINT).contains(&k)));
        // A path to it.
        assert!(e.pieces.values().any(|p| matches!(p, Piece::Path(x) if !x.closed)));
        // The way back goes to that point.
        let w = world_edits();
        assert!(w.pieces.values().any(|p| matches!(p, Piece::Door(d) if d.to == le::Action::Go { pack: MERIDELL, point: WAY_BACK_POINT })));
    }

    #[test]
    fn the_world_has_its_pieces() {
        let e = world_edits();
        assert!(e.level.is_some() && e.start.is_some());
        assert!(e.pieces.values().any(|p| matches!(p, Piece::Path(x) if x.closed)));
        assert!(e.pieces.values().any(|p| matches!(p, Piece::Door(_))));
        assert!(e.pieces.values().filter(|p| matches!(p, Piece::Solid(s) if s.invisible)).count() > 100);
        // Bounded: each copy of the disc's scenery is drawn on its own.
        assert!(e.pieces.len() < 750, "{} pieces", e.pieces.len());
    }

    #[test]
    fn the_copies_stand_off_the_track() {
        let t = Track::new();
        let e = world_edits();
        let line: Vec<[f32; 2]> = (0..720).map(|i| t.at(i as f32 / 720.0 * t.length).0).collect();
        let mut n = 0;
        for p in e.pieces.values() {
            let Piece::Added(a) = p else { continue };
            if !matches!(a.thing, le::Thing::SceneryNear { .. }) {
                continue;
            }
            n += 1;
            let [x, _, z] = a.place.at;
            let d = line.iter().map(|q| (q[0] - x).hypot(q[1] - z)).fold(f32::MAX, f32::min);
            assert!(d > FENCE_OUT + 1.0, "a copy at {x}, {z} is {d} from the track's middle");
            // Inside the land's edge.
            let e = (x / (AXES[0] + BOUND_OUT)).powi(2) + (z / (AXES[1] + BOUND_OUT)).powi(2);
            assert!(e < 1.0, "a copy at {x}, {z} is past the edge");
        }
        assert!(n > 60, "{n} copies");
    }

    #[test]
    fn a_strip_bends_round_the_edge() {
        // A straight strip three edges long, its foot at 0 and its top at 10, 20 and 10.
        let pts = [[0.0, 0.0, 0.0], [0.0, 10.0, 0.0], [10.0, 0.0, 0.0], [10.0, 20.0, 0.0], [20.0, 0.0, 0.0], [20.0, 10.0, 0.0]];
        let b = Bend { out: 100.0, foot: -2.0, lift: 0.0, tall: 1.5 };
        let h = hills();
        for k in 0..EDGE_STRETCHES {
            let v = bend_points(&pts, k, b).unwrap();
            for (i, (p, n)) in v.iter().enumerate() {
                let e = (p[0] / (AXES[0] + b.out)).powi(2) + (p[2] / (AXES[1] + b.out)).powi(2);
                assert!((e - 1.0).abs() < 1e-3, "on the oval");
                let g = ground(&h, p[0], p[2]);
                let want = if pts[i][1] == 0.0 { g - 2.0 } else { g + pts[i][1] * 1.5 };
                assert!((p[1] - want).abs() < 1e-3, "{} for {}", p[1], want);
                assert!(n[0] * p[0] + n[2] * p[2] < 0.0, "facing the middle");
            }
        }
        // Neighbouring stretches meet: the strip's far end is where the next, turned end for end, has it too.
        let (first, second) = (bend_points(&pts, 0, b).unwrap(), bend_points(&pts, 1, b).unwrap());
        assert!((first[4].0[0] - second[4].0[0]).abs() < 1e-3 && (first[4].0[2] - second[4].0[2]).abs() < 1e-3);
        assert!((first[0].0[0] - second[0].0[0]).abs() > 10.0);
        // A strip with no length can't be bent.
        assert!(bend_points(&[[1.0, 0.0, 1.0], [1.0, 5.0, 1.0]], 0, b).is_none());
    }
}
