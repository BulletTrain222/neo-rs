//! The proximity fuse (SPEC-0048, type-40 kind 3; the Baggus records of SPEC-0030 row 64): a
//! fuse shows stages 0 to 2 of the shared 32 stage models; a hero who comes inside the ring
//! (squared distance below 180.0) moving faster than a slow walk starts its countdown T, which
//! shows stages 3 to 5, flickers red from 2.8 s and shows stages 6 to 30 from 7.0 s, when the
//! second timer U starts; the fuse fires when U passes 0.3 s, or at once when the hero comes
//! within a squared distance of 7.0. A fired fuse shows stage 31 and is disarmed.

/// The squared distances and times of the rules (code constants).
pub const FIRE_NEAR: f32 = 7.0;
pub const RING: f32 = 180.0;
pub const FLICKER: f32 = 2.8;
pub const SECOND: f32 = 7.0;
pub const FIRE_AFTER: f32 = 0.3;

/// One live fuse slot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fuse {
    pub position: [f32; 3],
    /// The stages shown, an inclusive range (all others hidden).
    pub shown: (u8, u8),
    pub armed: bool,
    /// The countdown T and the second timer U, in seconds, and whether T has started.
    pub t: f32,
    pub u: f32,
    pub started: bool,
    /// The flicker value the stage draw adds to the red component (0 when not flickering).
    pub shake: f32,
}

impl Fuse {
    /// A source entry's fuse at its placed position: stages 0 to 2, live and armed.
    pub fn new(position: [f32; 3]) -> Self {
        Self { position, shown: (0, 2), armed: true, t: 0.0, u: 0.0, started: false, shake: 0.0 }
    }

    /// Whether stage k is drawn.
    pub fn stage_shown(&self, k: usize) -> bool {
        (self.shown.0 as usize..=self.shown.1 as usize).contains(&k)
    }

    /// One world tick (steps 1 to 6): `d2` the squared 3-D distance to the hero, `hero_state`
    /// the hero's action state, `dt` the tick word. True when the fuse fires this tick.
    pub fn tick(&mut self, d2: f32, hero_state: u8, dt: f32) -> bool {
        if !self.armed {
            return false;
        }
        if d2 < FIRE_NEAR {
            return true;
        }
        // Standing (1), slow walking (2) and sneaking (22, 39, 40) do not count.
        let moving = !matches!(hero_state, 1 | 2 | 22 | 39 | 40);
        if d2 >= RING {
            // Outside the ring: T back to 0 and stages 0 to 2 shown again, only while U is not
            // above 0 (a fuse whose second timer runs keeps counting U below).
            if self.u <= 0.0 {
                self.t = 0.0;
                if self.started {
                    self.started = false;
                    self.shown = (0, 2);
                    self.shake = 0.0;
                }
            }
        } else {
            // A countdown that has started goes on whatever the hero does while U is 0; once U
            // is above 0 it goes on only on ticks the hero counts.
            let count = if self.u > 0.0 { moving } else { self.started || moving };
            if count {
                if !self.started {
                    self.started = true;
                    self.shown = (3, 5);
                }
                self.t += dt;
                self.shake = if self.t > FLICKER {
                    let x = 5.0 * self.t;
                    if (x.floor() as i64) % 2 == 0 { (0.5 * (std::f32::consts::TAU * x.fract()).sin()).max(0.0) } else { 0.0 }
                } else {
                    0.0
                };
                if self.t > SECOND {
                    self.shown = (6, 30);
                    self.u += dt;
                }
            } else {
                self.shake = 0.0;
            }
        }
        // The second addition, on every tick U is above 0, and the fire test.
        if self.u > 0.0 {
            self.u += dt;
        }
        self.u > FIRE_AFTER
    }

    /// The fire: stage 31 shown, T cleared, disarmed (the effect, cue 178, the break and item
    /// 145 are the host's).
    pub fn fire(&mut self) {
        self.shown = (31, 31);
        self.t = 0.0;
        self.u = 0.0;
        self.shake = 0.0;
        self.armed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn standing_never_starts_and_running_counts_down() {
        let mut f = Fuse::new([0.0; 3]);
        for _ in 0..600 {
            assert!(!f.tick(100.0, 1, DT));
        }
        assert!(!f.started && f.shown == (0, 2));
        // A running hero (state 4) inside the ring starts it: stages 3 to 5.
        assert!(!f.tick(100.0, 4, DT));
        assert_eq!(f.shown, (3, 5));
        // Once started it goes on even standing, until T passes 7.0: stages 6 to 30, then U
        // gains 2 dt a tick and the fuse fires after 9 or 10 more ticks.
        let mut n = 1;
        while f.t <= SECOND {
            assert!(!f.tick(100.0, 1, DT));
            n += 1;
        }
        assert!(n >= 420 && f.shown == (6, 30));
        // The hero keeps running: U gains 2 dt a tick.
        let mut more = 0;
        while !f.tick(100.0, 4, DT) {
            more += 1;
            assert!(more < 40);
        }
        // About 9 to 10 ticks from the tick T passed 7.0 (that tick and this loop's firing one
        // included); single-precision sums can land the ninth just above 0.3.
        assert!((7..=9).contains(&more), "{more}");
    }

    #[test]
    fn leaving_the_ring_resets_and_near_fires() {
        let mut f = Fuse::new([0.0; 3]);
        f.tick(100.0, 4, DT);
        f.tick(100.0, 4, DT);
        f.tick(200.0, 4, DT);
        assert!(!f.started && f.t == 0.0 && f.shown == (0, 2));
        assert!(f.tick(6.0, 1, DT));
        f.fire();
        assert!(!f.armed && f.shown == (31, 31) && !f.tick(6.0, 4, DT));
    }

    #[test]
    fn standing_after_the_second_timer_slows_it() {
        // Once U is above 0, a standing hero stops T and U gains dt once a tick: about 17 more
        // ticks instead of 9 or 10.
        let mut f = Fuse::new([0.0; 3]);
        while f.u <= 0.0 {
            f.tick(100.0, 4, DT);
        }
        let mut more = 0;
        while !f.tick(100.0, 1, DT) {
            more += 1;
        }
        assert!((15..=18).contains(&more), "{more}");
    }
}
