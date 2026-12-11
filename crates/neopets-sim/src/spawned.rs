//! Things that come and go (docs/EDITOR-ROADMAP.md part 89; this build's own, for the minigames anyone can make: the
//! game's own minigames are fixed code and have nothing like it, so nothing here is the original's).
//!
//! An event's `spawn PIECE ...` makes a copy of one of the level's added things (a model, an item, a character, a
//! scenery copy) or effects: a new piece of the world, with an id of its own from `SPAWNED_FIRST` up, that the game
//! brings in, draws and plays as it does the piece it copies. Each copy may have a lifetime, after which it goes, and
//! a mover by rule (`Moves`): it falls with gravity to the ground, bounces, follows a path or points, chases the hero
//! or runs from him, at its speed. This module keeps the copies (`Spawned`) and moves them (`step`); the game puts
//! them in its world and takes them out again (play/spawns.rs).

use crate::level_edit::{MoveRule, Moves, Place};

/// The first id a copy takes (the level's own pieces are below it: `--level-check` says so of one that isn't).
pub const SPAWNED_FIRST: u32 = 3_000_000_000;
/// The most copies in a world at once: a spawn past it takes the oldest away first.
pub const SPAWNED_MOST: usize = 64;
/// One tick, in seconds (the game's 60 a second).
pub const TICK: f32 = 1.0 / 60.0;
/// How fast a falling or bouncing thing gathers speed, units a second each second (this build's own).
pub const FALL_GRAVITY: f32 = 25.0;
/// A chaser stops this near the hero (across): near enough to touch him (part 90: its 2-wide box meets his 1-wide one),
/// not so near that it walks into him and pushes him along.
pub const CHASE_NEAR: f32 = 1.5;
/// A thing that runs from the hero runs while he is within this of it (across), and stands otherwise.
pub const FLEE_NEAR: f32 = 12.0;
/// How far below its place a mover looks for the ground under it, and how far above (a step up).
pub const GROUND_UP: f32 = 0.6;
/// The fastest a bouncer falls (one dropped from high up).
pub const BOUNCE_FALL_MOST: f32 = 60.0;
/// A thing that falls past this height with no ground under it stops there.
pub const FALL_FLOOR: f32 = -500.0;

/// Whether an id is a copy's (made by a spawn) rather than a piece of the level's.
pub fn is_copy(id: u32) -> bool {
    id >= SPAWNED_FIRST
}

/// Where a mover is in its run: a faller's or bouncer's up speed (below 0 falling) and whether it has landed, a
/// follower's next point, a chaser's or runner's height over the ground when it started (kept as it goes), and how
/// near a chaser comes (None: `CHASE_NEAR`; a character's body and the hero's radii, which push each other apart).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoveRun {
    pub vy: f32,
    pub landed: bool,
    pub bounces: u32,
    pub next: usize,
    pub lift: Option<f32>,
    pub near: Option<f32>,
}

/// One copy: its id, the piece it copies, the list it joined (`as LIST`), the ticks it has left (None: until a
/// `despawn`), its mover and where that is in its run, and the visit's tick it came on.
#[derive(Clone, Debug, PartialEq)]
pub struct Spawn {
    pub id: u32,
    pub source: u32,
    pub list: Option<u32>,
    pub left: Option<u32>,
    pub moves: Option<Moves>,
    pub run: MoveRun,
    pub born: u64,
}

/// The copies in a world, oldest first, and the next id to give.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spawned {
    pub things: Vec<Spawn>,
    next: u32,
}

impl Spawned {
    /// A new copy's id: from `SPAWNED_FIRST` up, never one in use.
    pub fn new_id(&mut self) -> u32 {
        loop {
            let id = SPAWNED_FIRST.wrapping_add(self.next);
            self.next = self.next.wrapping_add(1) % (u32::MAX - SPAWNED_FIRST);
            if !self.things.iter().any(|t| t.id == id) {
                return id;
            }
        }
    }

    /// A copy kept: the oldest is taken out (and given back) when more than `SPAWNED_MOST` would stand.
    pub fn add(&mut self, s: Spawn) -> Option<Spawn> {
        self.things.push(s);
        (self.things.len() > SPAWNED_MOST).then(|| self.things.remove(0))
    }

    pub fn get(&self, id: u32) -> Option<&Spawn> {
        self.things.iter().find(|t| t.id == id)
    }

    /// The piece copy `id` copies, if it is one standing.
    pub fn source_of(&self, id: u32) -> Option<u32> {
        self.get(id).map(|t| t.source)
    }

