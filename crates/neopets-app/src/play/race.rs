//! Whinny races (the user's request of 2026-12-09): a built-in mod, off by default, and not in
//! the original game. With it on, a door in the cliff north of the tents beside Meridell's spin
//! wheel (world 1023) leads to a racetrack world of this build's own (`RACE_WORLD`), made of the level
//! editor's pieces: rolling grass, a round dirt track inside the farm's wooden fence (909's object 11),
//! a dense wood of the Farm Road's pines (its foliage, borrowed), boulders and flowers copied from Meridell's
//! worlds, the game's cliffs round the edge, a lake filling the infield,
//! the hawker Gamzan as the bookie, and a door back in the cliff with a path to the bookie. Square beside the bookie opens the betting
//! screen (race_view.rs): a Whinny, and win, place or show, for a fixed stake. Then six Whinnies
//! in six colours run one lap (neopets_sim::race draws their paces again each race), the camera
//! follows the one in front, and a winning bet is paid in coins.
use super::*;
use neopets_sim::level_edit::{self as le, Piece, Place};
use neopets_sim::race::{place_name, Race, RUNNERS, STAKE};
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
/// The finish line's look (level_edit's `PATH_LOOKS`: snow, a white strip) and width.
pub(super) const FINISH_LOOK: u32 = 7;
const FINISH_WIDTH: f32 = 1.2;
const LANE: f32 = 1.7;
pub(super) const FENCE_OUT: f32 = 7.6;
const RAIL_IN: f32 = -7.6;
/// The farm's fence section (909's object 11) and its length.
const FENCE: (u32, u32) = (909, 11);
const FENCE_LONG: f32 = 5.9;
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
/// reaches): the Farm Road's (934) blue bellflowers, Meridell Outskirts' (1066) small grey boulder and tall grass,
/// and Meridell's (1023) pot of flowers.
type Near = (u32, [f32; 2], f32);
const FLOWERS: Near = (934, [-1345.1, 1103.0], 2.0);
const SMALL_BOULDER: Near = (1066, [-648.7, 527.3], 5.0);
/// The racetrack's rocks (the user's request of 2026-12-09: "Can you also add in a lot more rocks"): grey boulders
/// of the Farm Road's scenery, each copied whole (level_edit's `SceneryNear`: every piece round a point). Each
/// boulder there is 2 to 5 overlapping pieces, some of other leaves, so a copy of one piece showed a rock with
/// sides missing (reports 370 and 371, "All the rocks you placed down have missing sides to them"); the points and
/// reaches take exactly one boulder's pieces (checked against `--level-scenery 934`). The second number is the
/// biggest piece's share of the boulder's width, so that a rock is sized by that piece as before.
const ROCKS: [(Near, f32); 8] = [
    ((FARM_ROAD, [-1425.4, 1304.9], 14.1), 0.76),
    ((FARM_ROAD, [-1071.5, 1350.2], 9.8), 0.78),
    ((FARM_ROAD, [-1496.2, 1189.7], 10.6), 0.90),
    ((FARM_ROAD, [-1214.0, 1235.6], 13.0), 0.65),
    ((FARM_ROAD, [-1411.9, 1137.6], 9.1), 0.80),
    ((FARM_ROAD, [-1425.4, 1304.9], 14.1), 0.43),
    ((FARM_ROAD, [-1298.2, 1110.8], 6.9), 0.76),
    ((FARM_ROAD, [-1380.5, 1186.6], 7.0), 0.72),
];
const GRASS: Near = (1066, [-608.8, 459.0], 3.0);
const POT: Near = (MERIDELL, [295.8, 381.3], 2.4);
/// The way in's door (reports 367, 368 and 377: "I want you to replace this door with the door in the previous
/// report"): the arched wooden door with the diamond window in the house wall at about (300, 378) in Meridell,
/// between the two potted plants. A copy round one point can't take it alone (its frame is 5.3 wide, so the reach
/// would take the roof piece 19 units above it and the wall's rail ends too), so its 11 pieces are copied one by
/// one (`Scenery`, tree 0): each piece's leaf and number and the middle of its box's bottom less the frame's
/// (found with `--level-scenery 1023 points`), so they stand together as they do there. It faces +z there and here.
const DOOR_PIECES: [(u32, u32, [f32; 3]); 11] = [
    (3_275_152, 0, [0.0, 0.0, 0.0]),
    (3_276_640, 0, [-0.095, 0.32, 0.77]),
    (3_276_640, 1, [-0.095, 3.33, 0.805]),
    (3_276_640, 2, [0.59, 2.06, 1.18]),
    (3_276_640, 3, [0.525, 2.2, 0.915]),
    (3_276_640, 4, [0.715, 2.52, 0.945]),
    (3_279_856, 0, [-0.09, 0.7, 0.77]),
    (3_274_560, 0, [-1.09, 2.42, 0.66]),
    (3_274_560, 1, [0.625, 1.66, 0.86]),
    (3_274_560, 2, [-1.49, 0.87, 0.615]),
    (3_283_568, 3, [-0.095, 3.56, 0.8]),
];
/// The way out (report 385: "For the exit can you clear out some trees and put a matching door on the wall over there
/// and make a path to the npc that takes bets from that door?"): the way in's door (`DOOR_PIECES`, between pots as in
/// Meridell) in the cliff, out past where the farm's gate stood `EXIT_ALONG` along the track from the line; a bay cut
/// in the invisible wall in front of it, `EXIT_BAY` each side of the door (room for the door and its pots), so the hero
/// reaches it; and a dirt path from it to the front of the bookie, the wood kept `EXIT_CLEAR` from the path's
/// middle and `EXIT_DOOR_CLEAR` from the door.
const EXIT_ALONG: f32 = 24.0;
const EXIT_BAY: f32 = 6.5;
const EXIT_CLEAR: f32 = 12.0;
const EXIT_DOOR_CLEAR: f32 = 18.0;
/// The way in, in Meridell (report 363: "make the whinny thing to this wall. I want a pathway to it too. I just
/// want a normal door, but make it look good like add stuff around it"): a door in the cliff north of the spin
/// wheel's tents, behind the big tree between the grey rocks and the house. The door frame's foot against the cliff
/// (the ground's height there); its look is `DOOR_PIECES`, between the same potted plants as there. A dirt path runs
/// to it from the village's road (report 377: no flowers along it and no signpost).
const DOOR_AT: [f32; 3] = [279.0, 27.47, 321.6];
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
/// The lake that fills the infield (the user's request of 2026-12-09: "I want the center of the race track to be a
/// large lake"): the basin it lies in (the editor's pit, flat over its inner half), its half-widths short of the
/// track's by `LAKE_SHORE` and `LAKE_DEEP` deep; its water's height (so its edge is where the basin's side passes
/// that height), the water's look (the Farm Road's pond's, beside its pines) and how far the sand reaches past the
/// water's edge.
const LAKE_SHORE: f32 = 10.0;
const LAKE_DEEP: f32 = 4.0;
const LAKE_LEVEL: f32 = -0.8;
const WATER_LOOK: u32 = FARM_ROAD;
const LAKE_SAND: f32 = 3.5;
/// The wood (the user's request of 2026-12-09: "remove all of those trees and replace them with pine trees. I want
/// it to be dense"): the Farm Road's pines, its foliage key 4 (model 200, trunks solid against the hero: SPEC-0018
/// Tree trunks; SPEC-0060), borrowed from that world as the reed field borrows 909's reeds. They stand on a grid
/// `PINE_STEP` apart, each moved by up to `PINE_JITTER`, over the land from `PINES_IN` (up to 5 more here and
/// there) to `PINES_OUT` past the track's half-widths, clear of the way out (`exit_gap`), in patches `PLANT_CELL`
/// across, with the shade the Farm Road's own pine records give theirs.
pub const PINE_WORLD: u32 = FARM_ROAD;
const PINE_KEY: u32 = 4;
const PINE_STEP: f32 = 8.5;
const PINE_JITTER: f32 = 2.5;
const PINES_IN: f32 = 21.0;
const PINES_OUT: f32 = BOUND_OUT + 2.0;
const PINE_SHADE: [u8; 4] = [64, 64, 64, 128];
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
    /// The betting screen while it is open: the Whinny picked.
    pub screen: Option<usize>,
    /// The Whinny bet on for the race under way.
    pub bet: Option<usize>,
    /// The last Whinny picked (the screen opens on it).
    pick: usize,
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
pub(super) fn yaw_of(x: f32, z: f32) -> f32 {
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
pub(super) fn hills() -> Vec<le::Hill> {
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
    // The lake's basin.
    let (half, _) = lake_basin();
    v.push(le::Hill { place: Place { at: [0.0; 3], turn: [0.0; 3], size: [2.0 * half[0], LAKE_DEEP, 2.0 * half[1]] }, shape: 3 });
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
    let wall = |pieces: &mut Vec<Piece>, p: [f32; 2], q: [f32; 2]| {
        let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
        let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
        pieces.push(Piece::Solid(le::Solid { shape: le::Shape::Box, place: Place { at: [mid[0], -4.0, mid[1]], turn: [yaw_along(dx, dz), 0.0, 0.0], size: [dx.hypot(dz) + 1.0, 60.0, 2.0] }, invisible: true }));
    };
    // The way out's bay (report 385): the wall left out `EXIT_BAY` each side of the door's angle (`lo` to `hi`, along
    // the oval), with sides from the wall to the cliff and a back along the cliff's face.
    let (_, _, door) = exit_door();
    let door = door.rem_euclid(std::f32::consts::TAU);
    let (rx, rz) = (AXES[0] + BOUND_OUT, AXES[1] + BOUND_OUT);
    let half = EXIT_BAY / (rx * door.sin()).hypot(rz * door.cos());
    let (lo, hi) = (door - half, door + half);
    for i in 0..N {
        let (a, b) = (i as f32 / N as f32 * std::f32::consts::TAU, (i + 1) as f32 / N as f32 * std::f32::consts::TAU);
        if b <= lo || a >= hi {
            wall(pieces, rim(BOUND_OUT, a).0, rim(BOUND_OUT, b).0);
            continue;
        }
        if a < lo {
            wall(pieces, rim(BOUND_OUT, a).0, rim(BOUND_OUT, lo).0);
        }
        if b > hi {
            wall(pieces, rim(BOUND_OUT, hi).0, rim(BOUND_OUT, b).0);
        }
    }
    let back = EDGE_LOOKS[0].2.out;
    for a in [lo, hi] {
        wall(pieces, rim(BOUND_OUT, a).0, rim(back, a).0);
    }
    wall(pieces, rim(back, lo).0, rim(back, hi).0);
}

/// The lake's basin's half-widths, and how far out its water's edge is as a share of them (the pit's side,
/// `Hill::lift` shape 3, is its depth times (1 + cos(pi t)) / 2 at t = (r - 0.5) / 0.5).
fn lake_basin() -> ([f32; 2], f32) {
    let t = (2.0 * (-LAKE_LEVEL / LAKE_DEEP) - 1.0).clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
    ([AXES[0] - LAKE_SHORE, AXES[1] - LAKE_SHORE], 0.5 + 0.5 * t)
}

/// The lake: sand round the water's edge and the water (a sheet over the whole of it: where the ground is higher
/// it is hidden).
fn lake(pieces: &mut Vec<Piece>) {
    let (half, edge) = lake_basin();
    let [aw, bw] = half.map(|h| h * edge);
    pieces.push(Piece::Paint(le::Paint {
        place: Place { at: [0.0, -LAKE_DEEP - 0.5, 0.0], turn: [0.0; 3], size: [2.0 * (aw + LAKE_SAND), LAKE_DEEP + 2.0, 2.0 * (bw + LAKE_SAND)] },
        look: 2,
        square: false,
        texture: None,
        repeat: neopets_sim::terrain::LOOK_REPEAT,
        soft: 0.0,
    }));
    pieces.push(Piece::Water(le::Water { place: Place { at: [0.0, LAKE_LEVEL, 0.0], turn: [0.0; 3], size: [2.0 * aw + 2.0, 1.0, 2.0 * bw + 2.0] }, deep: false, back: None, look: Some(WATER_LOOK), flow: None }));
}

/// How far (x, z) is past the track's half-widths: the `out` of the oval through it (`rim`).
fn out_of(x: f32, z: f32) -> f32 {
    let f = |o: f32| (x / (AXES[0] + o)).powi(2) + (z / (AXES[1] + o)).powi(2);
    let (mut lo, mut hi) = (-AXES[1] + 0.01, 4000.0);
    for _ in 0..48 {
        let m = (lo + hi) / 2.0;
        if f(m) > 1.0 {
            lo = m;
        } else {
            hi = m;
        }
    }
    (lo + hi) / 2.0
}

/// The wood's trees (`PINE_STEP`): each one's foot on the ground, yaw (radians) and scale (the key's range).
fn pine_spots(hills: &[le::Hill], track: &Track) -> Vec<([f32; 3], f32, f32)> {
    use neopets_sim::foliage as fo;
    let Some(kind) = fo::kind(PINE_KEY) else { return Vec::new() };
    let exit = exit_path(track);
    let shoot = super::gallery::Frame::new(track);
    let n = ((AXES[0] + PINES_OUT) / PINE_STEP).ceil() as i32 + 1;
    let mut v = Vec::new();
    for i in -n..=n {
        for j in -n..=n {
            let k = ((i + n) * (2 * n + 1) + (j + n)) as u32;
            let x = i as f32 * PINE_STEP + PINE_JITTER * (2.0 * spread(k, 40.0) - 1.0);
            let z = j as f32 * PINE_STEP + PINE_JITTER * (2.0 * spread(k, 41.0) - 1.0);
            let out = out_of(x, z);
            if out < PINES_IN + 5.0 * spread(k, 42.0) || out > PINES_OUT || exit_gap(&exit, x, z) < EXIT_CLEAR || shoot.cleared(x, z, 1.5, true) {
                continue;
            }
            let scale = kind.s0 + (fo::scale_max(&kind) - kind.s0) * spread(k, 43.0);
            v.push(([x, ground(hills, x, z) - 0.3, z], (2.0 * spread(k, 44.0) - 1.0) * std::f32::consts::PI, scale));
        }
    }
    v
}

/// The wood as the racetrack world's foliage (`Play::enter_flat`), its trees in patches `PLANT_CELL` across (the
/// painted plants' patches, play.rs `plant_patches`), their models the Farm Road's.
pub fn pines() -> Vec<LivePatch> {
    use neopets_sim::foliage as fo;
    let Some(kind) = fo::kind(PINE_KEY) else { return Vec::new() };
    let Some(model) = kind.near else { return Vec::new() };
    let plants = pine_spots(&hills(), &Track::new()).into_iter().map(|(at, yaw, scale)| fo::Placed { position: at, yaw, scale, colour: PINE_SHADE, up: [0.0, 1.0, 0.0] }).collect();
    super::plant_patches(kind, model, Some(PINE_WORLD), None, plants, &mut neopets_sim::rng::Rng::seeded(RACE_WORLD))
}

/// The ground's height in the racetrack world at (x, z): the floor and the hills.
pub(super) fn ground(hills: &[le::Hill], x: f32, z: f32) -> f32 {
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
    Piece::Added(le::Added { thing: le::Thing::SceneryNear { pack, at: point, radius, walls: None }, place: Place { at, turn: [yaw, 0.0, 0.0], size: [s; 3] }, hidden: false, walks: None, emerge: None, own: false, stay: None, fight: Default::default(), sale: None, solid: le::Collide::Own })
}

/// The same on the racetrack's ground at (x, z), sunk `sink` into it.
fn grown(hills: &[le::Hill], look: Near, p: [f32; 2], yaw: f32, s: f32, sink: f32) -> Piece {
    near_at(look, [p[0], ground(hills, p[0], p[1]) - sink, p[1]], yaw, s)
}

/// The land's boulders, flowers and grass (copies of the disc's scenery, laid out by this build, spread by
/// `spread`; the pines are foliage, `pines`): boulders round the lake's edge (some in the water, some in pairs) and
/// on its banks, at the feet of the wood's trees (more along its edge, where they are seen) and along the cliffs'
/// foot; bellflowers in clumps along the fence, outside it; tall grass between the fence and the wood. Clear of the
/// way out, the bookie and the hero's place.
fn plants(pieces: &mut Vec<Piece>, hills: &[le::Hill], track: &Track) {
    use std::f32::consts::TAU;
    let keep = [bookie_at(track), track.beside(-2.5, FENCE_OUT + 5.5)];
    let exit = exit_path(track);
    // The Crokabek Shoot's clearing and path (play/gallery.rs) are kept clear too; the boulders at the cliff's foot behind
    // its birds stay.
    let shoot = super::gallery::Frame::new(track);
    let clear = |p: [f32; 2], r: f32| keep.iter().all(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > r) && exit_gap(&exit, p[0], p[1]) > r && !shoot.cleared(p[0], p[1], r, true);
    let clump = |pieces: &mut Vec<Piece>, p: [f32; 2], k: u32| {
        for i in 0..3 {
            let j = k * 7 + i;
            let a = (i as f32 / 3.0 + 0.3 * spread(j, 20.0)) * TAU;
            let d = 0.8 + 1.6 * spread(j, 21.0);
            pieces.push(grown(hills, FLOWERS, [p[0] + d * a.cos(), p[1] + d * a.sin()], 360.0 * spread(j, 22.0), 1.1 + 0.5 * spread(j, 23.0), 0.1));
        }
    };
    // A boulder sized `s` (of its size on the disc), sunk a little into the ground.
    let rock = |pieces: &mut Vec<Piece>, p: [f32; 2], k: u32, s: f32| {
        if exit_gap(&exit, p[0], p[1]) < 4.0 || shoot.cleared(p[0], p[1], 2.0, false) {
            return;
        }
        let (look, fit) = ROCKS[(k % ROCKS.len() as u32) as usize];
        pieces.push(grown(hills, look, p, 360.0 * spread(k, 30.0), s * fit, 0.8 * s));
    };
    // Round the lake's edge, from a little in the water to a little up the bank, every third with a smaller one
    // beside it.
    let (half, edge) = lake_basin();
    let [aw, bw] = half.map(|h| h * edge);
    const SHORE: u32 = 40;
    for k in 0..SHORE {
        let a = (k as f32 + 0.7 * spread(k, 50.0)) / SHORE as f32 * TAU;
        let p = [aw * a.cos(), bw * a.sin()];
        let n = [p[0] / (aw * aw), p[1] / (bw * bw)];
        let l = n[0].hypot(n[1]).max(1e-6);
        let n = [n[0] / l, n[1] / l];
        let off = -2.0 + 6.0 * spread(k, 51.0);
        let q = [p[0] + n[0] * off, p[1] + n[1] * off];
        let s = 0.18 + 0.32 * spread(k, 52.0);
        rock(pieces, q, k, s);
        if k % 3 == 0 {
            let side = 3.0 + 2.0 * spread(k, 53.0);
            rock(pieces, [q[0] - n[1] * side, q[1] + n[0] * side], k + 3, s * 0.5);
        }
    }
    // On the banks between the lake and the rail.
    for k in 0..14u32 {
        let a = (k as f32 + spread(k, 54.0)) / 14.0 * TAU;
        let f = 0.35 + 0.3 * spread(k, 55.0);
        let (rx, rz) = (aw + (AXES[0] + RAIL_IN - aw) * f, bw + (AXES[1] + RAIL_IN - bw) * f);
        rock(pieces, [rx * a.cos(), rz * a.sin()], k + 60, 0.14 + 0.16 * spread(k, 56.0));
    }
    // At the wood's trees' feet: every third along its edge, every eleventh inside it.
    for (i, (at, _, _)) in pine_spots(hills, track).into_iter().enumerate() {
        let i = i as u32;
        let out = out_of(at[0], at[2]);
        if out > BOUND_OUT - 5.0 || !((out < PINES_IN + 14.0 && i % 3 == 0) || i % 11 == 0) {
            continue;
        }
        let a = spread(i, 57.0) * TAU;
        let d = 2.5 + 1.5 * spread(i, 58.0);
        rock(pieces, [at[0] + d * a.cos(), at[2] + d * a.sin()], i + 100, 0.2 + 0.25 * spread(i, 59.0));
    }
    // Along the cliffs' foot.
    for k in 0..24u32 {
        let a = (k as f32 + spread(k, 32.0)) / 24.0 * TAU;
        let (p, _) = rim(BOUND_OUT - 2.0 - 4.0 * spread(k, 33.0), a);
        rock(pieces, p, k + 1000, 0.45 + 0.45 * spread(k, 34.0));
    }
    // Bellflowers along the fence, outside it.
    for k in 0..8u32 {
        let p = track.beside((k as f32 + 0.5 * spread(k, 34.0)) / 8.0 * track.length, FENCE_OUT + 4.0);
        if clear(p, 5.0) {
            clump(pieces, p, k + 200);
        }
    }
    // Tall grass between the fence and the wood.
    for k in 0..24u32 {
        let a = (k as f32 + spread(k, 35.0)) / 24.0 * TAU;
        let (p, _) = rim(FENCE_OUT + 2.5 + 8.0 * spread(k, 36.0), a);
        if clear(p, 6.0) {
            pieces.push(grown(hills, GRASS, p, 360.0 * spread(k, 37.0), 0.6 + 0.4 * spread(k, 38.0), 0.2));
        }
    }
}

/// A model added from the disc.
fn model(at: [f32; 3], yaw: f32, size: [f32; 3], (pack, object): (u32, u32)) -> Piece {
    Piece::Added(le::Added { thing: le::Thing::Model { pack, object }, place: Place { at, turn: [yaw, 0.0, 0.0], size }, hidden: false, walks: None, emerge: None, own: false, stay: None, fight: Default::default(), sale: None, solid: le::Collide::Own })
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

/// The way out's door (`EXIT_ALONG`): its frame's foot against the cliff (the edge's first look, `EDGE_LOOKS`), the way
/// out of the cliff (toward the middle) and its angle round the oval (`rim`).
fn exit_door() -> ([f32; 2], [f32; 2], f32) {
    let g = Track::new().beside(EXIT_ALONG, FENCE_OUT + 16.0);
    let o = out_of(g[0], g[1]);
    let a = (g[1] / (AXES[1] + o)).atan2(g[0] / (AXES[0] + o));
    let (p, n) = rim(EDGE_LOOKS[0].2.out, a);
    (p, n, a)
}

/// The way out's path (x, z): from just out of the door straight in through the wood, then round to the bookie's front.
fn exit_path(track: &Track) -> Vec<[f32; 2]> {
    let (p, n, a) = exit_door();
    vec![
        [p[0] + n[0] * 2.0, p[1] + n[1] * 2.0],
        rim(55.0, a).0,
        track.beside(EXIT_ALONG - 4.0, FENCE_OUT + 24.0),
        track.beside(EXIT_ALONG - 14.0, FENCE_OUT + 12.0),
        track.beside(-4.0, FENCE_OUT + 6.5),
    ]
}

/// How far (x, z) is from the way out: from its path's middle line, less `EXIT_DOOR_CLEAR` - `EXIT_CLEAR` round its
/// door (the path's first point; so a gap under `EXIT_CLEAR` is in its lane or round its door).
fn exit_gap(path: &[[f32; 2]], x: f32, z: f32) -> f32 {
    let line = path
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
            (x - a[0] - dx * t).hypot(z - a[1] - dz * t)
        })
        .fold(f32::MAX, f32::min);
    let p = path[0];
    line.min((x - p[0]).hypot(z - p[1]) - (EXIT_DOOR_CLEAR - EXIT_CLEAR))
}

