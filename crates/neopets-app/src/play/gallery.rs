//! The Crokabek Shoot (the user's request of 2026-12-12: "a mini game inside of the whinny racing world ... like duck
//! hunt. Where roberta shoots targets ... Crokabeks, and swamp Crokabeks as the targets ... they all fly along a wall
//! and they all fly straight, where from the player camera they are flying left or right along the wall"). This
//! build's own minigame, not in the original game; it comes with the Whinny races mod's racetrack world
//! (play/race.rs).
//!
//! A clearing is cut in the wood up to the cliff on the near side of the finish line, with a path from the bookie, a
//! white line to stand on and a sign. Square on the line starts a game: Roberta stands on it facing the cliff (Tor
//! hands over to her for the game, and back after it), the camera stands behind her, and the birds — the disc's
//! Crokabek and Swamp Crokabek records, loaded as the racers are — fly straight along the cliff's face, one or two at
//! a time, left or right, each at its own speed (neopets_sim::gallery holds the rounds, speeds and scores). The
//! game's aim marker (model 312) is the sight: either stick or the mouse moves it over the birds' line, and Circle
//! casts Roberta's own quick shot at it (her bolt, from her wand, three a flight). A bolt that meets a bird's body
//! (its hurt capsules, as her shots meet characters) knocks it out of the air: it plays its knock-down (animation 76,
//! SPEC-0065 Crokabek) and falls. Triangle stops. The score pays Neopoints.
use super::race::{self, Track, FENCE_OUT, FINISH_LOOK, RACE_WORLD};
use super::*;
use neopets_sim::gallery::{self as g, Event, Fate, Gallery, Kind, Phase};
use neopets_sim::level_edit::{self as le, Piece, Place};

/// The gallery's middle, along the track from the line (before it: toward +x of the oval's +z end; the way out is
/// on the other side of the line). The user's saved copy of the racetrack (report 396) keeps boulders of the old wood
/// there; this stretch has none between Roberta's line and the cliff.
const ALONG: f32 = -40.0;
/// Out from the track's centre line along the oval's outward line there: Roberta's line, the birds' line (in front of
/// the cliff, which stands about 80 out) and the clearing's inner edge.
const MARK_OUT: f32 = 58.0;
const LINE_OUT: f32 = 73.0;
const CLEAR_IN: f32 = 16.0;
/// The clearing's half width along the cliff, and how far the wood keeps from the path's middle.
const CLEAR_HALF: f32 = 40.0;
const PATH_CLEAR: f32 = 5.0;
/// The birds' line's half length (they start and end out of sight) and the heights they fly at, over the ground at
/// the line's middle.
const HALF: f32 = 22.0;
const HEIGHTS: (f32, f32) = (3.5, 15.0);
/// Where the sight may go on the line: its half width and its heights.
const SIGHT_HALF: f32 = 16.0;
const SIGHT_HEIGHTS: (f32, f32) = (1.5, 17.5);
/// The sight's speed with a stick pushed fully, units a second across and up.
const SIGHT_SPEED: [f32; 2] = [20.0, 15.0];
/// The camera behind Roberta: back, to her left (so she stands right of the middle), up, and the height it looks at
/// on the birds' line.
const CAMERA_BACK: f32 = 7.5;
const CAMERA_LEFT: f32 = 1.6;
const CAMERA_UP: f32 = 3.4;
const CAMERA_LOOK: f32 = 8.5;
/// How near the line's middle Roberta must stand to start, and the line's width.
const MARK_REACH: f32 = 2.5;
const MARK_WIDTH: f32 = 4.0;
/// The birds: the disc's records (region and ordinal, from `--level-catalog character crokabek`) and the slots they
/// load into.
const CROKABEK: (u32, usize) = (772, 5);
const SWAMP: (u32, usize) = (736, 9);
pub(super) const SLOTS: [u8; 2] = [244, 243];
/// The birds' clips (SPEC-0065 Crokabek, Animation ids and clips): the flying strafe forward (clip 1, a 16-key loop
/// with no root travel), and the knock-down of hit reaction kind 7 (clip 13, one-shot).
const FLY: u32 = 103;
const KNOCKED: u32 = 76;
/// A bolt meets a bird when its sphere, this much larger, meets the bird's hurt capsules (this build's allowance:
/// the birds are small and quick at 30 units).
const SLACK: f32 = 0.35;
/// The coin that adds its count to the purse (SPEC-0021 Coin pickups), for the prize.
const COIN: u16 = 135;
/// Sounds: a shot's contact cue on a bird (Roberta's weapon bank, SPEC-0036 World contact's default), the text box's
/// read-on cue for a round's start and the refusal cue.
const HIT_CUE: i32 = 6;
const ROUND_CUE: i32 = 0x97;
const BACK_CUE: i32 = 0xA2;
/// The sight's colour (the aim marker's draw colour scale; the game's dark red, brighter on the grey cliff).
const SIGHT_RGBA: [f32; 4] = [0.9, 0.08, 0.05, 1.0];

