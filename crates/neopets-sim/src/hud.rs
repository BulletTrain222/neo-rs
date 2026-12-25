//! The in-play HUD's bar rules (SPEC-0023 Behavior 1 to 4): the change detector C and the
//! group timers G0 (bars 0x31), G1 (quick-item panel 0x30) and G2 to G4 (equipment panels 0x1C,
//! 0x1D and 0x1E) with their alpha pushes and re-arms, the bar update with its watched
//! values, the bar widths L = trunc(max x K) and F = trunc(current x K), the frame layout, the
//! upgrade dividers, alpha(t), and the red and green tint pulses of the health frame (0x3B).
//!
//! The monster health bar (section 10): the arm with its 600-tick timer, the zero-health cut,
//! the frame width from the maximum and the name width, the fill width.
//!
//! The D-pad hint's timer D and alpha (section 9) and the journal-notification icon's flag,
//! phase and alpha (section 8).
//!
//! The hero-switch portrait swing (section 12): `Swing`. The icon tweens (section 11.1): `Tween`
//! and the six-slot pool, started from the host's requests (`TweenRequest`).
//!
//! Not covered: the loss effects, the petpet meter and the countdown texts.

/// Bar scale K (float32 0.6666667).
pub const K: f32 = 0.666_666_7;

/// alpha(t): 128 when t < 0 or t >= 30, else trunc(t x 4.266667).
pub fn alpha(t: i32) -> u8 {
    if !(0..30).contains(&t) { 128 } else { (t as f32 * 4.266_667) as u8 }
}

/// Bar width in pixels for a value.
pub fn width(v: i32) -> i32 {
    (v as f32 * K) as i32
}

/// Boot words the HUD reads (SPEC-0023 Layout): the pulse half-length, the red and green tints,
/// the right-cap offset A and frame inset B, and the divider bases and steps of the active hero
/// (health, pool).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Words {
    pub half: f32,
    pub red: [u8; 4],
    pub green: [u8; 4],
    pub cap: i32,
    pub inset: i32,
    pub base: (i32, i32),
    pub step: (i32, i32),
}

/// The values the bar update watches, and whether the hero is poisoned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Values {
    pub hp: i32,
    pub hp_max: i32,
    pub mp: i32,
    pub mp_max: i32,
    pub poisoned: bool,
}

/// One bar's layout relative to its bar origin: the frame middle's width, the right cap's x,
/// the fill width and the number of dividers shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bar {
    pub middle: i32,
    pub cap_x: i32,
    pub fill: i32,
    pub dividers: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pulse {
    target: [u8; 4],
    t: f32,
    rising: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hud {
    pub c: i32,
    pub g0: i32,
    pub g1: i32,
    /// G2, G3 and G4: the equipment panels 0x1C (weapon slot 2), 0x1D (slot 0) and 0x1E (slot 1).
    pub g: [i32; 3],
    /// The alpha last pushed to groups 0x30, 0x1C, 0x1D and 0x1E.
    pub panel_alpha: [u8; 4],
    watched: [i32; 4],
    seen: Option<Values>,
    pulse: Option<Pulse>,
    /// The health frame's colour (element 0x3B), the alpha last pushed to group 0x31, and the
    /// bars' layout.
    pub tint: [u8; 4],
    pub bars_alpha: u8,
    pub health: Bar,
    pub pool: Bar,
    /// The D-pad hint's timer D (element 0xBB; section 9).
    pub d: i32,
    /// The journal-notification flag and its phase (element 0xDF; section 8).
    pub journal: bool,
    pub journal_phase: f32,
    /// The hero-switch portrait swing (section 12).
    pub swing: Swing,
    /// The icon tween pool (section 11.1; six slots) and the requests not yet turned into tweens.
    pub tweens: Vec<Tween>,
    pub tween_requests: Vec<TweenRequest>,
    /// The old Mote whose picture each equipment word's spare icon node carries during its
    /// fly-out (section 11.1; words 0, 1 and 2).
    pub spare: [Option<u16>; 3],
}

impl Default for Hud {
    fn default() -> Self {
        // The full reset after a load: all timers 0, C = -1.
        Self { c: -1, g0: 0, g1: 0, g: [0; 3], panel_alpha: [128; 4], watched: [-1; 4], seen: None, pulse: None, tint: [128; 4], bars_alpha: 128, health: Bar::default(), pool: Bar::default(), d: 0, journal: false, journal_phase: 0.0, swing: Swing::default(), tweens: Vec::new(), tween_requests: Vec::new(), spare: [None; 3] }
    }
}

/// SPEC-0023 section 12: the hero-switch portrait swing. Tor's portrait group 0x2A and
/// Roberta's 0x2B move along an ellipse around the pivot 0x29.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swing {
    /// Drawn while set (and swap mode 2); cleared when the hold runs out.
    pub active: bool,
    pub a: f32,
    pub end: f32,
    pub step: f32,
    pub b: f32,
    pub b_step: f32,
    pub hold: i32,
    /// Each hero's available word (a 0 dims that portrait to 20, 20, 20).
    pub available: [bool; 2],
}