/// The way out (`EXIT_ALONG`): the path, the door's way through (the editor's door: the game's prompt and fade, back to
/// Meridell beside the way in), the door's pieces turned to face the middle, and a pot each side.
fn exit(pieces: &mut Vec<Piece>, hills: &[le::Hill], track: &Track) {
    let (p, n, _) = exit_door();
    let yaw = yaw_of(n[0], n[1]);
    let y = ground(hills, p[0], p[1]);
    let r = yaw.to_radians();
    // A point `side` along the door's face (its own x) and `out` in front of it (its own z).
    let at = |side: f32, out: f32| [p[0] + side * r.cos() + out * r.sin(), p[1] - side * r.sin() + out * r.cos()];
    let points = exit_path(track).into_iter().map(|q| [q[0], ground(hills, q[0], q[1]), q[1]]).collect();
    pieces.push(Piece::Path(le::Path { place: Place::default(), points, look: 0, width: DOOR_PATH_WIDTH, closed: false }));
    let d = at(0.0, 1.6);
    pieces.push(Piece::Door(le::Door { place: Place { at: [d[0], y, d[1]], turn: [yaw, 0.0, 0.0], size: [3.6, 5.0, 1.6] }, to: le::Action::Go { pack: MERIDELL, point: WAY_BACK_POINT }, touch: false, exit: true }));
    for &(leaf, piece, [dx, dy, dz]) in &DOOR_PIECES {
        let q = at(dx, dz);
        let place = Place { at: [q[0], y + dy, q[1]], turn: [yaw, 0.0, 0.0], size: [1.0; 3] };
        pieces.push(Piece::Added(le::Added { thing: le::Thing::Scenery { pack: MERIDELL, tree: 0, leaf, piece }, place, hidden: false, walks: None, emerge: None, own: false, stay: None, fight: Default::default(), sale: None, solid: le::Collide::Own }));
    }
    for s in [-1.0f32, 1.0] {
        let q = at(s * 4.5, 3.2);
        pieces.push(near_at(POT, [q[0], y, q[1]], yaw, 1.0));
    }
}

