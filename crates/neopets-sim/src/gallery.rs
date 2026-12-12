//! The Crokabek Shoot: a minigame of this build's own (the user's request of 2026-12-12), not part of
//! the original game. It stands in the Whinny racetrack world (a built-in mod), in a clearing against
//! the cliff, in the manner of the light-gun bird shoots: Roberta shoots Crokabeks and Swamp
//! Crokabeks that fly straight along the cliff, to the left or to the right as the player sees them,
//! one or two at a time, each at its own speed.
//!
//! A round is ten birds. Each flight (one or two birds) gives three shots; a bird that reaches the
//! far side of the wall gets away. Enough hits pass the round (6 of 10 at first, up to 9), and each
//! round's birds fly faster. A miss of the mark ends the game; the score pays Neopoints.
//!
//! The wall, the birds' models, the aim, Roberta's shots and the hits are the app's (neopets-app
//! `play/gallery.rs`); this file holds the rules: rounds, flights, speeds, shots, scores and the fall
//! of a bird that was hit. Positions are along the birds' line (`along`, 0 the middle, + to the
//! player's right) and the height above the ground; time is in ticks (60 a second).

use crate::rng::Rng;

/// Ticks a second.
pub const TICKS: f32 = 60.0;
/// Birds in a round.
pub const ROUND_BIRDS: usize = 10;
/// Shots for each flight.
pub const SHOTS: u8 = 3;
/// How long "Round N" shows before the first flight, the gap between flights, and how long a round's
/// result shows.
pub const READY_TICKS: u32 = 120;
pub const GAP_TICKS: u32 = 45;
pub const END_TICKS: u32 = 210;
/// A bird that was hit hangs still for `FREEZE` ticks, then falls with `GRAVITY` (units a second
/// squared); the app takes it away when it meets the ground or after `FALL_TICKS`.
pub const FREEZE: u32 = 14;
pub const GRAVITY: f32 = 34.0;
pub const FALL_TICKS: u32 = 110;
/// Points for a perfect round (all ten hit).
pub const PERFECT: u32 = 1000;
/// The score's Neopoints: one for each `POINTS_PER_NP` points.
pub const POINTS_PER_NP: u32 = 20;
/// The share of Swamp Crokabeks among the birds.
const SWAMP_SHARE: f32 = 0.35;
/// How far apart two birds of one flight fly, at least (height).
const PAIR_GAP: f32 = 3.0;

/// The two kinds of bird.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Crokabek,
    Swamp,
}

impl Kind {
    pub fn points(self) -> u32 {
        match self {
            Kind::Crokabek => 100,
            Kind::Swamp => 150,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Crokabek => "Crokabek",
            Kind::Swamp => "Swamp Crokabek",
        }
    }
}

/// Where a bird stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fate {
    Flying,
    /// Hit this many ticks ago.
    Hit(u32),
    /// Past the wall's far end, or fallen and gone.
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bird {
    pub kind: Kind,
    /// Along the line, from the middle; +1 or -1, the way it flies.
    pub along: f32,
    pub dir: f32,
    /// Its height above the ground, while it flies.
    pub height: f32,
    /// Units a second.
    pub speed: f32,
    pub fate: Fate,
    /// Its place among the round's ten (`Gallery::marks`).
    pub mark: usize,
}

impl Bird {
    /// How far below its flying height a hit bird has fallen.
    pub fn drop(&self) -> f32 {
        match self.fate {
            Fate::Hit(t) => fall(t),
            _ => 0.0,
        }
    }
}

/// How far a bird hit `t` ticks ago has fallen.
pub fn fall(t: u32) -> f32 {
    let s = t.saturating_sub(FREEZE) as f32 / TICKS;
    0.5 * GRAVITY * s * s
}

/// Where the game stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// "Round N" shows.
    Ready,
    /// Birds fly.
    Flight,
    /// Between flights.
    Gap,
    /// The round's result shows.
    End { passed: bool },
    /// Over: the app pays and closes.
    Over,
}