impl Swing {
    /// A hero-swap request: side s = 1 when Tor is selected (going to Roberta), 0 otherwise;
    /// `accepted` (the swap-mode lock passed), `blocked` (the target hero is dead) and the in-play
    /// controls gate. Accepted and not blocked: the swing from the side's start angle through
    /// pi in 0.5 s, the blend from 0.5 rising (side 0) or 1.0 falling (side 1), a 2 s hold;
    /// otherwise no new swing and a 4 s hold.
    pub fn start(&mut self, s: usize, accepted: bool, blocked: bool, gate: bool) {
        let s = s.min(1);
        self.available[1 - s] = true;
        self.available[s] = accepted && !blocked;
        if gate {
            self.active = true;
        }
        if accepted && !blocked {
            self.a = [-0.5236, 2.617993][s];
            self.end = self.a + 3.141593;
            self.step = ((self.end - self.a) / 0.5) / 60.0;
            self.b = if s == 0 { 0.5 } else { 1.0 };
            let db = ((1.0 - 0.5) / 0.5) / 60.0;
            self.b_step = if s == 0 { db } else { -db };
            self.hold = 120;
        } else {
            self.hold = 240;
        }
    }

    /// One tick. Returns whether the portraits are placed this tick (the step was not 0).
    pub fn tick(&mut self) -> bool {
        if self.step != 0.0 {
            if self.a == self.end {
                self.step = 0.0;
            } else {
                self.a = (self.a + self.step).min(self.end);
                self.b = (self.b + self.b_step).min(1.0);
            }
            true
        } else {
            if self.hold > 0 {
                self.hold -= 1;
                if self.hold == 0 {
                    self.active = false;
                }
            }
            false
        }
    }

    /// The two groups' positions and scale for a pivot of width w and authoring pivot (px,
    /// py): Tor at angle a with scale b, Roberta at a + pi with scale 1.5 - b; each at
    /// round(px + 0.8 R cos t - qx k), round(py + R sin t - qy k) with R = w / 2 (truncated),
    /// (qx, qy) the group's own pivot, and the scale round(k x 4096) / 4096.
    pub fn placement(&self, w: i32, pivot: (i32, i32), q: [(i32, i32); 2]) -> [(i32, i32, f32); 2] {
        let r = (w / 2) as f32;
        let one = |t: f32, k: f32, (qx, qy): (i32, i32)| {
            let k = (k * 4096.0).round() / 4096.0;
            (round_away(pivot.0 as f32 + 0.8 * r * t.cos() - qx as f32 * k), round_away(pivot.1 as f32 + r * t.sin() - qy as f32 * k), k)
        };
        [one(self.a, self.b, q[0]), one(self.a + 3.141593, 1.5 - self.b, q[1])]
    }
}

/// SPEC-0023 section 11.1: a tween's request, by HUD element keys (the host does not know the
/// canvas layout; the HUD view turns a request into a tween).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TweenRequest {
    /// The quick-item marker moved to entry k: the item's icon flies in from cross icon k to
    /// the selected-item icon (0xA1), fading in.
    Quick { entry: usize },
    /// A Mote equipped from the Mote panel's selection into equipment word k: its icon flies in
    /// from the panel cell to the word's equipment icon.
    Mote { selection: u8, word: usize },
    /// Equipment word k held Mote `old` with a count above 0 before a Mote panel press that
    /// replaced or cleared it: the slot's spare third node takes the old Mote's picture and flies
    /// from the slot up 30 at 100, fading from alpha 200 to 0.
    MoteOut { word: usize, old: u16 },
}