/// Where the bookie stands: outside the fence, a little past the line.
fn bookie_at(track: &Track) -> [f32; 2] {
    track.beside(-6.0, FENCE_OUT + 3.5)
}

/// The racetrack as the user edited it and shipped it (2026-12-12, "I edited the whinny racing world how do we push
/// that edit?"): the level file the editor saved, built into the program. It began as `built_edits` and the user sank
/// the rocks into the ground, added rocks, a bush and a model, lowered a hill, moved the bookie and changed the music.
/// This build's own content: pieces of the level format that name the disc's models and scenery by number.
const SHIPPED: &str = include_str!("racetrack.txt");

/// The racetrack world: the shipped file (`SHIPPED`), or the code's own (`built_edits`) if that file can't be read
/// whole. Read once.
pub fn world_edits() -> le::Edits {
    static WORLD: std::sync::OnceLock<le::Edits> = std::sync::OnceLock::new();
    WORLD
        .get_or_init(|| match le::Edits::parse(SHIPPED) {
            (e, errors) if errors.is_empty() && e.level.is_some() => e,
            (_, errors) => {
                bevy::log::warn!("the shipped racetrack has {} unreadable lines; the code's is used", errors.len());
                built_edits()
            }
        })
        .clone()
}

/// The racetrack world the code builds from the level editor's pieces (rebuilt the same each time): what the shipped
/// file began as.
pub fn built_edits() -> le::Edits {
    let track = Track::new();
    let hills = hills();
    let mut e = le::Edits { level: Some(le::NewLevel { name: "Whinny Racetrack".into(), ground: 1, sky: 1, music: Some(MUSIC), light: Some(LIGHT), haze: Some(le::Haze::From(FARM_ROAD)), base: None, keep_script: false, script_off: Default::default(), sun: None, ambient: None, interior: false, joins: Default::default() }), ..Default::default() };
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
    // The finish line (report 369, "can you add in a finish line"): a white strip across the dirt where the race
    // starts and ends (the path look "snow"; a narrower path lies over a wider one).
    let (a, b) = (track.beside(0.0, -TRACK_WIDTH / 2.0), track.beside(0.0, TRACK_WIDTH / 2.0));
    pieces.push(Piece::Path(le::Path { place: Place::default(), points: vec![[a[0], 0.0, a[1]], [b[0], 0.0, b[1]]], look: FINISH_LOOK, width: FINISH_WIDTH, closed: false }));
    for h in &hills {
        pieces.push(Piece::Hill(*h));
    }
    fence(&mut pieces, &track, &hills, FENCE_OUT, 1.0);
    fence(&mut pieces, &track, &hills, RAIL_IN, 0.55);
    lake(&mut pieces);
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
        emerge: None, own: false, stay: None, fight: Default::default(), sale: None,
        solid: le::Collide::Own,
    }));
    // The way back (report 385): the way in's door in the cliff behind the hero's place, and a path from it to the
    // bookie.
    exit(&mut pieces, &hills, &track);
    for (k, p) in pieces.into_iter().enumerate() {
        e.pieces.insert(k as u32 + 1, p);
    }
    e
}

