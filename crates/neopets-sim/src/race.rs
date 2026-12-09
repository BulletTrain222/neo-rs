//! Whinny races: a built-in mod (the user's request of 2026-12-09), not part of the original game.
//!
//! Six Whinnies run one lap of a track. Every race draws each runner's pace again from the game's
//! random stream, so the winner and the last change from race to race: a base pace near the
//! nominal one, and two or three surges or fades at drawn points of the lap, so the lead can change
//! hands. The player bets a fixed stake on one runner to win (1st), place (1st or 2nd) or show (1st
//! to 3rd). The house keeps about a fifth on average.
//!
//! The track's shape, the Whinnies, the camera and the betting screen are the app's (neopets-app
//! `play/race.rs`, `race_view.rs`); this file holds the numbers: paces, distances run, the finish
//! order and the payouts. Distances are along the track's centre line, in world units; time is in
//! ticks (60 a second).

use crate::rng::Rng;

/// Runners in a race.
pub const RUNNERS: usize = 6;
/// The fixed bet, in Neopoints.
pub const STAKE: i32 = 50;
/// Ticks a second.
pub const TICKS: f32 = 60.0;
/// The nominal runner's time for the lap, in seconds.
pub const TARGET_SECONDS: f32 = 52.0;
/// Every runner finishes between these, in seconds (the tests hold every race to it).
pub const FASTEST: f32 = 45.0;
pub const SLOWEST: f32 = 60.0;
/// A runner's base pace, drawn in this band around the nominal pace.
const BASE: (f32, f32) = (0.93, 1.07);
/// Surges and fades: how many a runner gets, where they may start (fractions of the lap), how
/// long they last (fractions of the lap) and how strong they are at their peak.
const SURGES: (i32, i32) = (2, 3);
const SURGE_AT: (f32, f32) = (0.05, 0.85);
const SURGE_LEN: (f32, f32) = (0.08, 0.2);
const SURGE_MUL: (f32, f32) = (0.88, 1.12);
/// The pace's bounds against the base pace, however the surges stack.
const PACE_BOUNDS: (f32, f32) = (0.82, 1.18);
/// Past the line a runner eases off by this much a tick, and stops below this share of the
/// nominal pace.
const EASE: f32 = 0.975;
const STOP: f32 = 0.12;

/// A bet's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bet {
    /// The runner comes 1st.
    Win,
    /// 1st or 2nd.
    Place,
    /// 1st, 2nd or 3rd.
    Show,
}

impl Bet {
    pub const ALL: [Bet; 3] = [Bet::Win, Bet::Place, Bet::Show];

    pub fn name(self) -> &'static str {
        match self {
            Bet::Win => "Win",
            Bet::Place => "Place",
            Bet::Show => "Show",
        }
    }

    /// How many places pay.
    pub fn places(self) -> usize {
        match self {
            Bet::Win => 1,
            Bet::Place => 2,
            Bet::Show => 3,
        }
    }

    /// What a winning bet gives back, the stake included.
    pub fn pays(self) -> i32 {
        match self {
            Bet::Win => 250,
            Bet::Place => 125,
            Bet::Show => 75,
        }
    }
}

/// Whether a purse can pay the stake.
pub fn can_bet(neopoints: i32) -> bool {
    neopoints >= STAKE
}

/// A surge (`mul` above 1) or fade (below 1): from `at` for `len` (fractions of the lap), rising
/// to `mul` halfway and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surge {
    pub at: f32,
    pub len: f32,
    pub mul: f32,
}

impl Surge {
    /// The factor at lap fraction `f`.
    fn factor(&self, f: f32) -> f32 {
        let t = (f - self.at) / self.len;
        if !(0.0..=1.0).contains(&t) {
            return 1.0;
        }
        1.0 + (self.mul - 1.0) * (std::f32::consts::PI * t).sin()
    }
}

/// One runner's race.
#[derive(Clone, Debug, PartialEq)]
pub struct Runner {
    /// Base pace, units a tick.
    pub base: f32,
    pub surges: Vec<Surge>,
    /// Distance run from the line, units (past the lap's length after the finish).
    pub run: f32,
    /// This tick's speed, units a tick (0 once stopped after the finish).
    pub speed: f32,
    /// The finish, in ticks since the start (fractional: when the line was crossed within its tick).
    pub finish: Option<f32>,
}