/// The gallery's frame on the land: the track's centre point at `ALONG`, the oval's outward line there and the line
/// across it (the camera's right, looking out), the points of Roberta's line and the birds' line, and the path in.
#[derive(Clone, Debug)]
pub(crate) struct Frame {
    pub o: [f32; 2],
    pub out: [f32; 2],
    pub side: [f32; 2],
    pub mark: [f32; 2],
    pub line: [f32; 2],
    pub path: Vec<[f32; 2]>,
}

impl Frame {
    pub fn new(track: &Track) -> Frame {
        let o = track.beside(ALONG, 0.0);
        let out = track.outward(ALONG);
        let side = [-out[1], out[0]];
        let at = |k: f32| [o[0] + out[0] * k, o[1] + out[1] * k];
        let mark = at(MARK_OUT);
        // From the bookie's side of the line, round outside the fence, then out to the line's middle.
        let path = vec![track.beside(-12.0, FENCE_OUT + 6.0), track.beside(ALONG + 16.0, FENCE_OUT + 8.0), track.beside(ALONG, CLEAR_IN + 4.0), at(MARK_OUT - 2.0)];
        Frame { o, out, side, mark, line: at(LINE_OUT), path }
    }

    /// (x, z) in the frame: along the line across (from the middle) and out from the track's centre.
    pub fn local(&self, x: f32, z: f32) -> [f32; 2] {
        let d = [x - self.o[0], z - self.o[1]];
        [d[0] * self.side[0] + d[1] * self.side[1], d[0] * self.out[0] + d[1] * self.out[1]]
    }

    /// Whether (x, z), `r` round, is in the clearing (out to the land's edge with `to_edge`, else stopping short of the
    /// birds' line, where the boulders at the cliff's foot stay) or near the path's middle.
    pub fn cleared(&self, x: f32, z: f32, r: f32, to_edge: bool) -> bool {
        let [a, b] = self.local(x, z);
        let far = if to_edge { f32::MAX } else { LINE_OUT - 6.0 };
        (a.abs() < CLEAR_HALF + r && b > CLEAR_IN - r && b < far) || self.path_gap(x, z) < PATH_CLEAR + r
    }

    fn path_gap(&self, x: f32, z: f32) -> f32 {
        self.path
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
                (x - a[0] - dx * t).hypot(z - a[1] - dz * t)
            })
            .fold(f32::MAX, f32::min)
    }

    /// A point `along` the birds' line.
    pub fn on_line(&self, along: f32) -> [f32; 2] {
        [self.line[0] + self.side[0] * along, self.line[1] + self.side[1] * along]
    }
}

/// The ids of the gallery's pieces in the racetrack world (far above any the user gives, after the way in's).
const PIECE_IDS: u32 = 900_201;

/// The gallery's pieces added to the racetrack world as it is loaded to play (`level_editor::stored`) or shown in the
/// editor: the mod's racetrack or the user's own saved copy of it (report 396), so the gallery is there in either. They
/// are not the user's, so they are never saved. The ground under them is the world's own hills.
pub fn add_gallery(pack: u32, e: &mut le::Edits) {
    if pack != RACE_WORLD {
        return;
    }
    let hills: Vec<le::Hill> = e.pieces.values().filter_map(|p| if let Piece::Hill(h) = p { Some(*h) } else { None }).collect();
    let mut v = Vec::new();
    pieces(&mut v, &hills, &Track::new());
    for (k, p) in v.into_iter().enumerate() {
        e.pieces.entry(PIECE_IDS + k as u32).or_insert(p);
    }
}