/// Fly-in and fly-out speeds, canvas units per second (0x2DCE2C, 0x2DCED0).
pub const FLY_IN: f32 = 800.0;
pub const FLY_OUT: f32 = 100.0;

/// One icon tween: the moved node, its start and end canvas points, speed and length, the
/// start and end colours (128 = 1.0), the elapsed time, and the current rounded position and
/// colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    pub node: usize,
    from: [f32; 2],
    to: [f32; 2],
    speed: f32,
    length: f32,
    c0: [f32; 4],
    c1: [f32; 4],
    elapsed: f32,
    pub pos: [i32; 2],
    pub colour: [u8; 4],
    pub live: bool,
}

impl Tween {
    pub fn new(node: usize, from: [f32; 2], to: [f32; 2], speed: f32, c0: [u8; 4], c1: [u8; 4]) -> Self {
        let length = ((to[0] - from[0]).powi(2) + (to[1] - from[1]).powi(2)).sqrt();
        let f = |c: [u8; 4]| c.map(f32::from);
        let mut t = Self { node, from, to, speed, length, c0: f(c0), c1: f(c1), elapsed: 0.0, pos: [0; 2], colour: [0; 4], live: true };
        t.write(0.0, f(c0));
        t
    }

    /// The duration T = distance / speed, in seconds.
    pub fn duration(&self) -> f32 {
        if self.speed > 0.0 { self.length / self.speed } else { 0.0 }
    }

    fn write(&mut self, along: f32, c: [f32; 4]) {
        let k = if self.length > 0.0 { along / self.length } else { 1.0 };
        self.pos = [0, 1].map(|i| round_away(self.from[i] + (self.to[i] - self.from[i]) * k));
        self.colour = [0, 1, 2, 3].map(|i| round_away(c[i]).clamp(0, if i == 3 { 128 } else { 255 }) as u8);
    }

    /// One tick (frame step 1/60): the position moves speed x step along the line, the colour
    /// by one step's change, the elapsed time by the step; at T both snap to the end values and
    /// the tween ends after this tick.
    pub fn step(&mut self) {
        if !self.live {
            return;
        }
        let dt = 1.0 / 60.0;
        let t_end = self.duration();
        self.elapsed += dt;
        if self.elapsed >= t_end {
            let c1 = self.c1;
            self.write(self.length, c1);
            self.live = false;
            return;
        }
        let frac = if t_end > 0.0 { self.elapsed / t_end } else { 1.0 };
        let c: [f32; 4] = std::array::from_fn(|i| self.c0[i] + (self.c1[i] - self.c0[i]) * frac);
        self.write(self.speed * self.elapsed, c);
    }
}

/// Round half away from zero.
fn round_away(x: f32) -> i32 {
    if x < 0.0 { -((-x + 0.5).floor()) as i32 } else { (x + 0.5).floor() as i32 }
}

impl Hud {
    /// Section 9: 128 while D >= 30, else round(D x (128 - 32) x 0.033333335 + 32).
    pub fn dpad_alpha(&self) -> u8 {
        if self.d >= 30 { 128 } else { round_away(self.d as f32 * 96.0 * 0.033_333_335 + 32.0).clamp(0, 255) as u8 }
    }

    /// Section 8: f the fraction of |phase| / 2 pi (a floor: the original's rounding trick floors
    /// on the console's truncating adder), t = |f - 0.5| - 0.25, always in -0.25 to 0.25, alpha
    /// = round(64 (1 + P(t))) with the truncated sine series, so 64 (1 + cos(phase)): it falls
    /// to 0 at the bottom of each cycle (the earlier round-to-nearest reading was withdrawn).
    pub fn journal_alpha(&self) -> u8 {
        let y = self.journal_phase.abs() / std::f32::consts::TAU;
        let f = y - y.floor();
        let t = (f - 0.5).abs() - 0.25;
        let t2 = t * t;
        let (c1, c3, c5, c7, c9) = (6.283185f32, 41.34167f32, 81.60223f32, 76.57496f32, 39.71066f32);
        let p = t * (c1 - t2 * (c3 - t2 * (c5 - t2 * (c7 - t2 * c9))));
        round_away(64.0 * (1.0 + p)).clamp(0, 255) as u8
    }

    /// Section 11.1: start a tween; one already on the same node is cancelled first, and the
    /// pool holds six (the oldest is dropped when full).
    pub fn start_tween(&mut self, t: Tween) {
        self.tweens.retain(|o| o.node != t.node && o.live);
        if self.tweens.len() >= 6 {
            self.tweens.remove(0);
        }
        self.tweens.push(t);
    }