/// The way in, added to Meridell's own edits while the mod is on (`DOOR_AT`): the path from the road, the house's
/// wooden door (`DOOR_PIECES`) in the cliff and the way through it (the editor's door: the game's prompt and fade),
/// with pots of flowers each side, and tall grass and a boulder at the cliff's foot (reports 367, 368 and 377: no
/// flowers along the path and no signpost).
pub fn add_way_in(pack: u32, e: &mut le::Edits) {
    if pack != MERIDELL || !on() {
        return;
    }
    let [x, y, z] = DOOR_AT;
    let mut v = vec![
        Piece::Path(le::Path { place: Place::default(), points: DOOR_PATH.iter().map(|p| [p[0], y, p[1]]).collect(), look: 0, width: DOOR_PATH_WIDTH, closed: false }),
        Piece::Door(le::Door { place: Place { at: [x, y, z + 1.6], turn: [0.0; 3], size: [3.6, 5.0, 1.6] }, to: le::Action::Go { pack: RACE_WORLD, point: 0 }, exit: false, touch: false }),
        near_at(SMALL_BOULDER, [x - 10.5, y - 0.3, z + 3.0], 40.0, 0.9),
    ];
    for &(leaf, piece, [dx, dy, dz]) in &DOOR_PIECES {
        let place = Place { at: [x + dx, y + dy, z + dz], turn: [0.0; 3], size: [1.0; 3] };
        v.push(Piece::Added(le::Added { thing: le::Thing::Scenery { pack: MERIDELL, tree: 0, leaf, piece }, place, hidden: false, walks: None, emerge: None, own: false, stay: None, fight: Default::default(), sale: None, solid: le::Collide::Own }));
    }
    for s in [-1.0f32, 1.0] {
        v.push(near_at(POT, [x + s * 4.5, y, z + 3.2], 0.0, 1.0));
        v.push(near_at(GRASS, [x + s * 7.8, y - 0.2, z + 1.4], 90.0 + s * 40.0, 0.8));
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
            // Not under one of the user's worlds built on the village's land (`base 1023`): its pieces are its own.
            if self.world.pack == MERIDELL && self.world.land_of.is_none() {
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
        if let Some(pick) = self.race.bet {
            let won = r.payout(pick);
            // The result shows when the first three are over the line: a Whinny behind them has no place yet.
            let came = r.place(pick).map_or_else(|| "wasn't in the first three".to_string(), |p| format!("came {}", place_name(p)));
            if won > 0 {
                text += &format!("\nYour {} {came}: {won} NP!", NAMES[pick]);
                self.party_add(COIN, won);
            } else {
                text += &format!("\nYour {} {came}. Better luck next race!", NAMES[pick]);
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
        if let Some(mut k) = self.race.screen {
            let panel = std::mem::take(&mut self.panel_latch);
            // Left and Right (or Up and Down) go round the Whinnies (report 382: one bet, on a colour).
            let back = panel.left || panel.up;
            let on = panel.right || panel.down;
            if back {
                k = (k + RUNNERS - 1) % RUNNERS;
            } else if on {
                k = (k + 1) % RUNNERS;
            }
            if back || on {
                self.cue(MENU_MOVE_CUE);
            }
            self.race.screen = Some(k);
            self.race.pick = k;
            if panel.triangle {
                self.race.screen = None;
                self.cue(MENU_BACK_CUE);
            } else if input.attack || input.jump || panel.circle || panel.cross {
                self.race_bet(k);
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
    fn race_bet(&mut self, k: usize) {
        self.race.screen = None;
        if !neopets_sim::race::can_bet(self.state.neopoints) {
            self.race_banner(format!("You need {STAKE} NP to bet"), 180);
            self.cue(MENU_BACK_CUE);
            return;
        }
        self.state.neopoints -= STAKE;
        self.race.bet = Some(k);
        self.race.watch = None;
        self.race.race = Some(Race::new(Track::new().length, &mut self.rng));
        self.race.phase = Phase::Countdown;
        self.race.clock = 0;
        self.cue(MENU_OPEN_CUE);
    }

    /// The betting screen while it is open (race_view.rs): the Whinny picked and the purse.
    pub fn race_screen(&self) -> Option<(usize, i32)> {
        self.race.screen.filter(|_| self.world.pack == RACE_WORLD).map(|k| (k, self.state.neopoints))
    }

    /// The race's lines at the top right while one runs: the bet, then the places.
    pub fn race_lines(&self) -> Vec<String> {
        let (Some(r), true) = (self.race.race.as_ref(), self.world.pack == RACE_WORLD) else { return Vec::new() };
        let mut v = Vec::new();
        if let Some(k) = self.race.bet {
            v.push(format!("Your bet: {}", NAMES[k]));
        }
        if self.race.phase == Phase::Countdown {
            return v;
        }
        let watched = self.race.watch.unwrap_or_else(|| r.leader());
        for (place, &k) in r.standings().iter().enumerate() {
            let mine = self.race.bet == Some(k);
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
        // Reports 367, 368 and 377: the house's door, all its pieces, between its potted plants; no flowers along the
        // path and no signpost.
        let door = |a: &le::Added| matches!(a.thing, le::Thing::Scenery { pack: MERIDELL, tree: 0, leaf, piece } if DOOR_PIECES.iter().any(|d| (d.0, d.1) == (leaf, piece)));
        let added: Vec<&le::Added> = e.pieces.values().filter_map(|p| if let Piece::Added(a) = p { Some(a) } else { None }).collect();
        assert_eq!(added.iter().filter(|a| door(a)).count(), DOOR_PIECES.len());
        let near = |a: &le::Added| if let le::Thing::SceneryNear { pack, at, radius, .. } = a.thing { Some((pack, at, radius)) } else { None };
        assert_eq!(added.iter().filter(|a| near(a) == Some(POT)).count(), 2);
        assert!(added.iter().all(|a| door(a) || near(a).is_some_and(|l| [POT, GRASS, SMALL_BOULDER].contains(&l))));
        // The way back goes to that point.
        let w = built_edits();
        assert!(w.pieces.values().any(|p| matches!(p, Piece::Door(d) if d.to == le::Action::Go { pack: MERIDELL, point: WAY_BACK_POINT })));
    }

    #[test]
    fn the_shipped_racetrack_reads_whole_and_keeps_the_track() {
        let (e, errors) = le::Edits::parse(SHIPPED);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(world_edits(), e);
        let built = built_edits();
        // The race runs on the code's track: the shipped world keeps its start, its closed track path, the finish
        // line and the door back to Meridell.
        assert_eq!(e.start, built.start);
        let paths = |w: &le::Edits| w.pieces.values().filter_map(|p| if let Piece::Path(x) = p { Some(x.clone()) } else { None }).collect::<Vec<_>>();
        for p in paths(&built) {
            assert!(paths(&e).contains(&p), "the shipped world lacks a path of the code's ({} points)", p.points.len());
        }
        assert!(e.pieces.values().any(|p| matches!(p, Piece::Door(d) if d.to == le::Action::Go { pack: MERIDELL, point: WAY_BACK_POINT })));
        assert_eq!(e.level.as_ref().map(|l| l.name.as_str()), Some("Whinny Racetrack"));
    }

    #[test]
    fn the_world_has_its_pieces() {
        let e = built_edits();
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
        let e = built_edits();
        let line: Vec<[f32; 2]> = (0..720).map(|i| t.at(i as f32 / 720.0 * t.length).0).collect();
        let mut n = 0;
        for p in e.pieces.values() {
            let Piece::Added(a) = p else { continue };
            if !matches!(a.thing, le::Thing::SceneryNear { .. } | le::Thing::Scenery { .. }) {
                continue;
            }
            n += 1;
            let [x, _, z] = a.place.at;
            // The way out's door and its pots stand in the cliff's bay (report 385).
            let (door, _, _) = exit_door();
            if (x - door[0]).hypot(z - door[1]) < 6.0 {
                continue;
            }
            let d = line.iter().map(|q| (q[0] - x).hypot(q[1] - z)).fold(f32::MAX, f32::min);
            assert!(d > FENCE_OUT + 1.0, "a copy at {x}, {z} is {d} from the track's middle");
            // Inside the land's edge.
            let e = (x / (AXES[0] + BOUND_OUT)).powi(2) + (z / (AXES[1] + BOUND_OUT)).powi(2);
            assert!(e < 1.0, "a copy at {x}, {z} is past the edge");
        }
        assert!(n > 150, "{n} copies");
    }

    /// Report 369 ("can you add in a finish line"): a white strip across the dirt where the race starts and ends.
    #[test]
    fn the_finish_line_crosses_the_track_at_the_start() {
        let (t, e) = (Track::new(), built_edits());
        let lines: Vec<&le::Path> = e.pieces.values().filter_map(|p| if let Piece::Path(x) = p { (!x.closed && le::PATH_LOOKS[x.look as usize] == "snow").then_some(x) } else { None }).collect();
        assert_eq!(lines.len(), 1);
        let x = lines[0];
        let (a, b) = (x.points[0], x.points[1]);
        let start = t.at(0.0).0;
        assert!(((a[0] + b[0]) / 2.0 - start[0]).hypot((a[2] + b[2]) / 2.0 - start[1]) < 0.01);
        assert!(((a[0] - b[0]).hypot(a[2] - b[2]) - TRACK_WIDTH).abs() < 0.01);
    }

    /// Reports 370 and 371 ("All the rocks you placed down have missing sides to them"): every rock is a whole
    /// boulder (every piece round its point), none a single piece (but the way out's door, report 385, which is the
    /// way in's pieces one by one).
    #[test]
    fn the_rocks_are_whole_boulders() {
        let e = built_edits();
        let mut rocks = 0;
        for p in e.pieces.values() {
            let Piece::Added(a) = p else { continue };
            let door = matches!(a.thing, le::Thing::Scenery { pack: MERIDELL, tree: 0, leaf, piece } if DOOR_PIECES.iter().any(|d| (d.0, d.1) == (leaf, piece)));
            assert!(door || !matches!(a.thing, le::Thing::Scenery { .. }), "a single piece: {:?}", a.thing);
            if let le::Thing::SceneryNear { pack, at, radius, .. } = a.thing {
                rocks += usize::from(ROCKS.iter().any(|(l, _)| *l == (pack, at, radius)));
            }
        }
        assert!(rocks > 100, "{rocks} rocks");
        assert!(ROCKS.iter().all(|&((pack, _, r), fit)| pack == FARM_ROAD && r > 5.0 && (0.3..=1.0).contains(&fit)));
    }

    #[test]
    fn the_wood_is_dense_and_leaves_the_walk_open() {
        let (t, h) = (Track::new(), hills());
        let spots = pine_spots(&h, &t);
        assert!(spots.len() > 500, "{} pines", spots.len());
        let line: Vec<[f32; 2]> = (0..720).map(|i| t.at(i as f32 / 720.0 * t.length).0).collect();
        let exit = exit_path(&t);
        for (at, _, s) in &spots {
            // A trunk (5.5 x its scale round) stands well out from the fence, so the hero walks round it.
            let d = line.iter().map(|q| (q[0] - at[0]).hypot(q[1] - at[2])).fold(f32::MAX, f32::min);
            assert!(d - 5.5 * s > FENCE_OUT + 6.0, "a pine at {at:?} is {d} from the track's middle");
            assert!(exit_gap(&exit, at[0], at[2]) >= EXIT_CLEAR, "a pine at {at:?} is in the way out");
        }
        let n: usize = pines().iter().map(|p| p.plants.len()).sum();
        assert_eq!(n, spots.len());
    }

    /// Report 385: the way out is the way in's door in the cliff, the invisible wall opened in front of it and closed
    /// behind it, and a path from it to the bookie.
    #[test]
    fn the_way_out_is_a_door_in_the_cliff_with_a_path_to_the_bookie() {
        let e = built_edits();
        let (p, n, a) = exit_door();
        assert!((out_of(p[0], p[1]) - EDGE_LOOKS[0].2.out).abs() < 0.5);
        let doors: Vec<&le::Door> = e.pieces.values().filter_map(|x| if let Piece::Door(d) = x { Some(d) } else { None }).collect();
        assert_eq!(doors.len(), 1);
        assert!(doors[0].exit && matches!(doors[0].to, le::Action::Go { pack: MERIDELL, point: WAY_BACK_POINT }));
        assert!((doors[0].place.at[0] - p[0] - n[0] * 1.6).hypot(doors[0].place.at[2] - p[1] - n[1] * 1.6) < 0.01);
        let pieces = e.pieces.values().filter(|x| matches!(x, Piece::Added(le::Added { thing: le::Thing::Scenery { pack: MERIDELL, tree: 0, leaf, piece }, .. }) if DOOR_PIECES.iter().any(|d| (d.0, d.1) == (*leaf, *piece)))).count();
        assert_eq!(pieces, DOOR_PIECES.len());
        // Inside an invisible wall's box (seen from above).
        let walled = |q: [f32; 2]| {
            e.pieces.values().any(|x| match x {
                Piece::Solid(s) if s.invisible => {
                    let r = s.place.turn[0].to_radians();
                    let (dx, dz) = (q[0] - s.place.at[0], q[1] - s.place.at[2]);
                    let (lx, lz) = (dx * r.cos() - dz * r.sin(), dx * r.sin() + dz * r.cos());
                    lx.abs() < s.place.size[0] / 2.0 && lz.abs() < s.place.size[2] / 2.0
                }
                _ => false,
            })
        };
        // The walk from the wood to the door is open; behind the door, and either side of the bay, the wall stands.
        for k in 0..=24 {
            let o = 70.0 + k as f32 * (EDGE_LOOKS[0].2.out - 1.5 - 70.0) / 24.0;
            assert!(!walled(rim(o, a).0), "the way to the door is walled {o} out");
        }
        assert!(walled(rim(EDGE_LOOKS[0].2.out + 0.5, a).0));
        // The bay is the door's and its pots' room, no wider: its sides stand EXIT_BAY each side of the door.
        let (rx, rz) = (AXES[0] + BOUND_OUT, AXES[1] + BOUND_OUT);
        let half = EXIT_BAY / (rx * a.sin()).hypot(rz * a.cos());
        for s in [-1.0, 1.0] {
            assert!(walled(rim(83.0, a + s * half).0), "the bay's side {s}");
            assert!(walled(rim(BOUND_OUT, a + s * 2.0 * half).0), "the wall beside the bay {s}");
        }
        let b = bookie_at(&Track::new());
        let path = e.pieces.values().filter_map(|x| if let Piece::Path(q) = x { Some(q) } else { None }).find(|q| !q.closed && q.points.len() == 5).expect("the way out's path");
        let (first, last) = (path.points[0], path.points[4]);
        assert!((first[0] - p[0]).hypot(first[2] - p[1]) < 3.0);
        assert!((last[0] - b[0]).hypot(last[2] - b[1]) < 6.0);
    }

    #[test]
    fn the_lake_fills_the_infield_and_keeps_off_the_track() {
        let (t, h) = (Track::new(), hills());
        let (half, edge) = lake_basin();
        // Its edge (between the swells under the track): the water's height there.
        let a = 70f32.to_radians();
        let y = ground(&h, half[0] * edge * a.cos(), half[1] * edge * a.sin());
        assert!((y - LAKE_LEVEL).abs() < 0.05, "{y}");
        assert!(half[0] * edge > 0.75 * (AXES[0] + RAIL_IN) && half[1] * edge > 0.75 * (AXES[1] + RAIL_IN));
        // Inside the rail, the ground stays above the water.
        for i in 0..200 {
            let p = t.beside(i as f32 / 200.0 * t.length, RAIL_IN - 1.0);
            assert!(ground(&h, p[0], p[1]) > LAKE_LEVEL + 0.5);
        }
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