/// The gallery's pieces: the path in, the white line Roberta stands on and the sign beside it.
fn pieces(pieces: &mut Vec<Piece>, hills: &[le::Hill], track: &Track) {
    let f = Frame::new(track);
    let y = |p: [f32; 2]| race::ground(hills, p[0], p[1]);
    let points = f.path.iter().map(|p| [p[0], y(*p), p[1]]).collect();
    pieces.push(Piece::Path(le::Path { place: Place::default(), points, look: 0, width: 3.6, closed: false }));
    // The line: a white strip across, a step in front of where she stands.
    let m = [f.mark[0] + f.out[0] * 0.6, f.mark[1] + f.out[1] * 0.6];
    let ends = [-1.0f32, 1.0].map(|s| [m[0] + f.side[0] * s * MARK_WIDTH / 2.0, y(m), m[1] + f.side[1] * s * MARK_WIDTH / 2.0]);
    pieces.push(Piece::Path(le::Path { place: Place::default(), points: ends.to_vec(), look: FINISH_LOOK, width: 0.5, closed: false }));
    // The sign: beside the path's end, facing the way in.
    let s = [f.mark[0] - f.side[0] * 4.5 - f.out[0] * 2.5, f.mark[1] - f.side[1] * 4.5 - f.out[1] * 2.5];
    pieces.push(Piece::Sign(le::Sign {
        place: Place { at: [s[0], y(s), s[1]], turn: [race::yaw_of(-f.out[0], -f.out[1]), 0.0, 0.0], size: [1.0; 3] },
        text: "The Crokabek Shoot. Stand on the white line and press Square. Aim with a stick or the mouse, shoot with Circle: three shots a flight. Hit enough of each ten to go on!".into(),
        on: None,
        reach: 3.0,
    }));
}

/// The gallery's state on `Play`.
#[derive(Clone, Default)]
pub struct GalleryState {
    /// The game under way.
    pub game: Option<Gallery>,
    /// The flight's birds' character ids, beside `game.birds`.
    birds: Vec<Option<u64>>,
    /// The two birds' records as loaded (Crokabek, Swamp Crokabek), and whether each was asked for.
    #[allow(clippy::type_complexity)]
    kinds: [Option<(neopets_data::region::Placement, ModelData, HeroAnim, Option<neopets_data::monster::Row>, Option<neopets_data::monster::Tuning>)>; 2],
    asked: [bool; 2],
    /// The sight on the birds' line: along and height.
    pub sight: [f32; 2],
    /// Tor handed over to Roberta for the game; her magic before it (given back after).
    swapped: bool,
    magic: i32,
    /// The best score this run.
    pub best: u32,
}

impl Play {
    /// Whether a game is under way here.
    pub fn gallery_on(&self) -> bool {
        self.world.pack == RACE_WORLD && self.gallery.game.is_some()
    }

    /// The flight's birds' character ids.
    pub(super) fn gallery_ids(&self) -> Vec<u64> {
        if !self.gallery_on() {
            return Vec::new();
        }
        self.gallery.birds.iter().flatten().copied().collect()
    }

    /// Each tick (after the race): the birds' records asked for in the racetrack world, the game's step, the birds
    /// placed, and Roberta held on her line facing the sight. Elsewhere the game is put away.
    pub(super) fn gallery_step(&mut self) {
        if self.world.pack != RACE_WORLD {
            if self.gallery.game.is_some() {
                self.gallery_end(false);
            }
            if self.gallery.asked.iter().any(|&a| a) || self.gallery.kinds.iter().any(Option::is_some) {
                let best = self.gallery.best;
                self.gallery = GalleryState { best, ..Default::default() };
            }
            return;
        }
        for (k, (region, _)) in [CROKABEK, SWAMP].into_iter().enumerate() {
            if !self.gallery.asked[k] {
                self.gallery.asked[k] = true;
                self.region_wanted.push((RACE_WORLD, SLOTS[k], region));
            }
        }
        let Some(mut game) = self.gallery.game.take() else { return };
        for e in game.step(&mut self.rng) {
            match e {
                Event::Round(r) => {
                    self.quest_banner = Some((format!("Round {r}\nHit {} of {}", g::need(r), g::ROUND_BIRDS), g::READY_TICKS as u64));
                    self.cue(ROUND_CUE);
                }
                Event::Flight(_) => {
                    self.gallery_clear_birds();
                    self.gallery.birds = game.birds.iter().map(|b| self.gallery_spawn(b.kind)).collect();
                }
                Event::Away(_) => {}
                Event::End { hits, need, perfect } => {
                    let text = match (hits >= need, perfect) {
                        (true, true) => format!("Perfect! {hits} of {}\n+{} points", g::ROUND_BIRDS, g::PERFECT),
                        (true, false) => format!("Round clear! {hits} of {}", g::ROUND_BIRDS),
                        (false, _) => format!("{hits} of {}: you needed {need}", g::ROUND_BIRDS),
                    };
                    self.quest_banner = Some((text, g::END_TICKS as u64));
                    self.cue(if hits >= need { ROUND_CUE } else { BACK_CUE });
                }
                Event::Over => {}
            }
        }
        let over = game.phase == Phase::Over;
        self.gallery.game = Some(game);
        self.gallery_place_birds();
        if over {
            self.gallery_end(true);
            return;
        }
        self.gallery_hold_roberta();
        if crate::envs::var_os("NEOPETS_TRACE_GALLERY").is_some() && self.ticks % 60 == 0 {
            if let Some(g) = self.gallery.game.as_ref() {
                let birds: Vec<String> = g.birds.iter().map(|b| format!("{} {:?} at {:.1} height {:.1} speed {:.1}", b.kind.name(), b.fate, b.along, b.height, b.speed)).collect();
                println!("GALLERY tick {}: round {} {:?}, score {}, shots {}, marks {:?}, sight {:.1?}, birds [{}]", self.ticks, g.round, g.phase, g.score, g.shots, g.marks, self.gallery.sight, birds.join("; "));
            }
        }
    }