    /// Section 8: a progress flag with a journal record set for the first time.
    pub fn notify_journal(&mut self) {
        self.journal = true;
        self.journal_phase = 0.0;
    }

    /// Per tick: D lowered by 1 while above 0, and the journal phase advanced by 0.15 (boot
    /// 0x2DCF18) while the flag is set.
    pub fn tick_icons(&mut self) {
        if self.d > 0 {
            self.d -= 1;
        }
        if self.journal {
            self.journal_phase += 0.15;
        }
        for t in &mut self.tweens {
            t.step();
        }
    }
}

impl Hud {
    /// Group 0x31 is drawn while G0 is not 0; its health bar group while C is not 0; the pool
    /// bar group also needs a pool maximum above 0.
    pub fn bars_drawn(&self) -> bool {
        self.g0 != 0
    }

    pub fn health_drawn(&self) -> bool {
        self.c != 0
    }

    pub fn pool_drawn(&self, v: &Values) -> bool {
        self.c != 0 && v.mp_max > 0
    }

    /// L3 (and a hero switch with the extra flag): C and G0 to G4 to 240.
    pub fn rearm_all(&mut self) {
        (self.c, self.g0, self.g1) = (240, 240, 240);
        self.g = [240; 3];
    }

    /// Equipping Mote word k, or spending charge from the Mote in it (section 4 re-arms): word 0
    /// re-arms G3 (panel 0x1D), word 1 G4 (0x1E) and word 2 G2 (0x1C).
    pub fn rearm_word(&mut self, word: usize) {
        match word {
            0 => self.g[1] = 240,
            1 => self.g[2] = 240,
            2 => self.g[0] = 240,
            _ => {}
        }
    }

    /// Selecting or using a quick item: G0, G1 and C to 240.
    pub fn rearm_quick(&mut self) {
        (self.c, self.g0, self.g1) = (240, 240, 240);
    }

    /// Opening the pause page or the item screen (section 4.1): G0 to G4 and C to 0.
    pub fn hide_all(&mut self) {
        (self.c, self.g0, self.g1) = (0, 0, 0);
        self.g = [0; 3];
    }

    fn start_pulse(&mut self, target: [u8; 4], w: &Words) {
        self.pulse = Some(Pulse { target, t: 0.0, rising: true });
        self.advance_pulse(w);
    }

    fn advance_pulse(&mut self, w: &Words) {
        let Some(p) = self.pulse.as_mut() else { return };
        let step = 1.0 / w.half;
        if p.rising {
            p.t += step;
            if p.t >= 1.0 {
                p.t = 1.0;
                p.rising = false;
            }
        } else {
            p.t -= step;
        }
        let t = p.t.max(0.0);
        self.tint = std::array::from_fn(|k| (128.0 + t * (p.target[k] as f32 - 128.0) + 0.5) as u8);
        if !p.rising && p.t <= 0.0 {
            self.pulse = None;
        }
    }

    /// The health and pool bars' layout for values `v` (the pool's left as it was when there is
    /// no pool). The item screens draw the bars with the timers held at 240 (SPEC-0035 section
    /// 14), so their layout follows the live values there, not the last in-play tick's, which
    /// only lays them out while C is above 0 (user report 201: a new game's item screen showed
    /// empty bars until a health change armed C).
    pub fn layout(&self, v: &Values, w: &Words) -> (Bar, Bar) {
        let health = Self::bar(v.hp_max, v.hp, w.base.0, w.step.0, w);
        let pool = if v.mp_max >= 1 { Self::bar(v.mp_max, v.mp, w.base.1, w.step.1, w) } else { self.pool };
        (health, pool)
    }

    fn bar(max: i32, cur: i32, base: i32, step: i32, w: &Words) -> Bar {
        let l = width(max);
        Bar { middle: l - w.inset, cap_x: l + w.inset + w.cap, fill: width(cur), dividers: if step > 0 { ((max - base) / step).max(0) } else { 0 } }
    }

    /// A change made without the HUD hooks (an act start's hero exchange and heal, whose hooks
    /// are empty; SPEC-0023 draw gate, SPEC-0053): the next tick takes the new values as seen and
    /// arms nothing.
    pub fn forget_seen(&mut self) {
        self.seen = None;
    }

