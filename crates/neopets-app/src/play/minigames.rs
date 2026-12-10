//! The level editor's minigames (docs/EDITOR-ROADMAP.md part 39): the `wheel`, `trial`, `find`, `targets` and
//! `delivery` pieces (`le::Game`). The prize wheel plays one of the game's three copies by the game's own steps
//! (SPEC-0059 section 2, `neopets_sim::wheel`); the time trial runs the game's HUD clock as the 758 trial does
//! (SPEC-0059 section 5, SPEC-0023 section 31); the find game, the targets and the delivery are this build's own,
//! after SPEC-0059 sections 6 and 7. Each ends won or lost, which the level's `won` and `lost` events wait for. The
//! `shrine` (part 54) is the Petpet shrine's Mortog yard, run as module 1363's thread runs it (SPEC-0041).
use super::*;
use neopets_sim::level_edit::{self as le, ClockDo, GameKind, Happening};
use neopets_sim::wheel::{self, Step};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// A game's state this visit (a delivery's is the saved game's, `Progress::games`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameRun {
    /// Under way.
    pub on: bool,
    /// Started this visit (a find or targets game starts by walking in once a visit; an action starts it again).
    pub played: bool,
    /// Its score now (`le::GameKind` says what each counts).
    pub score: i32,
    /// The things found, or the targets down.
    pub found: BTreeSet<u32>,
    /// The blows each target has taken.
    pub blows: BTreeMap<u32, u32>,
    /// The hero stood in its area (the trial's start gate) last tick.
    pub inside: bool,
    /// A trial's hero has left its start gate since it started.
    pub left: bool,
    /// A shrine's Mortogs holding at the last look, the rises of that count and the shakes given (module 1363's
    /// thread M: its last count, rise counter and shake count).
    pub last: i32,
    pub rises: u32,
    pub shakes: i32,
}

/// What a user's wheel game waits for before its next step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WheelWait {
    None,
    /// A line's box, until it closes.
    Box,
    /// A prompt's answer (go-on prompt or the start prompt).
    Ask(bool),
    Ticks(u32),
    /// The light show's tick (0 to 70).
    Lights(u32),
    Spin(wheel::Spin),
}

/// A user's wheel game under way: its world, piece, copy and the steps left.
#[derive(Clone, Debug)]
pub struct WheelPlay {
    pub pack: u32,
    pub id: u32,
    pub copy_pack: u32,
    pub copy: wheel::Copy,
    pub steps: VecDeque<Step>,
    pub wait: WheelWait,
    /// Ticks spent waiting for the copy's world's lines to be read.
    pub line_wait: u32,
}

/// The HUD clock's colour while a count-down shows under 10 seconds and floor(2t) is even (SPEC-0059 section 6's
/// low-time blink).
const BLINK: [u8; 4] = [220, 40, 40, 128];

/// Whether `p` is in a box standing on `place` (its bottom's middle at `at`), turned as the place.
fn in_box(place: &le::Place, p: [f32; 3]) -> bool {
    let l = place.local(p);
    let [w, h, d] = place.size;
    l[0].abs() <= w * 0.5 && (-le::EVENT_FLOOR_SLACK..=h).contains(&l[1]) && l[2].abs() <= d * 0.5
}

impl Play {
    /// The world of the save's memory and the state of a delivery (0 not started, 1 under way, 2 done).
    fn delivery_state(&self, id: u32) -> i32 {
        self.progress.games.get(&(self.memory_pack(self.world.pack), id)).copied().unwrap_or(0)
    }

    /// A game's score now (the `score` test).
    pub(super) fn game_score(&self, id: u32) -> i32 {
        match self.world.user_games.get(&id).map(|g| &g.kind) {
            Some(GameKind::Delivery { .. }) => self.delivery_state(id),
            Some(_) => self.world.game_runs.get(&id).map_or(0, |r| r.score),
            None => 0,
        }
    }

    /// The HUD clock's whole seconds (the `clock` test and `{clock}`).
    pub(super) fn clock_seconds(&self) -> i32 {
        self.state.timer.value.floor().clamp(i32::MIN as f32, i32::MAX as f32) as i32
    }