/// A race: one lap of `length` units.
#[derive(Clone, Debug, PartialEq)]
pub struct Race {
    pub length: f32,
    /// The nominal pace, units a tick.
    pub nominal: f32,
    pub runners: Vec<Runner>,
    /// Ticks since the start.
    pub ticks: u32,
    /// The finish order so far, first first.
    pub order: Vec<usize>,
}

impl Race {
    /// A new race over a lap of `length` units, every runner's pace drawn from `rng`.
    pub fn new(length: f32, rng: &mut Rng) -> Race {
        let nominal = length / (TARGET_SECONDS * TICKS);
        let runners = (0..RUNNERS)
            .map(|_| {
                let base = nominal * rng.frange(BASE.0, BASE.1);
                let n = rng.range(SURGES.0, SURGES.1);
                let surges = (0..n)
                    .map(|_| Surge { at: rng.frange(SURGE_AT.0, SURGE_AT.1), len: rng.frange(SURGE_LEN.0, SURGE_LEN.1), mul: rng.frange(SURGE_MUL.0, SURGE_MUL.1) })
                    .collect();
                Runner { base, surges, run: 0.0, speed: 0.0, finish: None }
            })
            .collect();
        Race { length, nominal, runners, ticks: 0, order: Vec::new() }
    }

    /// Runner `k`'s pace at distance `run` (before the finish), units a tick.
    pub fn pace(&self, k: usize, run: f32) -> f32 {
        let r = &self.runners[k];
        let f = (run / self.length).clamp(0.0, 1.0);
        let m: f32 = r.surges.iter().map(|s| s.factor(f)).product();
        r.base * m.clamp(PACE_BOUNDS.0, PACE_BOUNDS.1)
    }

    /// One tick: every runner moves on; those crossing the line join the finish order (in the
    /// order they crossed within the tick); past it they ease off and stop.
    pub fn step(&mut self) {
        let t0 = self.ticks as f32;
        self.ticks += 1;
        let mut crossed: Vec<(f32, usize)> = Vec::new();
        for k in 0..self.runners.len() {
            let before = self.runners[k].run;
            if self.runners[k].finish.is_none() {
                let v = self.pace(k, before);
                let r = &mut self.runners[k];
                r.speed = v;
                r.run = before + v;
                if r.run >= self.length {
                    let at = t0 + (self.length - before) / v;
                    r.finish = Some(at);
                    crossed.push((at, k));
                }
            } else {
                let stop = STOP * self.nominal;
                let r = &mut self.runners[k];
                r.speed = if r.speed * EASE < stop { 0.0 } else { r.speed * EASE };
                r.run += r.speed;
            }
        }
        crossed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        self.order.extend(crossed.into_iter().map(|(_, k)| k));
    }

    /// Every runner over the line.
    pub fn finished(&self) -> bool {
        self.order.len() == self.runners.len()
    }

    /// Every runner over the line and stopped.
    pub fn settled(&self) -> bool {
        self.finished() && self.runners.iter().all(|r| r.speed == 0.0)
    }

    /// The runners from first to last: those over the line in finish order, then the rest by
    /// distance run (the lower index first on a tie).
    pub fn standings(&self) -> Vec<usize> {
        let mut rest: Vec<usize> = (0..self.runners.len()).filter(|k| !self.order.contains(k)).collect();
        rest.sort_by(|&a, &b| self.runners[b].run.total_cmp(&self.runners[a].run).then(a.cmp(&b)));
        self.order.iter().copied().chain(rest).collect()
    }

    /// The runner in front.
    pub fn leader(&self) -> usize {
        self.standings()[0]
    }

    /// Runner `k`'s finishing place (0 is 1st), once over the line.
    pub fn place(&self, k: usize) -> Option<usize> {
        self.order.iter().position(|&o| o == k)
    }

    /// Runner `k`'s time for the lap, in seconds, once over the line.
    pub fn seconds(&self, k: usize) -> Option<f32> {
        self.runners[k].finish.map(|t| t / TICKS)
    }