    /// The other hero is in: his values are no loss of the last one's.
    pub fn new_hero(&mut self) {
        self.watched = [-1; 4];
    }

    /// One in-play tick. `hold` keeps G0, G1 and C at 240 (the quick panel is open).
    pub fn tick(&mut self, v: Values, hold: bool, w: &Words) {
        // A health or pool change through the character accessors re-arms C.
        if self.seen.is_some_and(|s| (s.hp, s.hp_max, s.mp, s.mp_max) != (v.hp, v.hp_max, v.mp, v.mp_max)) {
            self.c = 240;
        }
        self.seen = Some(v);
        if hold {
            (self.c, self.g0, self.g1) = (240, 240, 240);
        }
        if self.c != 0 {
            let now = [v.hp, v.hp_max, v.mp, v.mp_max];
            if now != self.watched {
                (self.c, self.g0, self.g1) = (240, 240, 240);
            }
            let health_fell = v.hp < self.watched[0] && self.watched[0] >= 0;
            self.watched = now;
            if health_fell {
                self.start_pulse(w.red, w);
            } else if v.poisoned && self.pulse.is_none() {
                self.start_pulse(w.green, w);
            } else if self.pulse.is_some() {
                self.advance_pulse(w);
            }
            self.health = Self::bar(v.hp_max, v.hp, w.base.0, w.step.0, w);
            if v.mp_max >= 1 {
                self.pool = Self::bar(v.mp_max, v.mp, w.base.1, w.step.1, w);
            }
            self.bars_alpha = alpha(self.c);
            if self.c > 0 {
                self.c -= 1;
            }
        }
        // The group fades, in order (0x30, G1), (0x1C, G2), (0x1D, G3), (0x1E, G4), (0x31, G0).
        if self.g1 > 0 {
            self.panel_alpha[0] = alpha(self.g1);
            self.g1 -= 1;
        }
        for k in 0..3 {
            if self.g[k] > 0 {
                self.panel_alpha[k + 1] = alpha(self.g[k]);
                self.g[k] -= 1;
            }
        }
        if self.g0 > 0 {
            self.bars_alpha = alpha(self.g0);
            self.g0 -= 1;
        }
    }
}

/// The monster bar's tuning words (SPEC-0023 Layout): frame divisor, maximum and minimum,
/// name margin, and the two piece offsets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonsterWords {
    pub divisor: f32,
    pub max: i32,
    pub min: i32,
    pub margin: i32,
    pub cap: i32,
    pub plate: i32,
}

/// SPEC-0023 section 10: one bar for the monster armed most recently.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonsterBar {
    pub t: i32,
    pub target: Option<u64>,
    pub name: String,
    /// The name's measured width N (10 when empty), the frame width B and the fill width.
    pub name_width: i32,
    pub frame: i32,
    pub fill: i32,
}

impl MonsterBar {
    /// Arm: target, name (first 31 characters), T = trunc(60 x 10.0) = 600, then the layout.
    pub fn arm(&mut self, target: u64, name: &str, name_width: i32, hp: i32, max: i32, w: &MonsterWords) {
        self.target = Some(target);
        self.name = name.chars().take(31).collect();
        self.name_width = if self.name.is_empty() { 10 } else { name_width };
        self.t = 600;
        self.layout(hp, max, w);
    }

    fn layout(&mut self, hp: i32, max: i32, w: &MonsterWords) {
        let m = max.max(1) as f32;
        let b = ((max as f32 / w.divisor + 1.0) as i32).clamp(w.min, w.max).max(self.name_width + w.margin);
        self.frame = b;
        self.fill = ((hp as f32 * (b as f32 / m) + 1.0) as i32).min(b);
        if hp == 0 && self.t as f32 > 60.0 {
            self.t = 60;
        }
    }

    /// Each in-play tick while T is not 0: T - 1, then the layout with the zero-health cut.
    pub fn tick(&mut self, hp: i32, max: i32, w: &MonsterWords) {
        if self.t != 0 {
            self.t -= 1;
            self.layout(hp, max, w);
        }
    }
}

/// The most monster bars on screen at once with stacking: the current one and two stacked.
pub const MAX_BARS: usize = 3;

/// Stacked monster bars (this build's own, user report 399; SPEC-0023 section 10 has one bar): when another monster's
/// bar is armed while one is still up and both may stack, the older bar is kept above the new one, newest first, at
/// most `MAX_BARS - 1` of them. Each counts down on its own monster's health as the current bar does, and goes at T 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarStack {
    pub bars: Vec<MonsterBar>,
    last: Option<MonsterBar>,
}