    /// The ground's height at the birds' line's middle (the line's level).
    fn gallery_level(&self, f: &Frame) -> f32 {
        self.ground_in(RACE_WORLD, f.line[0], f.line[1], 60.0).unwrap_or(0.0)
    }

    /// A bird of `kind` brought in from its loaded record, held (its own routine doesn't run; the game moves it), out
    /// of sight until placed.
    fn gallery_spawn(&mut self, kind: Kind) -> Option<u64> {
        let k = match kind {
            Kind::Crokabek => 0,
            Kind::Swamp => 1,
        };
        let (mut pl, model, anim, row, tuning) = self.gallery.kinds[k].clone()?;
        let f = Frame::new(&Track::new());
        let p = f.on_line(HALF + 10.0);
        pl.position = [p[0], self.gallery_level(&f) + HEIGHTS.1, p[1]];
        pl.facing = [f.side[0], 0.0, f.side[1]];
        pl.summon = false;
        pl.ai_code = 0;
        pl.emerge_distance = 0.0;
        pl.words = [u32::MAX, 0, 0, 0, 0, 0, 0, 0];
        pl.alarm = 0xFF;
        pl.drop = -1;
        // Not a foe here: no lock, no fight music, no co-op scaling.
        let row = row.map(|mut r| {
            r.hostile = false;
            r
        });
        let id = self.bind_character(RACE_WORLD, SLOTS[k], u32::MAX, pl, (model, anim, row, tuning), None);
        if let Some(c) = self.characters.iter_mut().find(|c| c.id == id) {
            c.held = true;
            c.ctl_free = false;
            c.script_walk = None;
            c.anim.play(FLY);
        }
        Some(id)
    }

    fn gallery_clear_birds(&mut self) {
        let ids: Vec<u64> = self.gallery.birds.drain(..).flatten().collect();
        if !ids.is_empty() {
            self.characters.retain(|c| !ids.contains(&c.id));
        }
    }

    /// The birds at their places on the line: flying along it facing their way, or knocked down and falling; one that
    /// has met the ground, or is gone, is taken away.
    fn gallery_place_birds(&mut self) {
        let Some(game) = self.gallery.game.as_ref() else { return };
        if game.birds.is_empty() {
            self.gallery_clear_birds();
            return;
        }
        let f = Frame::new(&Track::new());
        let level = self.gallery_level(&f);
        let mut landed = Vec::new();
        let mut gone = Vec::new();
        for (k, b) in game.birds.clone().iter().enumerate() {
            let Some(id) = self.gallery.birds.get(k).copied().flatten() else { continue };
            if b.fate == Fate::Gone {
                gone.push(id);
                continue;
            }
            let p = f.on_line(b.along);
            let y = level + b.height - b.drop();
            let floor = self.ground_in(RACE_WORLD, p[0], p[1], 60.0).unwrap_or(level);
            if matches!(b.fate, Fate::Hit(_)) && y <= floor + 0.2 {
                landed.push(k);
                gone.push(id);
                continue;
            }
            let Some(c) = self.characters.iter_mut().find(|c| c.id == id) else { continue };
            let pos = [p[0], y, p[1]];
            let fwd = [f.side[0] * b.dir, 0.0, f.side[1] * b.dir];
            c.position = pos;
            c.facing = fwd;
            if let Some(wk) = c.walker.as_mut() {
                wk.place(pos);
                wk.facing = fwd;
            }
            let (clip, rate) = match b.fate {
                Fate::Hit(_) => (KNOCKED, 1.0),
                _ => (FLY, (0.8 + b.speed / 20.0).clamp(0.8, 2.2)),
            };
            if c.anim.clip_state().action != clip {
                c.anim.play(clip);
            }
            c.anim.set_rate(rate);
        }
        if let Some(game) = self.gallery.game.as_mut() {
            for k in landed {
                game.landed(k);
            }
        }
        for id in gone {
            for slot in self.gallery.birds.iter_mut().filter(|s| **s == Some(id)) {
                *slot = None;
            }
            self.characters.retain(|c| c.id != id);
        }
    }