    /// A `clock` action (SPEC-0023 section 31's Activate, Stop, Start and Deactivate): the clock becomes the level's.
    pub(super) fn clock_do(&mut self, d: ClockDo) {
        let t = &mut self.state.timer;
        match d {
            ClockDo::Up(limit) => t.activate(0.0, limit.map_or(-1.0, |l| l as f32), true),
            ClockDo::Down(s) => t.activate(s as f32, 0.0, false),
            ClockDo::Stop => t.running = false,
            ClockDo::Go => t.running = true,
            ClockDo::Off => t.deactivate(),
            // Part 50: SetTimerColor (its alpha the default's 128); a set colour ends a count-down's blink.
            ClockDo::Colour([r, g, b]) => {
                t.colour = [r, g, b, 128];
                self.clock_blink = false;
                return;
            }
        }
        if !matches!(d, ClockDo::Stop | ClockDo::Go) {
            self.clock_owner = Some((self.world.pack, None));
            self.clock_blink = matches!(d, ClockDo::Down(_));
        }
    }

    /// The clock taken by game `id`: counting up from 0 to `limit`, or down from `limit` to 0 (blinking under 10 s).
    fn game_clock(&mut self, id: u32, limit: u32, down: bool) {
        if down {
            self.state.timer.activate(limit as f32, 0.0, false);
        } else {
            self.state.timer.activate(0.0, limit as f32, true);
        }
        self.clock_owner = Some((self.world.pack, Some(id)));
        self.clock_blink = down;
    }

    /// Whether game `id` holds the clock.
    fn owns_clock(&self, id: u32) -> bool {
        self.clock_owner == Some((self.world.pack, Some(id)))
    }

    /// The clock hidden if game `id` holds it.
    fn game_clock_off(&mut self, id: u32) {
        if self.owns_clock(id) {
            self.state.timer.deactivate();
            self.clock_owner = Some((self.world.pack, None));
        }
    }

    /// Whether game `id`'s clock has reached its end (a count-up at its limit, a count-down at 0).
    fn clock_out(&self, id: u32) -> bool {
        let t = &self.state.timer;
        self.owns_clock(id) && t.visible && if t.up { t.limit >= 0.0 && t.value >= t.limit } else { t.value <= 0.0 }
    }