impl BarStack {
    /// Each in-play tick, before the current bar's own tick. `stacks(id)`: whether that monster's bar may stack;
    /// `health(id)`: its health and maximum. A bar still up when another monster's was armed goes on the stack when
    /// both may stack (else the stack empties); the current monster's own stacked bar leaves it; and when the current
    /// bar has run out, the newest stacked one takes its place.
    pub fn step(&mut self, current: &mut MonsterBar, stacks: impl Fn(u64) -> bool, health: impl Fn(u64) -> (i32, i32), w: &MonsterWords) {
        let now = current.target;
        if let (Some(b), Some(id)) = (self.last.take(), now) {
            if b.t != 0 && b.target.is_some_and(|t| t != id) {
                if b.target.is_some_and(&stacks) && stacks(id) {
                    self.bars.retain(|s| s.target != b.target);
                    self.bars.insert(0, b);
                } else {
                    self.bars.clear();
                }
            }
        }
        if now.is_some() {
            self.bars.retain(|s| s.target != now);
        }
        for s in &mut self.bars {
            let (hp, max) = s.target.map_or((0, 1), &health);
            s.tick(hp, max, w);
        }
        self.bars.retain(|s| s.t != 0);
        self.bars.truncate(MAX_BARS - 1);
        if current.t == 0 && !self.bars.is_empty() {
            *current = self.bars.remove(0);
        }
    }

    /// After the current bar's tick: kept for the next tick's test.
    pub fn remember(&mut self, current: &MonsterBar) {
        self.last = Some(current.clone());
    }