    /// The sight's point on the birds' line.
    pub(super) fn gallery_sight_point(&self) -> Option<[f32; 3]> {
        if !self.gallery_on() {
            return None;
        }
        let f = Frame::new(&Track::new());
        let p = f.on_line(self.gallery.sight[0]);
        Some([p[0], self.gallery_level(&f) + self.gallery.sight[1], p[1]])
    }

    /// Roberta on her line, standing, facing the sight (so her cast and her wand point at it).
    fn gallery_hold_roberta(&mut self) {
        let f = Frame::new(&Track::new());
        let y = self.ground_in(RACE_WORLD, f.mark[0], f.mark[1], 40.0).unwrap_or(0.0);
        self.player.loco.body.position = [f.mark[0], y, f.mark[1]];
        if let Some(t) = self.gallery_sight_point() {
            let d = [t[0] - f.mark[0], t[2] - f.mark[1]];
            let l = d[0].hypot(d[1]).max(1e-4);
            self.player.loco.facing = [d[0] / l, 0.0, d[1] / l];
        }
        self.player.lock = None;
    }

    /// The camera while a game is under way: behind Roberta's line, looking out over the birds' line at the cliff
    /// (`camera`).
    pub(super) fn gallery_camera(&self) -> Option<([f32; 3], [f32; 3], [f32; 3], f32)> {
        if !self.gallery_on() {
            return None;
        }
        let f = Frame::new(&Track::new());
        let ground = self.ground_in(RACE_WORLD, f.mark[0], f.mark[1], 40.0).unwrap_or(0.0);
        let e = [f.mark[0] - f.out[0] * CAMERA_BACK - f.side[0] * CAMERA_LEFT, ground + CAMERA_UP, f.mark[1] - f.out[1] * CAMERA_BACK - f.side[1] * CAMERA_LEFT];
        let t = [f.line[0], self.gallery_level(&f) + CAMERA_LOOK, f.line[1]];
        Some((e, [t[0] - e[0], t[1] - e[1], t[2] - e[2]], [0.0, 1.0, 0.0], self.follow_focal))
    }

    /// The sight drawn as the game's aim marker (`aim_marker`): 10 units out from the eye along the line to the
    /// sight's point, facing the eye.
    pub(super) fn gallery_marker(&self) -> Option<([f32; 3], [f32; 3], f32, f32, [f32; 4])> {
        let (e, _, _, _) = self.gallery_camera()?;
        let t = self.gallery_sight_point()?;
        let d = unit([t[0] - e[0], t[1] - e[1], t[2] - e[2]]);
        Some((add(e, scale(d, neopets_sim::aimview::DISTANCE)), d, 0.0, neopets_sim::aimview::SCALE, SIGHT_RGBA))
    }

    /// The chooser's test: on the line's middle, with no race under way and the birds loaded, "Play the Crokabek
    /// Shoot" claims Square, which starts a game. Returns whether it claimed.
    pub(super) fn gallery_offer_step(&mut self) -> bool {
        if self.world.pack != RACE_WORLD || self.gallery.game.is_some() || self.race_busy() || self.gallery.kinds.iter().any(Option::is_none) {
            return false;
        }
        let f = Frame::new(&Track::new());
        let h = self.player.loco.position();
        let gap = (h[0] - f.mark[0]).hypot(h[2] - f.mark[1]);
        if crate::envs::var_os("NEOPETS_TRACE_GALLERY").is_some() && self.ticks % 60 == 0 && gap < 10.0 {
            println!("GALLERY tick {}: the hero at {:.1?}, {gap:.1} from the line's middle at {:.1?}; Square {}", self.ticks, h, f.mark, self.square_now);
        }
        if gap > MARK_REACH {
            return false;
        }
        self.buyable = None;
        if self.square_now {
            self.buy_caption = None;
            self.gallery_start();
        } else {
            self.buy_caption = Some(b"Play the Crokabek Shoot".to_vec());
        }
        true
    }

    /// A game starts: Roberta to the fore (Tor hands over to her where the story lets the heroes switch: SPEC-0053's
    /// swap mode, refused while she isn't with him or is down), with her wand (her attack needs it: SPEC-0033 Behavior
    /// 1A), the sight at the line's middle, round 1.
    fn gallery_start(&mut self) {
        if self.hero_index != 1 {
            let can = self.parked.as_ref().is_some_and(|p| p.hp > 0 && !p.down) && self.swap.is_none() && neopets_sim::swap::allowed(self.swap_mode, self.hero_index);
            if !can {
                self.gallery_refused("Roberta must be with you to play");
                self.cue(BACK_CUE);
                return;
            }
        }
        if self.equipment.entries[0][1].is_none() {
            self.gallery_refused("Roberta needs her wand to play");
            self.cue(BACK_CUE);
            return;
        }
        if self.hero_index != 1 {
            self.exchange_heroes();
            self.gallery.swapped = true;
        }
        self.gallery.magic = self.player.hero_mp;
        self.gallery.sight = [0.0, CAMERA_LOOK];
        self.gallery.game = Some(Gallery::new(HALF, HEIGHTS));
        self.player.r_attack = None;
        self.cue(ROUND_CUE);
    }