    /// What a bet of `bet` on runner `pick` gives back once the race is over (0 for a lost bet).
    pub fn payout(&self, pick: usize, bet: Bet) -> i32 {
        match self.place(pick) {
            Some(p) if p < bet.places() => bet.pays(),
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_out(race: &mut Race) {
        for _ in 0..(SLOWEST * TICKS * 2.0) as u32 {
            race.step();
            if race.settled() {
                return;
            }
        }
        panic!("the race never settled");
    }

    #[test]
    fn every_finish_lands_between_45_and_60_seconds() {
        let mut rng = Rng::seeded(1);
        for _ in 0..500 {
            let mut race = Race::new(500.0, &mut rng);
            run_out(&mut race);
            for k in 0..RUNNERS {
                let s = race.seconds(k).unwrap();
                assert!((FASTEST..=SLOWEST).contains(&s), "runner {k} took {s} s");
            }
            assert_eq!(race.order.len(), RUNNERS);
        }
    }

    #[test]
    fn every_runner_wins_its_share() {
        let mut rng = Rng::seeded(7);
        let mut wins = [0u32; RUNNERS];
        let mut lasts = [0u32; RUNNERS];
        let races = 3000;
        for _ in 0..races {
            let mut race = Race::new(500.0, &mut rng);
            run_out(&mut race);
            wins[race.order[0]] += 1;
            lasts[race.order[RUNNERS - 1]] += 1;
        }
        for k in 0..RUNNERS {
            let w = wins[k] as f32 / races as f32;
            let l = lasts[k] as f32 / races as f32;
            assert!((0.10..=0.25).contains(&w), "runner {k} won {w}");
            assert!((0.10..=0.25).contains(&l), "runner {k} came last {l}");
        }
    }

    #[test]
    fn paces_are_drawn_again_each_race_and_the_seed_repeats_them() {
        let mut rng = Rng::seeded(3);
        let a = Race::new(500.0, &mut rng);
        let b = Race::new(500.0, &mut rng);
        assert_ne!(a.runners, b.runners);
        let mut again = Rng::seeded(3);
        assert_eq!(Race::new(500.0, &mut again), a);
    }

    #[test]
    fn the_lead_changes_hands_in_some_races() {
        let mut rng = Rng::seeded(11);
        let mut changed = 0;
        for _ in 0..200 {
            let mut race = Race::new(500.0, &mut rng);
            let mut leaders = Vec::new();
            while !race.finished() {
                race.step();
                if race.ticks % 60 == 0 && race.ticks > 5 * 60 {
                    leaders.push(race.leader());
                }
            }
            leaders.dedup();
            if leaders.len() > 1 {
                changed += 1;
            }
        }
        assert!(changed > 50, "the lead changed in {changed} of 200 races");
    }

    #[test]
    fn standings_follow_the_finish_then_the_distance() {
        let mut rng = Rng::seeded(5);
        let mut race = Race::new(500.0, &mut rng);
        for _ in 0..600 {
            race.step();
        }
        let s = race.standings();
        assert_eq!(s.len(), RUNNERS);
        assert!(s.windows(2).all(|w| race.runners[w[0]].run >= race.runners[w[1]].run));
        assert_eq!(race.leader(), s[0]);
        run_out(&mut race);
        assert_eq!(race.standings(), race.order);
    }

    #[test]
    fn payouts_follow_win_place_and_show() {
        let mut rng = Rng::seeded(9);
        let mut race = Race::new(500.0, &mut rng);
        run_out(&mut race);
        let o = race.order.clone();
        assert_eq!(race.payout(o[0], Bet::Win), 250);
        assert_eq!(race.payout(o[0], Bet::Place), 125);
        assert_eq!(race.payout(o[0], Bet::Show), 75);
        assert_eq!(race.payout(o[1], Bet::Win), 0);
        assert_eq!(race.payout(o[1], Bet::Place), 125);
        assert_eq!(race.payout(o[2], Bet::Place), 0);
        assert_eq!(race.payout(o[2], Bet::Show), 75);
        assert_eq!(race.payout(o[3], Bet::Show), 0);
        assert_eq!(race.payout(o[5], Bet::Win), 0);
    }

    #[test]
    fn the_stake_needs_fifty_neopoints() {
        assert!(!can_bet(49));
        assert!(can_bet(STAKE));
        assert!(can_bet(10_000));
    }

    #[test]
    fn the_house_keeps_about_a_fifth() {
        // Every runner is as likely to come in any place, so a bet's return is its payout times
        // the share of places that pay.
        for bet in Bet::ALL {
            let back = bet.pays() as f32 * bet.places() as f32 / RUNNERS as f32;
            let share = back / STAKE as f32;
            assert!((0.7..0.9).contains(&share), "{} gives back {share}", bet.name());
        }
    }
}