    /// A game's end told to the level's events (and the trace).
    fn game_end(&mut self, id: u32, won: bool, score: i32, happened: &mut Vec<Happening>) {
        if let Some(r) = self.world.game_runs.get_mut(&id) {
            r.on = false;
            r.score = score;
        }
        happened.push(if won { Happening::Won(id) } else { Happening::Lost(id) });
        let kind = self.world.user_games.get(&id).map_or("game", |g| g.kind.word());
        if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      GAME {kind} {id} of {} {} with score {score} on tick {}", self.edit_pack(), if won { "won" } else { "lost" }, self.ticks);
        }
        self.test_note(format!("{kind} {id} {} (score {score})", if won { "won" } else { "lost" }));
    }

    /// A `game` action: the game started (`on`) or stopped.
    pub(super) fn game_do(&mut self, id: u32, on: bool) {
        let Some(g) = self.world.user_games.get(&id).cloned() else { return };
        if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      GAME {} {id} {} by an action on tick {}", g.kind.word(), if on { "started" } else { "stopped" }, self.ticks);
        }
        if !on {
            self.world.games_off.insert(id);
            match g.kind {
                GameKind::Delivery { .. } => {
                    let key = (self.memory_pack(self.world.pack), id);
                    self.progress.games.remove(&key);
                }
                GameKind::Wheel { .. } => {}
                _ => {
                    self.world.game_runs.entry(id).or_default().on = false;
                    self.game_clock_off(id);
                }
            }
            return;
        }
        self.world.games_off.remove(&id);
        match g.kind {
            GameKind::Wheel { .. } => {}
            GameKind::Delivery { item, count, .. } => self.delivery_give(id, item, count),
            _ => self.game_start(id),
        }
    }

    /// A trial, find or targets game started: the trial's clock, the things set out (each at its own random spot) or
    /// the targets put up, and the clock counting down if it has a limit.
    fn game_start(&mut self, id: u32) {
        let Some(g) = self.world.user_games.get(&id).cloned() else { return };
        let pack = self.world.pack;
        let run = GameRun { on: true, played: true, inside: self.world.game_runs.get(&id).is_some_and(|r| r.inside), ..Default::default() };
        let things = match &g.kind {
            GameKind::Trial { limit, down, .. } => {
                self.game_clock(id, *limit, *down);
                Vec::new()
            }
            GameKind::Find { things, spots, limit } => {
                let mut free: Vec<le::Place> = spots.iter().filter_map(|p| self.world.user_points.get(p).copied()).collect();
                for t in things {
                    if free.is_empty() {
                        break;
                    }
                    let k = self.rng.range(0, free.len() as i32 - 1).clamp(0, free.len() as i32 - 1) as usize;
                    let spot = free.remove(k);
                    if let Some(a) = self.world.added.get_mut(t) {
                        a.place.at = spot.at;
                        a.place.turn = spot.turn;
                    }
                }
                if let Some(l) = limit {
                    self.game_clock(id, *l, true);
                }
                things.clone()
            }
            GameKind::Targets { things, limit, .. } => {
                if let Some(l) = limit {
                    self.game_clock(id, *l, true);
                }
                things.clone()
            }
            // The world's Mortog zone, as InitMortogBehavior sets it (SPEC-0030 row 84: the centre, the squared radius,
            // the hold range, the zone count 0); the world has one, so another shrine under way stops.
            GameKind::Shrine { hold, .. } => {
                let (centre, l) = GameKind::shrine_zone(&g.place);
                self.mortog_zone = Some((pack, neopets_sim::mortog::Zone { centre, l, hold: *hold }, -1));
                self.state.mortogs_on_target = 0;
                for (o, r) in self.world.game_runs.iter_mut() {
                    if *o != id && self.world.user_games.get(o).is_some_and(|x| matches!(x.kind, GameKind::Shrine { .. })) {
                        r.on = false;
                    }
                }
                Vec::new()
            }
            _ => return,
        };
        // Shown, and one found or knocked down before brought back.
        for t in things {
            if let Some(a) = self.world.added.get_mut(&t) {
                a.hidden = false;
            }
            if matches!(self.added_here.get(&(pack, t)), Some(AddedState::Gone(..))) {
                self.added_here.remove(&(pack, t));
            }
        }
        self.world.game_runs.insert(id, run);
        if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      GAME {} {id} of {} started on tick {}", g.kind.word(), self.edit_pack(), self.ticks);
        }
    }

    /// A delivery started: its item given (with the coins' and items' own notices), under way in the saved game.
    fn delivery_give(&mut self, id: u32, item: u32, count: u32) {
        let key = (self.memory_pack(self.world.pack), id);
        self.progress.games.insert(key, 1);
        if let Ok(i) = u16::try_from(item) {
            self.party_add(i, count as i32);
        }
        if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      GAME delivery {id} gave {count} of item {item} on tick {}", self.ticks);
        }
    }

    /// The added characters the hero can talk to for the games: a find game's under way, a delivery's giver before it
    /// starts and its receiver while it is under way.
    pub(super) fn game_talkers(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for (&id, g) in &self.world.user_games {
            match &g.kind {
                GameKind::Find { things, .. } if self.world.game_runs.get(&id).is_some_and(|r| r.on) => out.extend(things.iter().copied()),
                GameKind::Delivery { from, to, .. } => match self.delivery_state(id) {
                    0 if !self.world.games_off.contains(&id) => out.extend(from.iter().copied()),
                    1 => out.push(*to),
                    _ => {}
                },
                _ => {}
            }
        }
        out
    }

    /// The targets of the targets games under way that the hero's blow meets (a 2 by 3 by 2 box standing on each), kept
    /// for this tick's games step; a melee attack meets each once.
    pub(super) fn target_segments(&mut self, segments: &[([f32; 3], [f32; 3])], melee: bool) {
        let mut met = Vec::new();
        for (&id, g) in &self.world.user_games {
            let GameKind::Targets { things, .. } = &g.kind else { continue };
            let Some(run) = self.world.game_runs.get(&id).filter(|r| r.on) else { continue };
            for &t in things {
                let Some(a) = self.world.added.get(&t).filter(|a| !a.hidden && !run.found.contains(&t)) else { continue };
                let b = le::Place { at: a.place.at, turn: a.place.turn, size: le::TARGET_BOX };
                let hit = segments.iter().any(|&(p, q)| {
                    (0..=8).any(|k| {
                        let s = k as f32 / 8.0;
                        in_box(&b, [p[0] + (q[0] - p[0]) * s, p[1] + (q[1] - p[1]) * s, p[2] + (q[2] - p[2]) * s])
                    })
                });
                if hit {
                    met.push(t);
                }
            }
        }
        for t in met {
            if !melee || self.world.blow_hits.insert(t) {
                self.world.target_hits.insert(t);
            }
        }
    }

    /// A wheel game under way given up (a play-test begun again, the level reset): nothing paid, its round words back
    /// to the start (G 0, r 0), the hero's control given back and its question box shut.
    pub(crate) fn wheel_quit(&mut self) {
        let Some(wp) = self.wheel_play.take() else { return };
        if let Some(w) = self.world.wheels.get_mut(&wp.id) {
            w.g = 0;
            w.r = 0;
        }
        self.world.user_lock = false;
        if !matches!(wp.wait, WheelWait::None | WheelWait::Ticks(_) | WheelWait::Lights(_) | WheelWait::Spin(_)) {
            self.dialogue_open = false;
            self.textbox.open = false;
        }
        if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      GAME wheel {} given up on tick {}", wp.id, self.ticks);
        }
    }

    /// The prize wheel's Square (SPEC-0059 section 2's trigger loop, square-button context 5): while the hero stands in
    /// a wheel's area, it claims Square before the doors; a press checks the fee (too poor: the too-poor line and
    /// nothing else), then takes his control and runs the round step. While a game runs it keeps Square.
    pub(super) fn game_square_step(&mut self) -> bool {
        if self.wheel_play.is_some() {
            return true;
        }
        let feet = self.player.loco.position();
        let Some((id, copy_pack)) = self.world.user_games.iter().find_map(|(&id, g)| match g.kind {
            GameKind::Wheel { copy, .. } if !self.world.games_off.contains(&id) && g.contains(feet) => Some((id, copy)),
            _ => None,
        }) else {
            return false;
        };
        self.door_prompt = Some(5);
        if !self.square_now {
            return true;
        }
        self.square_now = false;
        let copy = wheel::copy_of(copy_pack);
        let mut w = self.wheel_now(id);
        let steps: VecDeque<Step> = if self.state.neopoints < copy.fee {
            VecDeque::from([Step::Say(copy.too_poor)])
        } else {
            self.world.user_lock = true;
            wheel::round(&copy, &mut w).into()
        };
        self.world.wheels.insert(id, w);
        if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      GAME wheel {id} (copy {copy_pack}) pressed with {} NP on tick {}", self.state.neopoints, self.ticks);
        }
        self.wheel_play = Some(WheelPlay { pack: self.world.pack, id, copy_pack, copy, steps, wait: WheelWait::None, line_wait: 0 });
        true
    }

    /// Wheel `id`'s words: a new pattern the first time it is wanted this visit (the module's Init draws one).
    fn wheel_now(&mut self, id: u32) -> wheel::Wheel {
        if let Some(w) = self.world.wheels.get(&id) {
            return *w;
        }
        let mut w = wheel::Wheel::default();
        let rng = &mut self.rng;
        w.new_pattern(&mut || rng.range(0, 7));
        self.world.wheels.insert(id, w);
        w
    }

    /// Line `n` of world `pack` (the wheel copy's): Some(None) for one it doesn't have; None while that world's lines
    /// are not read yet.
    fn game_line(&self, pack: u32, n: u16) -> Option<Option<neopets_data::dialogue::Line>> {
        if pack == self.world.pack {
            return Some(self.world.lines.line(n as usize));
        }
        self.line_sources.get(&pack).map(|t| t.as_ref().and_then(|t| t.line(n as usize)))
    }

    /// The user's wheel game under way, a step at a time (SPEC-0059 section 2): its prompts and lines, the fee, the
    /// light show, the patterns, the spins with their stop prompt (context 4), the results and the pay-outs. Its end
    /// gives the hero his control back and tells the level's events.
    fn wheel_step(&mut self, happened: &mut Vec<Happening>) {
        let Some(mut wp) = self.wheel_play.take() else { return };
        if wp.pack != self.world.pack {
            return;
        }
        let mut w = self.wheel_now(wp.id);
        let trace = std::env::var_os("NEOPETS_TRACE_EVENTS").is_some();
        loop {
            match &mut wp.wait {
                WheelWait::None => {}
                WheelWait::Box => {
                    if self.dialogue_open {
                        break;
                    }
                }
                WheelWait::Ask(go_on) => {
                    if self.dialogue_open {
                        break;
                    }
                    let yes = self.textbox.result == 1;
                    if trace {
                        println!("      GAME wheel {} answered {} on tick {}", wp.id, if yes { "yes" } else { "no" }, self.ticks);
                    }
                    for s in wheel::answer(&wp.copy, &mut w, *go_on, yes).into_iter().rev() {
                        wp.steps.push_front(s);
                    }
                }
                WheelWait::Ticks(n) => {
                    if *n > 0 {
                        *n -= 1;
                        break;
                    }
                }
                WheelWait::Lights(t) => {
                    if *t < 70 {
                        w.light_show(*t);
                        *t += 1;
                        break;
                    }
                }
                WheelWait::Spin(s) => {
                    if !s.stopped {
                        if s.tick(&mut w, self.button_square) {
                            self.door_prompt = Some(4);
                        }
                        break;
                    }
                }
            }
            wp.wait = WheelWait::None;
            let Some(step) = wp.steps.pop_front() else {
                // Ended with no end step (a too-poor line): nothing more.
                self.world.wheels.insert(wp.id, w);
                return;
            };
            match step {
                Step::Ask { line, go_on } => match self.game_line(wp.copy_pack, line) {
                    None if wp.line_wait < 300 => {
                        wp.line_wait += 1;
                        wp.steps.push_front(step);
                        break;
                    }
                    found => {
                        wp.line_wait = 0;
                        self.talk_partner = None;
                        self.talk_with = None;
                        self.message = None;
                        match found.flatten() {
                            Some(l) => {
                                self.open_line_record(&l);
                                self.textbox.open_choice(&l.raw);
                            }
                            // A line the copy's world doesn't have answers no (SPEC-0030 row 100).
                            None => self.textbox.result = -1,
                        }
                        wp.wait = WheelWait::Ask(go_on);
                    }
                },
                Step::Say(line) => match self.game_line(wp.copy_pack, line) {
                    None if wp.line_wait < 300 => {
                        wp.line_wait += 1;
                        wp.steps.push_front(step);
                        break;
                    }
                    found => {
                        wp.line_wait = 0;
                        if let Some(l) = found.flatten() {
                            self.talk_partner = None;
                            self.talk_with = None;
                            self.message = None;
                            self.open_line_record(&l);
                            wp.wait = WheelWait::Box;
                        }
                    }
                },
                Step::Fee(n) => self.state.neopoints = (self.state.neopoints - n).max(0),
                Step::Lights => wp.wait = WheelWait::Lights(0),
                Step::Pattern => {
                    let rng = &mut self.rng;
                    w.new_pattern(&mut || rng.range(0, 7));
                }
                Step::Sleep(n) => wp.wait = WheelWait::Ticks(n),
                Step::Spin => wp.wait = WheelWait::Spin(wheel::Spin::default()),
                Step::Result => {
                    let won = w.result();
                    // The copy's win and loss sounds are cues of its own world: played there only.
                    if self.world.pack == wp.copy_pack {
                        let (win, loss) = wp.copy.sounds;
                        self.apply(&[neopets_sim::level::Action::PlaySound { cue: if won { win } else { loss }, locator: None }]);
                    }
                    if trace {
                        println!("      GAME wheel {} stopped at {:.2} on cell {}: {} (round {}) on tick {}", wp.id, w.angle, w.cell(), if won { "win" } else { "loss" }, w.r, self.ticks);
                    }
                }
                Step::Round => {
                    for s in wheel::round(&wp.copy, &mut w).into_iter().rev() {
                        wp.steps.push_front(s);
                    }
                }
                Step::Pay(n) => {
                    for coin in wheel::pay(n) {
                        self.party_add(coin, 1);
                    }
                    if trace {
                        println!("      GAME wheel {} paid {n} NP on tick {}", wp.id, self.ticks);
                    }
                }
                Step::End(result) => {
                    self.world.user_lock = false;
                    self.world.wheels.insert(wp.id, w);
                    if let Some((won, wins)) = result {
                        self.world.game_runs.entry(wp.id).or_default();
                        self.game_end(wp.id, won, wins as i32, happened);
                    } else if trace {
                        println!("      GAME wheel {} declined on tick {}", wp.id, self.ticks);
                    }
                    return;
                }
            }
        }
        self.world.wheels.insert(wp.id, w);
        self.wheel_play = Some(wp);
    }

    /// The mask shift of wheel `id`'s model (SPEC-0059 Layout: the 1023 wheel's cells are bits 2 to 9, the 758 and
    /// 1358 wheels' bits 0 to 7), by the world its model comes from; else the copy's.
    fn wheel_shift(&self, id: u32, own: u32) -> u32 {
        let model = match self.world.user_games.get(&id).map(|g| &g.kind) {
            Some(GameKind::Wheel { model: Some(m), .. }) => self.world.added.get(m).map(|a| &a.thing),
            _ => None,
        };
        match model {
            Some(le::Thing::Model { pack: 1023, .. }) => 2,
            Some(le::Thing::Model { pack: 758 | 1358, .. }) => 0,
            _ => own,
        }
    }

    /// The wheels' models as drawn now: (world, added model) to (display mask, 2M, and turn in radians about the
    /// model's depth axis; SPEC-0059 Layout's 1023 wheel turn).
    pub fn wheel_looks(&self) -> Vec<((u32, u32), (u32, f32))> {
        let mut out = Vec::new();
        for (&id, g) in &self.world.user_games {
            let GameKind::Wheel { copy, model: Some(m) } = g.kind else { continue };
            let Some(w) = self.world.wheels.get(&id) else { continue };
            let shift = self.wheel_shift(id, wheel::copy_of(copy).shift);
            out.push(((self.world.pack, m), (2 * w.mask(shift), w.angle.to_radians())));
        }
        out
    }

    /// Each tick, before the events: the clock of a world the hero has left hidden, a count-down's low-time blink,
    /// then each game of the current world: the wheel under way, the trials' gates and clocks, the find games' finds,
    /// the targets' blows and the deliveries' talks, and the games won or lost.
    pub(super) fn games_step(&mut self, happened: &mut Vec<Happening>) {
        if let Some((p, _)) = self.clock_owner {
            if p != self.world.pack {
                self.state.timer.deactivate();
                self.clock_owner = None;
                self.clock_blink = false;
            }
        }
        if self.clock_blink && self.clock_owner.is_some() {
            let t = &mut self.state.timer;
            if t.visible && !t.up {
                t.colour = if t.value < 10.0 && (2.0 * t.value).floor() as i64 % 2 == 0 { BLINK } else { neopets_sim::timer::DEFAULT_COLOUR };
            }
        }
        if self.world.user_games.is_empty() {
            return;
        }
        self.wheel_step(happened);
        if self.player.attack.is_none() && self.player.r_attack.is_none() {
            self.world.blow_hits.clear();
        }
        let hits = std::mem::take(&mut self.world.target_hits);
        let feet = self.player.loco.position();
        let ids: Vec<u32> = self.world.user_games.keys().copied().collect();
        for id in ids {
            let Some(g) = self.world.user_games.get(&id).cloned() else { continue };
            let off = self.world.games_off.contains(&id);
            let inside = g.contains(feet);
            let mut run = self.world.game_runs.get(&id).cloned().unwrap_or_default();
            match &g.kind {
                GameKind::Wheel { .. } => {}
                GameKind::Trial { limit, down, finish } => {
                    if !run.on {
                        if inside && !run.inside && !off {
                            self.game_start(id);
                            run = self.world.game_runs.get(&id).cloned().unwrap_or_default();
                        }
                    } else {
                        if !inside {
                            run.left = true;
                        }
                        let done = match finish {
                            Some(p) => self.world.user_points.get(p).is_some_and(|pt| in_box(&le::Place { at: pt.at, turn: pt.turn, size: g.place.size }, feet)),
                            None => inside && !run.inside && run.left,
                        };
                        if done {
                            let t = self.state.timer.value;
                            let taken = if !self.owns_clock(id) { 0.0 } else if *down { *limit as f32 - t } else { t };
                            // The finish shows the time held (as the 758 trial's FreezeTrial: ActivateTimer(T, T, down)).
                            if self.owns_clock(id) {
                                self.state.timer.activate(t, t, false);
                                self.clock_blink = false;
                            }
                            run.inside = inside;
                            self.world.game_runs.insert(id, run);
                            self.game_end(id, true, taken.max(0.0).floor() as i32, happened);
                            continue;
                        }
                        if self.clock_out(id) {
                            self.state.timer.deactivate();
                            run.inside = inside;
                            self.world.game_runs.insert(id, run);
                            self.game_end(id, false, *limit as i32, happened);
                            continue;
                        }
                    }
                }
                GameKind::Find { things, .. } | GameKind::Targets { things, .. } => {
                    let find = matches!(g.kind, GameKind::Find { .. });
                    if !run.on && !run.played && inside && !run.inside && !off {
                        self.game_start(id);
                        run = self.world.game_runs.get(&id).cloned().unwrap_or_default();
                    } else if run.on {
                        if find {
                            for h in happened.iter() {
                                if let Happening::Pickup(t) | Happening::Talk(t) = h {
                                    if things.contains(t) {
                                        run.found.insert(*t);
                                    }
                                }
                            }
                        } else if let GameKind::Targets { hits: need, .. } = g.kind {
                            let met: Vec<u32> = hits.iter().copied().filter(|t| things.contains(t) && !run.found.contains(t)).collect();
                            for t in met {
                                let n = run.blows.entry(t).or_insert(0);
                                *n += 1;
                                if *n >= need {
                                    run.found.insert(t);
                                    if let Some(a) = self.world.added.get_mut(&t) {
                                        a.hidden = true;
                                    }
                                }
                                if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                                    println!("      GAME targets {id}: target {t} hit ({} of {need}) on tick {}", run.blows[&t], self.ticks);
                                }
                            }
                        }
                        run.score = run.found.len() as i32;
                        let score = run.score;
                        if things.iter().all(|t| run.found.contains(t)) {
                            run.inside = inside;
                            self.world.game_runs.insert(id, run);
                            self.game_clock_off(id);
                            self.game_end(id, true, score, happened);
                            continue;
                        }
                        if self.clock_out(id) {
                            // The ones not found go (a find game's time-out); the targets stand as they are.
                            if find {
                                for t in things.iter().filter(|t| !run.found.contains(t)) {
                                    if let Some(a) = self.world.added.get_mut(t) {
                                        a.hidden = true;
                                    }
                                }
                            }
                            run.inside = inside;
                            self.world.game_runs.insert(id, run);
                            self.game_clock_off(id);
                            self.game_end(id, false, score, happened);
                            continue;
                        }
                    }
                }
                GameKind::Delivery { item, count, from, to } => {
                    let state = self.delivery_state(id);
                    if state == 0 && !off && from.is_some_and(|f| happened.contains(&Happening::Talk(f))) {
                        self.delivery_give(id, *item, *count);
                    } else if state == 1 && happened.contains(&Happening::Talk(*to)) {
                        let held = u16::try_from(*item).ok().and_then(|i| self.state.items.get(&i).copied()).unwrap_or(0);
                        if held > 0 {
                            if let Ok(i) = u16::try_from(*item) {
                                self.state.items.remove(&i);
                            }
                            let key = (self.memory_pack(self.world.pack), id);
                            self.progress.games.insert(key, 2);
                            run.inside = inside;
                            self.world.game_runs.insert(id, run);
                            self.game_end(id, true, 2, happened);
                            continue;
                        }
                    }
                    run.score = self.delivery_state(id);
                }
                // Module 1363's thread M (SPEC-0041), each tick while it runs: a shake for each new Mortog below the
                // count needed, a rise widening the hold range by 5 seconds on odd-numbered rises only, and at the count
                // needed the range set to 0 and 0 (they hold for good) and the shrine won. It starts as the world does.
                GameKind::Shrine { need, .. } => {
                    if !run.on && !run.played && !off {
                        self.game_start(id);
                        run = self.world.game_runs.get(&id).cloned().unwrap_or_default();
                    } else if run.on {
                        let n = self.state.mortogs_on_target as i32;
                        if n > run.shakes && n < *need as i32 {
                            self.shake.start_mode(0, 1.0, 0.3);
                            run.shakes += 1;
                        }
                        if n != run.last {
                            if n > run.last {
                                run.rises += 1;
                                if run.rises % 2 == 1 {
                                    if let Some((_, z, _)) = self.mortog_zone.as_mut().filter(|z| z.0 == self.world.pack) {
                                        z.hold = (z.hold.0 + 5.0, z.hold.1 + 5.0);
                                    }
                                }
                            }
                            if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                                let hold = self.mortog_zone.map(|z| z.1.hold).unwrap_or_default();
                                println!("      GAME shrine {id}: {n} Mortogs hold (rise {}, hold {} to {} s) on tick {}", run.rises, hold.0, hold.1, self.ticks);
                            }
                            self.test_note(format!("shrine {id}: {n} of {need} Mortogs hold"));
                            run.last = n;
                        }
                        run.score = n;
                        if n >= *need as i32 {
                            if let Some((_, z, _)) = self.mortog_zone.as_mut().filter(|z| z.0 == self.world.pack) {
                                z.hold = (0.0, 0.0);
                            }
                            run.inside = inside;
                            self.world.game_runs.insert(id, run);
                            self.game_end(id, true, n, happened);
                            continue;
                        }
                    }
                }
            }
            run.inside = inside;
            self.world.game_runs.insert(id, run);
        }
    }

    /// The games of the current world as they stand (the level script's `games`, the play-test panel's watch).
    pub(crate) fn game_report(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (&id, g) in &self.world.user_games {
            let run = self.world.game_runs.get(&id).cloned().unwrap_or_default();
            let off = if self.world.games_off.contains(&id) { " off" } else { "" };
            let line = match &g.kind {
                GameKind::Wheel { copy, .. } => {
                    let w = self.world.wheels.get(&id).copied().unwrap_or_default();
                    let lit: String = w.lit.iter().map(|&l| if l { '*' } else { '.' }).collect();
                    let playing = self.wheel_play.as_ref().is_some_and(|p| p.id == id && p.pack == self.world.pack);
                    format!("wheel {id} copy {copy}{off}: {} angle {:.2} cells {lit} G {} r {} score {}", if playing { "playing" } else { "ready" }, w.angle, w.g, w.r, run.score)
                }
                GameKind::Trial { .. } => format!("trial {id}{off}: {} score {}", if run.on { "running" } else { "ready" }, run.score),
                GameKind::Find { things, .. } => format!("find {id}{off}: {} found {} of {} score {}", if run.on { "running" } else { "ready" }, run.found.len(), things.len(), run.score),
                GameKind::Targets { things, .. } => format!("targets {id}{off}: {} down {} of {} score {}", if run.on { "running" } else { "ready" }, run.found.len(), things.len(), run.score),
                GameKind::Delivery { item, .. } => format!("delivery {id}{off}: item {item} state {}", self.delivery_state(id)),
                GameKind::Shrine { need, .. } => {
                    let hold = self.mortog_zone.filter(|z| z.0 == self.world.pack).map(|z| z.1.hold).unwrap_or_default();
                    format!("shrine {id}{off}: {} holding {} of {need} hold {} to {} s score {}", if run.on { "running" } else { "ready" }, self.state.mortogs_on_target, hold.0, hold.1, run.score)
                }
            };
            out.push(line);
        }
        if self.state.timer.visible {
            out.push(format!("clock {} ({}{})", neopets_sim::timer::text(self.state.timer.value), if self.state.timer.up { "up" } else { "down" }, if self.state.timer.running { "" } else { ", stopped" }));
        }
        out
    }
}