    /// The copies of piece `source` standing.
    pub fn of(&self, source: u32) -> impl Iterator<Item = &Spawn> + '_ {
        self.things.iter().filter(move |t| t.source == source)
    }

    /// Copy `id` taken out.
    pub fn remove(&mut self, id: u32) -> Option<Spawn> {
        let k = self.things.iter().position(|t| t.id == id)?;
        Some(self.things.remove(k))
    }

    /// Every copy taken out (oldest first).
    pub fn clear(&mut self) -> Vec<Spawn> {
        std::mem::take(&mut self.things)
    }

    /// The lifetimes a tick on: the copies whose time has run out, taken out (oldest first).
    pub fn tick(&mut self) -> Vec<Spawn> {
        for t in &mut self.things {
            if let Some(n) = &mut t.left {
                *n = n.saturating_sub(1);
            }
        }
        let (gone, kept): (Vec<Spawn>, Vec<Spawn>) = std::mem::take(&mut self.things).into_iter().partition(|t| t.left == Some(0));
        self.things = kept;
        gone
    }
}

/// The ticks a lifetime of `seconds` lasts (one at least).
pub fn ticks(seconds: f32) -> u32 {
    ((seconds / TICK).round() as u32).max(1)
}

/// A thing's mover a tick on (`TICK`): its place moved by its rule. `hero` is the hero's feet; `way` the points a
/// follower goes through (a path's, in the world, or points'), `looped` whether it goes round them again; `ground`
/// the height of the ground at x, z at or below a height (None: none there). A chaser or runner keeps its height over
/// the ground and doesn't go where there is none; a chaser, runner or follower faces the way it goes.
pub fn step(m: &Moves, run: &mut MoveRun, place: &mut Place, hero: [f32; 3], way: &[[f32; 3]], looped: bool, ground: impl Fn(f32, f32, f32) -> Option<f32>) {
    let at = &mut place.at;
    match &m.rule {
        MoveRule::Fall | MoveRule::Bounce => {
            if run.landed {
                return;
            }
            // A faller falls no faster than its speed; a bouncer's speed is how fast it leaves the ground.
            run.vy = (run.vy - FALL_GRAVITY * TICK).max(-if m.rule == MoveRule::Fall { m.speed } else { BOUNCE_FALL_MOST });
            let y = at[1] + run.vy * TICK;
            let floor = if run.vy <= 0.0 { ground(at[0], at[2], at[1] + GROUND_UP) } else { None };
            match floor {
                Some(g) if y <= g => {
                    at[1] = g;
                    if m.rule == MoveRule::Bounce {
                        run.vy = m.speed;
                        run.bounces += 1;
                    } else {
                        run.vy = 0.0;
                        run.landed = true;
                    }
                }
                _ if y <= FALL_FLOOR => {
                    at[1] = FALL_FLOOR;
                    run.vy = 0.0;
                    run.landed = true;
                }
                _ => at[1] = y,
            }
        }
        MoveRule::Chase | MoveRule::Flee => {
            let (dx, dz) = (hero[0] - at[0], hero[2] - at[2]);
            let d = dx.hypot(dz);
            let here = ground(at[0], at[2], at[1] + GROUND_UP);
            let lift = *run.lift.get_or_insert_with(|| here.map_or(0.0, |g| (at[1] - g).max(0.0)));
            let (ux, uz, go) = if m.rule == MoveRule::Chase {
                let near = run.near.unwrap_or(CHASE_NEAR);
                if d <= near {
                    return;
                }
                (dx / d, dz / d, (m.speed * TICK).min(d - near))
            } else {
                if d >= FLEE_NEAR {
                    return;
                }
                // Right under him: away along its own facing.
                let (ux, uz) = if d > 1e-4 { (-dx / d, -dz / d) } else { (place.turn[0].to_radians().sin(), place.turn[0].to_radians().cos()) };
                (ux, uz, m.speed * TICK)
            };
            let (x, z) = (at[0] + ux * go, at[2] + uz * go);
            // Where there is no ground it doesn't go (off the world's edge, a hole).
            let Some(g) = ground(x, z, at[1] + GROUND_UP).or_else(|| here.is_none().then_some(at[1] - lift)) else { return };
            at[0] = x;
            at[2] = z;
            at[1] = g + lift;
            place.turn[0] = ux.atan2(uz).to_degrees();
        }
        MoveRule::Follow(_) => {
            if way.is_empty() {
                return;
            }
            let mut go = m.speed * TICK;
            // Through as many points as this tick's way reaches.
            for _ in 0..way.len() + 1 {
                if run.next >= way.len() {
                    if looped {
                        run.next = 0;
                    } else {
                        return;
                    }
                }
                let to = way[run.next];
                let d = [to[0] - at[0], to[1] - at[1], to[2] - at[2]];
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if d[0].hypot(d[2]) > 1e-4 {
                    place.turn[0] = d[0].atan2(d[2]).to_degrees();
                }
                if len > go {
                    for k in 0..3 {
                        at[k] += d[k] / len * go;
                    }
                    return;
                }
                *at = to;
                go -= len;
                run.next += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moves(rule: MoveRule, speed: f32) -> Moves {
        Moves { rule, speed }
    }

    fn flat(_: f32, _: f32, _: f32) -> Option<f32> {
        Some(0.0)
    }

    /// A faller gathers speed under gravity up to its speed, lands on the ground and stays.
    #[test]
    fn a_faller_lands_and_stays() {
        let m = moves(MoveRule::Fall, 10.0);
        let mut run = MoveRun::default();
        let mut p = Place { at: [1.0, 12.0, 2.0], ..Place::default() };
        let mut landed_at = None;
        for t in 1..=600 {
            step(&m, &mut run, &mut p, [0.0; 3], &[], false, flat);
            assert!(run.vy >= -10.0 - 1e-4, "never faster than its speed");
            if run.landed && landed_at.is_none() {
                landed_at = Some(t);
            }
        }
        // 12 down: 0.4 s gathering speed to 10 (2 down), then 10 a second: about 1.4 s.
        let t = landed_at.expect("it landed");
        assert!((80..=90).contains(&t), "landed on tick {t}");
        assert_eq!(p.at, [1.0, 0.0, 2.0]);
        // A ledge under it: it lands there, not on the floor below.
        let (mut run, mut p) = (MoveRun::default(), Place { at: [0.0, 9.0, 0.0], ..Place::default() });
        for _ in 0..300 {
            step(&m, &mut run, &mut p, [0.0; 3], &[], false, |_, _, from| Some(if from >= 4.0 { 4.0 } else { 0.0 }));
        }
        assert_eq!(p.at[1], 4.0);
        // No ground at all: it stops at the bottom of the world.
        let (mut run, mut p) = (MoveRun::default(), Place { at: [0.0, 0.0, 0.0], ..Place::default() });
        for _ in 0..6000 {
            step(&moves(MoveRule::Fall, 100.0), &mut run, &mut p, [0.0; 3], &[], false, |_, _, _| None);
        }
        assert!(run.landed && p.at[1] == FALL_FLOOR);
    }

    /// A bouncer leaves the ground at its speed each time it lands, rising speed squared over twice gravity.
    #[test]
    fn a_bouncer_bounces() {
        let m = moves(MoveRule::Bounce, 10.0);
        let mut run = MoveRun::default();
        let mut p = Place { at: [0.0, 1.0, 0.0], ..Place::default() };
        let mut top: f32 = 0.0;
        for _ in 0..600 {
            step(&m, &mut run, &mut p, [0.0; 3], &[], false, flat);
            if run.bounces >= 1 {
                top = top.max(p.at[1]);
            }
            assert!(p.at[1] >= 0.0);
        }
        assert!(run.bounces >= 4 && !run.landed, "{run:?}");
        let want = 10.0 * 10.0 / (2.0 * FALL_GRAVITY);
        assert!((top - want).abs() < 0.3, "it rose {top}, not about {want}");
    }

    /// A chaser goes straight at the hero at its speed, keeping its height over the ground, faces him, and stops
    /// beside him.
    #[test]
    fn a_chaser_comes_to_the_hero() {
        let m = moves(MoveRule::Chase, 6.0);
        let mut run = MoveRun::default();
        let mut p = Place { at: [0.0, 2.0, 0.0], ..Place::default() };
        let hero = [0.0, 0.0, 12.0];
        step(&m, &mut run, &mut p, hero, &[], false, flat);
        assert!((p.at[2] - 0.1).abs() < 1e-4 && p.at[1] == 2.0 && p.turn[0].abs() < 1e-3, "{p:?}");
        for _ in 0..300 {
            step(&m, &mut run, &mut p, hero, &[], false, flat);
        }
        assert!((p.at[2] - (12.0 - CHASE_NEAR)).abs() < 1e-3, "{p:?}");
        // A character's comes to its body's and the hero's radii.
        let mut run = MoveRun { near: Some(2.5), ..MoveRun::default() };
        let mut p4 = Place::default();
        for _ in 0..300 {
            step(&m, &mut run, &mut p4, hero, &[], false, flat);
        }
        assert!((p4.at[2] - 9.5).abs() < 1e-3, "{p4:?}");
        // Toward +x it faces 90.
        let mut p2 = Place::default();
        step(&m, &mut MoveRun::default(), &mut p2, [5.0, 0.0, 0.0], &[], false, flat);
        assert!((p2.turn[0] - 90.0).abs() < 1e-3);
        // No ground ahead: it stays.
        let mut p3 = Place::default();
        step(&m, &mut MoveRun::default(), &mut p3, [5.0, 0.0, 0.0], &[], false, |x, _, _| (x < 0.05).then_some(0.0));
        assert_eq!(p3.at, [0.0; 3]);
    }

    /// A runner runs from the hero while he is near, and stands once he is far.
    #[test]
    fn a_runner_keeps_away() {
        let m = moves(MoveRule::Flee, 6.0);
        let mut run = MoveRun::default();
        let mut p = Place { at: [0.0, 0.0, 4.0], ..Place::default() };
        step(&m, &mut run, &mut p, [0.0; 3], &[], false, flat);
        assert!((p.at[2] - 4.1).abs() < 1e-4 && p.turn[0].abs() < 1e-3, "{p:?}");
        for _ in 0..600 {
            step(&m, &mut run, &mut p, [0.0; 3], &[], false, flat);
        }
        assert!((FLEE_NEAR..FLEE_NEAR + 0.2).contains(&p.at[2]), "it stands once far: {p:?}");
    }

    /// A follower goes through its points at its speed, stopping at the last (or going round a loop).
    #[test]
    fn a_follower_goes_through_its_points() {
        let m = moves(MoveRule::Follow(vec![1, 2]), 3.0);
        let way = [[0.0, 0.0, 3.0], [3.0, 0.0, 3.0]];
        let mut run = MoveRun::default();
        let mut p = Place::default();
        for _ in 0..61 {
            step(&m, &mut run, &mut p, [0.0; 3], &way, false, flat);
        }
        assert!((p.at[2] - 3.0).abs() < 1e-3 && (p.at[0] - 0.05).abs() < 1e-3 && run.next == 1, "a second: the first point, then on {p:?}");
        for _ in 0..200 {
            step(&m, &mut run, &mut p, [0.0; 3], &way, false, flat);
        }
        assert_eq!((p.at, run.next), ([3.0, 0.0, 3.0], 2), "it stops at the last");
        assert!((p.turn[0] - 90.0).abs() < 1e-3);
        // Round a loop: back to the first point and on.
        let mut run = MoveRun::default();
        let mut p = Place::default();
        for _ in 0..(60 * 4) {
            step(&m, &mut run, &mut p, [0.0; 3], &way, true, flat);
        }
        assert!(run.next <= 1 && p.at[0] < 3.0, "going round again: {p:?} {run:?}");
    }

    /// The copies: new ids from `SPAWNED_FIRST`, the oldest taken out past the most, lifetimes counted down.
    #[test]
    fn copies_kept_counted_and_capped() {
        let mut s = Spawned::default();
        let thing = |s: &mut Spawned, source, left| {
            let id = s.new_id();
            Spawn { id, source, list: None, left, moves: None, run: MoveRun::default(), born: 0 }
        };
        let a = thing(&mut s, 5, Some(2));
        let b = thing(&mut s, 6, None);
        assert_eq!((a.id, b.id), (SPAWNED_FIRST, SPAWNED_FIRST + 1));
        assert!(is_copy(a.id) && !is_copy(5));
        assert!(s.add(a.clone()).is_none() && s.add(b.clone()).is_none());
        assert_eq!((s.source_of(a.id), s.of(6).count()), (Some(5), 1));
        assert!(s.tick().is_empty());
        let gone = s.tick();
        assert_eq!(gone.iter().map(|t| t.id).collect::<Vec<_>>(), vec![a.id], "its two ticks are over");
        assert_eq!(s.things.len(), 1);
        for _ in 0..SPAWNED_MOST - 1 {
            let t = thing(&mut s, 7, None);
            assert!(s.add(t).is_none());
        }
        let t = thing(&mut s, 7, None);
        assert_eq!(s.add(t).map(|t| t.id), Some(b.id), "the oldest goes past the most");
        assert_eq!(s.things.len(), SPAWNED_MOST);
        assert!(s.remove(SPAWNED_FIRST + 2).is_some() && s.remove(SPAWNED_FIRST + 2).is_none());
        assert_eq!(s.clear().len(), SPAWNED_MOST - 1);
        assert_eq!((ticks(1.0), ticks(0.001)), (60, 1));
    }
}