    /// The game ends (Triangle, the end of the last round, or leaving): the birds go, her magic is given back, Tor
    /// comes back if he handed over and the story's swap mode lets him (mode 1 lets the heroes switch only to Roberta,
    /// so she stays), and the score is paid (`paid`).
    fn gallery_end(&mut self, paid: bool) {
        let Some(game) = self.gallery.game.take() else { return };
        self.gallery_clear_birds();
        self.player.hero_mp = self.gallery.magic.min(self.player.hero_mp_max);
        if std::mem::take(&mut self.gallery.swapped) && self.hero_index == 1 && neopets_sim::swap::allowed(self.swap_mode, 1) {
            self.player.r_attack = None;
            self.exchange_heroes();
        }
        let best = game.score > self.gallery.best;
        self.gallery.best = self.gallery.best.max(game.score);
        let np = g::prize(game.score);
        if paid {
            let mut text = format!("Game over: round {}, {} points", game.round, game.score);
            if np > 0 {
                text += &format!("\n{np} NP!");
                self.party_add(COIN, np);
            }
            if best && game.score > 0 {
                text += "  Best yet!";
            }
            self.quest_banner = Some((text, 300));
        }
        if crate::envs::var_os("NEOPETS_TRACE_GALLERY").is_some() {
            println!("GALLERY tick {}: game over in round {}, {} points, {} NP paid (now {} NP), hero {} back", self.ticks, game.round, game.score, if paid { np } else { 0 }, self.state.neopoints, self.hero_index);
        }
    }

    /// A start refused: its reason on the screen (and in the trace).
    fn gallery_refused(&mut self, why: &str) {
        self.quest_banner = Some((why.into(), 180));
        if crate::envs::var_os("NEOPETS_TRACE_GALLERY").is_some() {
            println!("GALLERY tick {}: refused: {why} (swap mode {})", self.ticks, self.swap_mode);
        }
    }

    /// Roberta's bolt has left her wand during a game (play.rs `roberta_launch`): one shot of the flight's three spent.
    pub(super) fn gallery_fired(&mut self) {
        if self.gallery_on() {
            if let Some(g) = self.gallery.game.as_mut() {
                g.fire();
            }
        }
    }

    /// The hero's input while a game is under way: the sticks and the mouse move the sight, Circle (or R2) casts one
    /// quick shot at it when a shot is left and she isn't casting (the shot is spent when her bolt leaves the wand),
    /// Triangle stops; nothing else moves her.
    pub(super) fn gallery_input(&mut self, input: &mut HeroInput, pad: neopets_sim::camera::CameraPad) {
        if !self.gallery_on() {
            return;
        }
        let panel = std::mem::take(&mut self.panel_latch);
        (self.l1_latch, self.r1_latch, self.switch_latch) = (false, false, false);
        if panel.triangle {
            self.gallery_end(true);
            *input = HeroInput::default();
            return;
        }
        // The right stick's push (0 to 1 each way past its dead zone), right and up as + (the left stick's `side` is +
        // to the left, main.rs's `-move_x`). The sight's + across is to the right on screen (`Frame::side`). The
        // camera's inversion options (SPEC-0035 Behavior 3, on at this build's start) complement the right stick's bytes
        // and the mouse turn for the camera; the sight isn't the camera, so it takes them as pushed.
        let inv = self.options.invert;
        let (rx, ry) = (if inv.0 { 255 - pad.right_x } else { pad.right_x }, if inv.1 { 255 - pad.right_y } else { pad.right_y });
        let mouse = [if inv.0 { -pad.mouse[0] } else { pad.mouse[0] }, if inv.1 { -pad.mouse[1] } else { pad.mouse[1] }];
        let stick = |b: u8| neopets_sim::camera::converter_a(b) / 87.5;
        let across = (stick(rx) - input.side).clamp(-1.0, 1.0);
        let up = (input.forward - stick(ry)).clamp(-1.0, 1.0);
        // The mouse turns as the right stick pushes (positive yaw is left, positive elevation up): its angle over the
        // line's distance.
        let reach = CAMERA_BACK + LINE_OUT - MARK_OUT;
        let s = &mut self.gallery.sight;
        s[0] = (s[0] + across * SIGHT_SPEED[0] / g::TICKS - mouse[0] * reach).clamp(-SIGHT_HALF, SIGHT_HALF);
        s[1] = (s[1] + up * SIGHT_SPEED[1] / g::TICKS + mouse[1] * reach).clamp(SIGHT_HEIGHTS.0, SIGHT_HEIGHTS.1);
        let mut press = input.attack;
        // NEOPETS_GALLERY_AIM=S (diagnostic): the sight goes onto the first flying bird in sight, S seconds ahead of
        // it, and shoots when Roberta is free; NEOPETS_GALLERY_AIM=miss aims a little above every bird.
        if let Ok(v) = crate::envs::var("NEOPETS_GALLERY_AIM") {
            let (lead, lift) = match v.trim().parse::<f32>() {
                Ok(t) => (t, 0.0),
                Err(_) => (0.5, 6.0),
            };
            let target = self.gallery.game.as_ref().and_then(|g| g.birds.iter().find(|b| b.fate == Fate::Flying && (b.along + b.dir * b.speed * lead).abs() < SIGHT_HALF - 2.0).copied());
            if let Some(b) = target {
                self.gallery.sight = [b.along + b.dir * b.speed * lead, (b.height + lift).min(SIGHT_HEIGHTS.1)];
                press = self.player.r_attack.is_none();
            }
        }
        let fire = press && self.player.r_attack.is_none() && self.gallery.game.as_ref().is_some_and(|g| g.can_fire());
        if press && !fire && self.gallery.game.as_ref().is_some_and(|g| g.phase == Phase::Flight && g.shots == 0) {
            self.cue(BACK_CUE);
        }
        // Her magic never runs out mid-game (a quick shot needs 1); it is given back after.
        self.player.hero_mp = self.player.hero_mp.max(1);
        *input = HeroInput { attack: fire, ..Default::default() };
    }