    pub fn clear(&mut self) {
        self.bars.clear();
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_stack_up_to_three_and_only_when_both_monsters_may() {
        const W: MonsterWords = MonsterWords { divisor: 1.5, max: 250, min: 64, margin: 24, cap: -5, plate: -5 };
        let (mut bar, mut stack) = (MonsterBar::default(), BarStack::default());
        let health = |_: u64| (50, 100);
        let tick = |bar: &mut MonsterBar, stack: &mut BarStack, may: &dyn Fn(u64) -> bool| {
            stack.step(bar, may, health, &W);
            bar.tick(50, 100, &W);
            stack.remember(bar);
        };
        let all = |_: u64| true;
        bar.arm(1, "Vanity", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &all);
        bar.arm(2, "Spite", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &all);
        assert_eq!(stack.bars.iter().map(|b| b.target).collect::<Vec<_>>(), [Some(1)]);
        bar.arm(3, "Malice", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &all);
        assert_eq!(stack.bars.iter().map(|b| b.target).collect::<Vec<_>>(), [Some(2), Some(1)], "newest first");
        // Hitting a stacked one again makes it the current bar; three at most.
        bar.arm(1, "Vanity", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &all);
        assert_eq!(stack.bars.iter().map(|b| b.target).collect::<Vec<_>>(), [Some(3), Some(2)]);
        bar.arm(4, "Minion", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &all);
        assert_eq!(stack.bars.len(), MAX_BARS - 1);
        assert_eq!(stack.bars[0].target, Some(1));
        // A monster that may not stack replaces the bar as the original does, and the stack empties.
        let sisters = |id: u64| id <= 3;
        bar.arm(9, "Brute", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &sisters);
        assert!(stack.bars.is_empty() && bar.target == Some(9));
        // When the current bar runs out, the newest stacked bar takes its place.
        bar.arm(1, "Vanity", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &sisters);
        for _ in 0..100 {
            tick(&mut bar, &mut stack, &sisters);
        }
        bar.arm(2, "Spite", 40, 50, 100, &W);
        tick(&mut bar, &mut stack, &sisters);
        bar.t = 1;
        tick(&mut bar, &mut stack, &sisters);
        assert_eq!(bar.t, 0);
        tick(&mut bar, &mut stack, &sisters);
        assert_eq!(bar.target, Some(1), "the stacked bar comes down");
        assert!(stack.bars.is_empty());
    }

    #[test]
    fn icon_tweens() {
        // Section 11.1 vectors: the quick-item fly-in from (300, 200) to (300, 320) at 800, 9
        // ticks, y 213 and alpha 14 after tick 1, the end values after tick 9.
        let mut t = Tween::new(1, [300.0, 200.0], [300.0, 320.0], FLY_IN, [128, 128, 128, 0], [128, 128, 128, 128]);
        assert!((t.duration() - 0.15).abs() < 1e-6);
        t.step();
        assert_eq!((t.pos, t.colour[3]), ([300, 213], 14));
        let ticks = 1 + (0..20).take_while(|_| { t.step(); t.live }).count();
        assert_eq!((ticks + 1, t.pos, t.colour[3]), (9, [300, 320], 128));
        // The Mote fly-out from (100, 50) up 30 at 100: alpha 200 limited to 128, 122 after
        // tick 7, 0 at the end (18 ticks).
        let mut o = Tween::new(2, [100.0, 50.0], [100.0, 20.0], FLY_OUT, [128, 128, 128, 200], [128, 128, 128, 0]);
        o.step();
        assert_eq!(o.colour[3], 128);
        (0..6).for_each(|_| o.step());
        assert_eq!(o.colour[3], 122);
        (0..11).for_each(|_| o.step());
        assert!(!o.live && o.pos == [100, 20] && o.colour[3] == 0);
        // A new tween on the same node replaces the old one.
        let mut h = Hud::default();
        h.start_tween(Tween::new(5, [0.0, 0.0], [10.0, 0.0], FLY_IN, [128; 4], [128; 4]));
        h.start_tween(Tween::new(5, [0.0, 0.0], [20.0, 0.0], FLY_IN, [128; 4], [128; 4]));
        assert_eq!(h.tweens.len(), 1);
    }

    #[test]
    fn portrait_swing() {
        // Section 12: side 1 (Tor to Roberta) ends with Tor at -30 degrees and scale near 0.48,
        // Roberta at 150 degrees; then a 2 s hold.
        let mut w = Swing::default();
        w.start(1, true, false, true);
        assert!(w.active && w.available == [true, true] && w.hold == 120);
        let placed = (0..40).filter(|_| w.tick()).count();
        assert!((31..=33).contains(&placed), "{placed}");
        assert!((w.a - (2.617993 + 3.141593)).abs() < 1e-5 && (w.b - 0.4833).abs() < 0.01);
        let p = w.placement(56, (28, 32), [(28, 29), (29, 32)]);
        assert!(p[1].2 > 0.99 && p[0].0 > p[1].0);
        // A refused request: no swing, the target dimmed, a 4 s hold.
        let mut r = Swing::default();
        r.start(0, false, false, true);
        assert_eq!((r.step, r.available, r.hold), (0.0, [false, true], 240));
        assert!((0..240).all(|_| !r.tick()) && !r.active);
    }

    #[test]
    fn dpad_and_journal_icons() {
        // Section 9: full alpha for 210 ticks after L3, then down to 32.
        let mut h = Hud { d: 240, ..Default::default() };
        assert_eq!(h.dpad_alpha(), 128);
        h.d = 15;
        assert_eq!(h.dpad_alpha(), 80);
        h.d = 0;
        assert_eq!(h.dpad_alpha(), 32);
        // Section 8: phase 0 gives P(0.25) = 1 (alpha 128); the flag's ticks advance the phase.
        h.notify_journal();
        assert_eq!(h.journal_alpha(), 128);
        h.tick_icons();
        assert!((h.journal_phase - 0.15).abs() < 1e-6 && h.journal_alpha() == 127);
        // The spec's vector: tick 2 gives 125; ticks 17 to 25 give 11, 6, 3, 1, 0, 1, 3, 7, 11.
        let seq: Vec<u8> = (2..=25).map(|_| { h.tick_icons(); h.journal_alpha() }).collect();
        assert_eq!(seq[0], 125);
        assert_eq!(&seq[15..], &[11, 6, 3, 1, 0, 1, 3, 7, 11], "{seq:?}");
    }

    const MW: MonsterWords = MonsterWords { divisor: 1.5, max: 250, min: 64, margin: 24, cap: -5, plate: -5 };

    #[test]
    fn monster_bar_widths_and_timer() {
        // Section 10.3 examples.
        let mut b = MonsterBar::default();
        b.arm(1, "", 0, 150, 150, &MW);
        assert_eq!((b.t, b.frame, b.fill), (600, 101, 101));
        b.arm(1, "", 0, 60, 60, &MW);
        assert_eq!(b.frame, 64);
        b.arm(1, "", 0, 600, 600, &MW);
        assert_eq!(b.frame, 250);
        b.arm(1, "Spyder", 60, 60, 60, &MW);
        assert_eq!(b.frame, 84);
        // A kill: the cut to 60 on the next tick, the 1-pixel fill, hidden after 60 more.
        b.arm(2, "", 0, 16, 16, &MW);
        b.tick(0, 16, &MW);
        assert_eq!((b.t, b.fill), (60, 1));
        for _ in 0..60 {
            b.tick(0, 16, &MW);
        }
        assert_eq!(b.t, 0);
    }

    const W: Words = Words { half: 20.0, red: [200, 0, 0, 128], green: [0, 200, 0, 128], cap: -9, inset: 6, base: (150, 90), step: (25, 15) };

    #[test]
    fn widths_and_layout() {
        // Health maximum 150 gives L = 100; pool maximum 90 gives L = 60.
        assert_eq!((width(150), width(90)), (100, 60));
        let b = Hud::bar(150, 75, 150, 25, &W);
        assert_eq!(b, Bar { middle: 94, cap_x: 97, fill: 50, dividers: 0 });
        assert_eq!(Hud::bar(200, 200, 150, 25, &W).dividers, 2);
        assert_eq!((alpha(-1), alpha(30), alpha(29), alpha(1)), (128, 128, 123, 4));
    }

    #[test]
    fn change_shows_bars_then_fades() {
        let mut h = Hud::default();
        let v = Values { hp: 150, hp_max: 150, mp: 90, mp_max: 90, poisoned: false };
        h.tick(v, false, &W);
        assert!(h.bars_drawn() && h.health_drawn() && h.pool_drawn(&v), "the first update after the reset");
        assert_eq!(h.c, 239, "a change counted once: C shows 239");
        let mut ticks = 1;
        while h.bars_drawn() {
            h.tick(v, false, &W);
            ticks += 1;
        }
        assert_eq!(ticks, 240, "hidden 240 ticks after the last re-arm");
        // A health loss re-arms and starts the red pulse (peak after 20 ticks, 40 in all).
        let hit = Values { hp: 120, ..v };
        h.tick(hit, false, &W);
        assert!(h.bars_drawn() && h.tint != [128; 4]);
        let mut peak = h.tint;
        let mut n = 1;
        while h.tint != [128; 4] {
            h.tick(hit, false, &W);
            if h.tint[1] < peak[1] {
                peak = h.tint;
            }
            n += 1;
        }
        assert_eq!(peak, [200, 0, 0, 128]);
        assert!((38..=41).contains(&n), "{n}");
    }

    #[test]
    fn mote_word_rearms() {
        // SPEC-0023 section 4: word 2 G2, word 1 G4, word 0 G3; C, G0 and G1 untouched.
        let mut h = Hud::default();
        h.rearm_word(2);
        assert_eq!((h.g, h.c, h.g0, h.g1), ([240, 0, 0], -1, 0, 0));
        h.rearm_word(1);
        h.rearm_word(0);
        assert_eq!(h.g, [240; 3]);
    }

    #[test]
    fn panel_timers_fade_and_rearm() {
        let w = Words { half: 20.0, red: [200, 0, 0, 128], green: [0, 200, 0, 128], cap: -9, inset: 6, base: (150, 90), step: (25, 15) };
        let v = Values { hp: 150, hp_max: 150, mp: 90, mp_max: 90, poisoned: false };
        let mut h = Hud::default();
        h.tick(v, false, &w);
        assert_eq!(h.g, [0; 3]);
        // L3: every group at 240; full alpha for 210 ticks, then the fade, hidden at 0.
        h.rearm_all();
        for _ in 0..215 {
            h.tick(v, false, &w);
        }
        assert_eq!((h.g, h.panel_alpha), ([25; 3], [110; 4]), "pushed at 26 before the decrement");
        for _ in 0..25 {
            h.tick(v, false, &w);
        }
        assert_eq!(h.g, [0; 3]);
        assert_eq!(h.panel_alpha[1], 4);
        // A quick item re-arms G0, G1 and C only; the pause page clears them all.
        h.rearm_quick();
        assert_eq!((h.g0, h.g1, h.c, h.g), (240, 240, 240, [0; 3]));
        h.hide_all();
        assert_eq!((h.g0, h.g1, h.c), (0, 0, 0));
    }
}
