//! Whinny races (the user's request of 2026-12-09): a built-in mod, off by default, and not in
//! the original game. With it on, the farm's gate between the tents beside Meridell's spin wheel
//! (world 1023) leads to a racetrack world of this build's own (`RACE_WORLD`), made of the level editor's
//! pieces: rolling grass, a round dirt track inside the farm's wooden fence (909's object 11),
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
/// Meridell's music (Meridell Plains' record), its lights and haze.
const MUSIC: i32 = 32;
const LIGHT: u32 = 719;
/// The way in, in Meridell: the gate's middle (between the spin wheel's tent and the small tent
/// east of it, in front of the hedge), the ground's height there, and the gate's turn (degrees
/// about y; it faces -z, the side the hero walks up from), and its fence pieces' length (shorter,
/// to fit between the hay bale and the tent).
const WAY_IN: [f32; 3] = [116.0, 28.8, 372.0];
const WAY_IN_YAW: f32 = 180.0;
const WAY_IN_FENCE: f32 = 0.6;
/// The ids of the way in's pieces in Meridell (far above any the user gives), and the point the way
/// back arrives at.
const WAY_IN_IDS: u32 = 900_001;
const WAY_BACK_POINT: u32 = WAY_IN_IDS + 100;
/// The countdown's steps and how long the result stays (ticks).
const COUNT_STEP: u32 = 60;
const RESULT_TICKS: u32 = 7 * 60;
/// How quickly the race camera follows its target: a share of the gap each tick.
const CAMERA_EASE: f32 = 0.06;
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
    v
}

/// The ground's height in the racetrack world at (x, z): the floor and the hills.
fn ground(hills: &[le::Hill], x: f32, z: f32) -> f32 {
    hills.iter().map(|h| h.lift(x, z)).sum()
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
    let mut e = le::Edits { level: Some(le::NewLevel { name: "Whinny Racetrack".into(), ground: 1, sky: 1, music: Some(MUSIC), light: Some(LIGHT), haze: Some(le::Haze::From(MERIDELL)) }), ..Default::default() };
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

/// The way in beside Meridell's spin wheel, added to Meridell's own edits while the mod is on: the
/// farm's gate in a short fence, and a door in it to the racetrack.
pub fn add_way_in(pack: u32, e: &mut le::Edits) {
    if pack != MERIDELL || !on() {
        return;
    }
    for (k, p) in gate_line(WAY_IN, WAY_IN_YAW, WAY_IN_FENCE, le::Action::Go { pack: RACE_WORLD, point: 0 }, false).into_iter().enumerate() {
        e.pieces.insert(WAY_IN_IDS + k as u32, p);
    }
    // Coming back, the hero stands a few steps out on the side the gate faces, facing away from it.
    let f = WAY_IN_YAW.to_radians();
    let front = [f.sin(), f.cos()];
    let back = Place { at: [WAY_IN[0] + front[0] * 3.5, WAY_IN[1], WAY_IN[2] + front[1] * 3.5], turn: [WAY_IN_YAW, 0.0, 0.0], size: [1.0; 3] };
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
                let k = r.leader();
                let d = r.runners[k].run;
                let p = track.beside(d, lane(k));
                let (_, t) = track.at(d);
                let n = track.outward(d);
                let y = self.ground_in(RACE_WORLD, p[0], p[1], 40.0).unwrap_or(0.0);
                Some((
                    [p[0] - t[0] * 13.0 + n[0] * 7.0, y + 6.0, p[1] - t[1] * 13.0 + n[1] * 7.0],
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
            let _ = std::mem::take(&mut self.panel_latch);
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
        for (place, &k) in r.standings().iter().enumerate() {
            let mine = self.race.bet.is_some_and(|(p, _)| p == k);
            v.push(format!("{}. {}{}", place + 1, NAMES[k], if mine { "  <" } else { "" }));
        }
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
        assert!(e.pieces.len() < 600, "{} pieces", e.pieces.len());
    }
}