    /// A shot's step from `from` to `to`: the first flying bird whose body its sphere meets is knocked down (the shot
    /// ends). Returns whether one was.
    pub(super) fn gallery_shot(&mut self, from: [f32; 3], to: [f32; 3], radius: f32) -> bool {
        if !self.gallery_on() {
            return false;
        }
        let Some(game) = self.gallery.game.as_ref() else { return false };
        let flying: Vec<(usize, u64)> = game.birds.iter().enumerate().filter(|(_, b)| b.fate == Fate::Flying).filter_map(|(k, _)| self.gallery.birds.get(k).copied().flatten().map(|id| (k, id))).collect();
        let r = radius + SLACK;
        for (k, id) in flying {
            let Some(c) = self.characters.iter().find(|c| c.id == id) else { continue };
            let place = placement(c.position, c.facing);
            let frames = c.anim.bone_frames();
            let meets = |p: [f32; 3]| {
                c.anim.bones().hurt.iter().zip(&frames).any(|(&(base, length, rad), fr)| {
                    if length <= 0.0 {
                        return false;
                    }
                    let w = place.mul(fr);
                    let p0 = w.apply(base);
                    let axis = unit(w.cols[1]);
                    let v = sub_v(p, p0);
                    let t = (v[0] * axis[0] + v[1] * axis[1] + v[2] * axis[2]).clamp(length.min(0.0), length.max(0.0));
                    let q = add(p0, scale(axis, t));
                    let d = sub_v(p, q);
                    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= rad + r
                })
            };
            // Along the step, so a quick bolt can't pass through.
            let hit = (0..=6).any(|i| {
                let t = i as f32 / 6.0;
                meets([from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t, from[2] + (to[2] - from[2]) * t])
            });
            if !hit {
                continue;
            }
            let at = c.position;
            let points = self.gallery.game.as_mut().map_or(0, |g| g.hit(k));
            self.sound.play(neopets_sim::sound::WEAPON, HIT_CUE, neopets_sim::sound::Play { emitter: Some(at), ..Default::default() });
            if crate::envs::var_os("NEOPETS_TRACE_GALLERY").is_some() {
                println!("GALLERY tick {}: bird {k} hit at {:.1?} for {points}", self.ticks, at);
            }
            return true;
        }
        false
    }

    /// The birds' records arrive: the Crokabek's (slot 0) or the Swamp Crokabek's (slot 1), kept to copy for each bird.
    #[allow(clippy::type_complexity)]
    pub(super) fn gallery_loaded(&mut self, slot: u8, loaded: Vec<(neopets_data::region::Placement, ModelData, HeroAnim, Option<neopets_data::monster::Row>, Option<neopets_data::monster::Tuning>)>) {
        let Some(k) = SLOTS.iter().position(|&s| s == slot) else { return };
        let (region, ordinal) = [CROKABEK, SWAMP][k];
        let want = [61u16, 63][k];
        let found = loaded.into_iter().find(|l| l.0.ordinal == ordinal && l.0.monster_type == want);
        match found {
            Some(l) => {
                bevy::log::info!("crokabek shoot: {} from region {region}, record {ordinal}", l.0.name);
                self.gallery.kinds[k] = Some(l);
            }
            None => bevy::log::warn!("crokabek shoot: no monster type {want} at record {ordinal} of region {region}"),
        }
    }