/// What happened on a step, for the app's banners and sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Round(u32),
    /// A flight of this many birds set off.
    Flight(usize),
    /// A bird got away.
    Away(Kind),
    /// The round's result: hits, needed, and whether all ten were hit.
    End { hits: usize, need: usize, perfect: bool },
    Over,
}

/// Hits needed to pass round `r` (1 is the first).
pub fn need(r: u32) -> usize {
    match r {
        0..=2 => 6,
        3..=4 => 7,
        5..=6 => 8,
        _ => 9,
    }
}

/// The band a bird's speed is drawn from in round `r`, units a second: 6 to 11 in the first round,
/// faster each round, up to 18 to 28.
pub fn speeds(r: u32) -> (f32, f32) {
    let k = r.saturating_sub(1) as f32;
    ((6.0 + 1.3 * k).min(18.0), (11.0 + 2.0 * k).min(28.0))
}

/// The chance of two birds in a flight in round `r`.
pub fn pair_chance(r: u32) -> f32 {
    (0.25 + 0.1 * r.saturating_sub(1) as f32).min(0.7)
}

/// The Neopoints a score pays.
pub fn prize(score: u32) -> i32 {
    (score / POINTS_PER_NP) as i32
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gallery {
    pub round: u32,
    pub score: u32,
    /// The round's birds so far: hit or not.
    pub marks: Vec<bool>,
    /// The flight in the air (and hit birds still falling).
    pub birds: Vec<Bird>,
    pub shots: u8,
    pub phase: Phase,
    pub clock: u32,
    /// The line's half length (a bird starts and ends there, out of sight) and the heights birds fly at.
    pub half: f32,
    pub heights: (f32, f32),
}

impl Gallery {
    pub fn new(half: f32, heights: (f32, f32)) -> Gallery {
        Gallery { round: 1, score: 0, marks: Vec::new(), birds: Vec::new(), shots: 0, phase: Phase::Ready, clock: 0, half, heights }
    }

    pub fn hits(&self) -> usize {
        self.marks.iter().filter(|&&m| m).count()
    }

    /// Whether a shot may be fired: in a flight, with a shot left and a bird flying.
    pub fn can_fire(&self) -> bool {
        self.phase == Phase::Flight && self.shots > 0 && self.birds.iter().any(|b| b.fate == Fate::Flying)
    }

    /// A shot fired: one fewer. Returns whether it could be.
    pub fn fire(&mut self) -> bool {
        if !self.can_fire() {
            return false;
        }
        self.shots -= 1;
        true
    }

    /// Bird `k` hit: it falls, its mark is set and its points are added. Returns the points (0 if it
    /// wasn't flying).
    pub fn hit(&mut self, k: usize) -> u32 {
        let Some(b) = self.birds.get_mut(k).filter(|b| b.fate == Fate::Flying) else { return 0 };
        b.fate = Fate::Hit(0);
        if let Some(m) = self.marks.get_mut(b.mark) {
            *m = true;
        }
        let p = b.kind.points();
        self.score += p;
        p
    }

    /// A flight sets off: one or two birds (no more than the round has left), each of a drawn kind,
    /// side, height and speed, from the line's end it flies away from.
    fn launch(&mut self, rng: &mut Rng) -> usize {
        let left = ROUND_BIRDS - self.marks.len();
        let n = if left >= 2 && rng.frange(0.0, 1.0) < pair_chance(self.round) { 2 } else { 1 };
        let (lo, hi) = speeds(self.round);
        self.birds.clear();
        for _ in 0..n {
            let kind = if rng.frange(0.0, 1.0) < SWAMP_SHARE { Kind::Swamp } else { Kind::Crokabek };
            let dir = if rng.index(2) == 0 { 1.0 } else { -1.0 };
            // Two birds keep apart in height (a few draws; the last is kept).
            let mut height = rng.frange(self.heights.0, self.heights.1);
            for _ in 0..6 {
                if self.birds.iter().all(|b| (b.height - height).abs() >= PAIR_GAP) {
                    break;
                }
                height = rng.frange(self.heights.0, self.heights.1);
            }
            let speed = rng.frange(lo, hi);
            self.birds.push(Bird { kind, along: -dir * self.half, dir, height, speed, fate: Fate::Flying, mark: self.marks.len() });
            self.marks.push(false);
        }
        self.shots = SHOTS;
        n
    }

    /// One tick.
    pub fn step(&mut self, rng: &mut Rng) -> Vec<Event> {
        let mut ev = Vec::new();
        self.clock += 1;
        match self.phase {
            Phase::Ready => {
                if self.clock == 1 {
                    ev.push(Event::Round(self.round));
                }
                if self.clock >= READY_TICKS {
                    self.phase = Phase::Gap;
                    self.clock = GAP_TICKS;
                }
            }
            Phase::Gap => {
                if self.clock >= GAP_TICKS {
                    self.clock = 0;
                    if self.marks.len() < ROUND_BIRDS {
                        let n = self.launch(rng);
                        self.phase = Phase::Flight;
                        ev.push(Event::Flight(n));
                    } else {
                        let (hits, need) = (self.hits(), need(self.round));
                        let perfect = hits == ROUND_BIRDS;
                        if perfect {
                            self.score += PERFECT;
                        }
                        self.phase = Phase::End { passed: hits >= need };
                        ev.push(Event::End { hits, need, perfect });
                    }
                }
            }
            Phase::Flight => {
                for b in &mut self.birds {
                    match b.fate {
                        Fate::Flying => {
                            b.along += b.dir * b.speed / TICKS;
                            if b.along * b.dir > self.half {
                                b.fate = Fate::Gone;
                                ev.push(Event::Away(b.kind));
                            }
                        }
                        Fate::Hit(t) if t + 1 >= FALL_TICKS => b.fate = Fate::Gone,
                        Fate::Hit(t) => b.fate = Fate::Hit(t + 1),
                        Fate::Gone => {}
                    }
                }
                if self.birds.iter().all(|b| b.fate == Fate::Gone) {
                    self.birds.clear();
                    self.phase = Phase::Gap;
                    self.clock = 0;
                }
            }
            Phase::End { passed } => {
                if self.clock >= END_TICKS {
                    self.clock = 0;
                    if passed {
                        self.round += 1;
                        self.marks.clear();
                        self.phase = Phase::Ready;
                    } else {
                        self.phase = Phase::Over;
                        ev.push(Event::Over);
                    }
                }
            }
            Phase::Over => {}
        }
        ev
    }

    /// A hit bird that has met the ground (the app's test) is taken away.
    pub fn landed(&mut self, k: usize) {
        if let Some(b) = self.birds.get_mut(k).filter(|b| matches!(b.fate, Fate::Hit(_))) {
            b.fate = Fate::Gone;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_until(g: &mut Gallery, rng: &mut Rng, done: impl Fn(&Gallery) -> bool, most: u32) -> Vec<Event> {
        let mut all = Vec::new();
        for _ in 0..most {
            all.extend(g.step(rng));
            if done(g) {
                break;
            }
        }
        all
    }

    #[test]
    fn a_round_is_ten_birds_in_flights_of_one_or_two() {
        let mut rng = Rng::seeded(7);
        let mut g = Gallery::new(36.0, (3.5, 15.0));
        let ev = run_until(&mut g, &mut rng, |g| matches!(g.phase, Phase::End { .. }), 60 * 600);
        assert_eq!(ev.first(), Some(&Event::Round(1)));
        let flights: Vec<usize> = ev.iter().filter_map(|e| if let Event::Flight(n) = e { Some(*n) } else { None }).collect();
        assert_eq!(flights.iter().sum::<usize>(), ROUND_BIRDS);
        assert!(flights.iter().all(|&n| n == 1 || n == 2));
        // No shot was fired: every bird got away, and the round is failed.
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Away(_))).count(), ROUND_BIRDS);
        assert_eq!(g.phase, Phase::End { passed: false });
        let ev = run_until(&mut g, &mut rng, |g| g.phase == Phase::Over, END_TICKS + 5);
        assert_eq!(ev, vec![Event::Over]);
    }

    #[test]
    fn birds_fly_straight_across_at_their_own_speed_within_the_rounds_band() {
        let mut rng = Rng::seeded(11);
        let mut g = Gallery::new(36.0, (3.5, 15.0));
        run_until(&mut g, &mut rng, |g| g.phase == Phase::Flight, 1000);
        let b = g.birds[0];
        assert_eq!(b.along, -b.dir * 36.0);
        let (lo, hi) = speeds(1);
        assert!(b.speed >= lo && b.speed <= hi && (3.5..=15.0).contains(&b.height));
        g.step(&mut rng);
        let c = g.birds[0];
        assert!((c.along - b.along - b.dir * b.speed / TICKS).abs() < 1e-4);
        assert_eq!((c.height, c.speed), (b.height, b.speed));
        // Later rounds are faster.
        assert!(speeds(5).0 > speeds(1).0 && speeds(5).1 > speeds(1).1);
    }

    #[test]
    fn three_shots_a_flight_and_hits_score_and_fall() {
        let mut rng = Rng::seeded(3);
        let mut g = Gallery::new(36.0, (3.5, 15.0));
        assert!(!g.fire());
        run_until(&mut g, &mut rng, |g| g.phase == Phase::Flight, 1000);
        assert_eq!(g.shots, SHOTS);
        assert!(g.fire() && g.fire() && g.fire());
        assert!(!g.fire());
        let kind = g.birds[0].kind;
        assert_eq!(g.hit(0), kind.points());
        assert_eq!(g.hit(0), 0);
        assert_eq!(g.score, kind.points());
        assert!(g.marks[0]);
        // It hangs, then falls faster and faster.
        assert_eq!(fall(FREEZE), 0.0);
        assert!(fall(FREEZE + 30) > 0.0 && fall(FREEZE + 60) > 3.0 * fall(FREEZE + 30));
        g.landed(0);
        assert_eq!(g.birds[0].fate, Fate::Gone);
    }

    #[test]
    fn enough_hits_pass_the_round_and_a_perfect_round_adds_its_points() {
        let mut rng = Rng::seeded(5);
        let mut g = Gallery::new(36.0, (3.5, 15.0));
        // Hit every bird as it sets off.
        for _ in 0..60 * 600 {
            g.step(&mut rng);
            if g.phase == Phase::Flight {
                for k in 0..g.birds.len() {
                    g.hit(k);
                }
            }
            if matches!(g.phase, Phase::End { .. }) {
                break;
            }
        }
        assert_eq!(g.phase, Phase::End { passed: true });
        assert_eq!(g.hits(), ROUND_BIRDS);
        assert!(g.score >= ROUND_BIRDS as u32 * 100 + PERFECT);
        run_until(&mut g, &mut rng, |g| g.phase == Phase::Ready, END_TICKS + 5);
        assert_eq!((g.round, g.marks.len()), (2, 0));
        assert_eq!(prize(1000), 50);
    }

    #[test]
    fn the_needed_hits_rise_and_two_birds_keep_apart() {
        assert_eq!([need(1), need(3), need(5), need(9)], [6, 7, 8, 9]);
        let mut rng = Rng::seeded(19);
        let (mut pairs, mut apart) = (0, 0);
        for _ in 0..200 {
            let mut g = Gallery::new(36.0, (3.5, 15.0));
            g.round = 6;
            g.launch(&mut rng);
            if g.birds.len() == 2 {
                pairs += 1;
                apart += ((g.birds[0].height - g.birds[1].height).abs() >= PAIR_GAP) as u32;
            }
        }
        // Round 6 draws a pair about three times in five; nearly all keep apart (the draws are few).
        assert!(pairs > 80, "{pairs}");
        assert!(apart * 100 >= pairs * 97, "{apart} of {pairs}");
    }
}