    /// The gallery's lines at the top right while a game is under way: the round, the score, the shots, the round's
    /// birds so far and the controls.
    pub fn gallery_lines(&self) -> Vec<String> {
        let Some(g) = self.gallery.game.as_ref().filter(|_| self.world.pack == RACE_WORLD) else { return Vec::new() };
        let shots: Vec<&str> = (0..g::SHOTS).map(|k| if k < g.shots { "*" } else { "-" }).collect();
        let marks: String = (0..g::ROUND_BIRDS).map(|k| match g.marks.get(k) {
            Some(true) => 'X',
            Some(false) if g.birds.iter().any(|b| b.mark == k && b.fate != Fate::Gone) => '>',
            Some(false) => '-',
            None => 'o',
        }).collect();
        vec![
            format!("Crokabek Shoot   Round {}", g.round),
            format!("Score {}   Best {}", g.score, self.gallery.best.max(g.score)),
            format!("Shots {}", shots.join(" ")),
            format!("Birds {marks}   Need {}", g::need(g.round)),
            "Aim: stick or mouse".into(),
            "Circle: shoot".into(),
            "Triangle: stop".into(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gallery_stands_off_the_track_against_the_cliff() {
        let track = Track::new();
        let f = Frame::new(&track);
        // Roberta's line is out past the fence and the open land, the birds' line short of the land's edge (80 out).
        let [a, b] = f.local(f.mark[0], f.mark[1]);
        assert!(a.abs() < 1e-3 && (b - MARK_OUT).abs() < 1e-3);
        assert!(LINE_OUT < 80.0 - 4.0 && MARK_OUT > FENCE_OUT + 30.0);
        // The clearing takes in her line, the camera and the birds' line, and the path reaches her line from the
        // bookie's side.
        assert!(f.cleared(f.mark[0], f.mark[1], 0.0, false));
        let cam = [f.mark[0] - f.out[0] * CAMERA_BACK, f.mark[1] - f.out[1] * CAMERA_BACK];
        assert!(f.cleared(cam[0], cam[1], 0.0, false));
        let l = f.on_line(SIGHT_HALF);
        assert!(f.cleared(l[0], l[1], 0.0, true));
        assert!(!f.cleared(l[0], l[1], 0.0, false), "the boulders at the cliff's foot stay");
        let first = f.path[0];
        assert!(f.path_gap(first[0], first[1]) < 1e-3 && f.cleared(first[0], first[1], 0.0, false));
        // The way out is on the other side of the line.
        let door = track.beside(24.0, FENCE_OUT + 16.0);
        assert!(!f.cleared(door[0], door[1], 10.0, true));
    }

    #[test]
    fn the_birds_line_runs_straight_across() {
        let f = Frame::new(&Track::new());
        let (a, b) = (f.on_line(-HALF), f.on_line(HALF));
        // Square to the outward line, and level with it: every point of it is LINE_OUT out in the frame.
        for p in [a, b, f.on_line(0.0)] {
            assert!((f.local(p[0], p[1])[1] - LINE_OUT).abs() < 1e-3);
        }
        assert!(((b[0] - a[0]).hypot(b[1] - a[1]) - 2.0 * HALF).abs() < 1e-3);
        assert!(SIGHT_HALF < HALF);
    }

    #[test]
    fn the_racetrack_world_has_the_gallerys_pieces() {
        let mut e = race::world_edits();
        assert!(!e.pieces.values().any(|p| matches!(p, Piece::Sign(_))));
        add_gallery(RACE_WORLD, &mut e);
        let n = e.pieces.len();
        add_gallery(RACE_WORLD, &mut e);
        assert_eq!(e.pieces.len(), n, "added once");
        let mut other = le::Edits::default();
        add_gallery(race::MERIDELL, &mut other);
        assert!(other.pieces.is_empty());
        let signs: Vec<&le::Sign> = e.pieces.values().filter_map(|p| if let Piece::Sign(s) = p { Some(s) } else { None }).collect();
        assert_eq!(signs.len(), 1);
        assert!(signs[0].text.starts_with("The Crokabek Shoot") && signs[0].text.len() <= le::SIGN_TEXT_MOST);
    }
}
