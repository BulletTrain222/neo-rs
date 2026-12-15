//! The Strafe lock-on mod (this build's own, not in the original game; the user's request of
//! 2026-12-15). Holding L2 (the strafe, SPEC-0033 Behavior 4) locks the hero onto the enemy
//! nearest the middle of the view: the smallest turn from the camera's forward direction, seen
//! around the hero, within `CONE_DEGREES` of it, `PICK_RANGE` away and in clear sight. The lock
//! holds while L2 is held and the enemy stays a lock candidate (the host's SPEC-0040 Behavior 20
//! candidate test) within `KEEP_RANGE`. Letting go drops it; pressing again within
//! `REPRESS_TICKS` moves on to the next enemy in view, in centre order, skipping those already
//! visited in that chain of quick presses, and round again once all were.
//!
//! The rules are this build's; the host supplies the candidates, the camera's direction and the
//! sight test, and uses the target (the strafe faces it, the camera follows it, an arrow marks it).

use crate::hero::Vec3;

/// The view cone around the camera's forward direction, half angle in degrees (about the half
/// width of a 16:9 view at the default 50 degree field of view).
pub const CONE_DEGREES: f32 = 40.0;
/// The farthest a lock starts (horizontal distance to the enemy's aim point).
pub const PICK_RANGE: f32 = 25.0;
/// The farthest a lock is kept.
pub const KEEP_RANGE: f32 = 35.0;
/// Ticks after letting go of L2 in which a press moves on to the next enemy (one second).
pub const REPRESS_TICKS: u64 = 60;

/// Why the lock changed this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// A press locked the enemy nearest the centre.
    Picked(u64),
    /// A quick press moved on to the next enemy.
    Next(u64),
    /// L2 was let go.
    Released(u64),
    /// The enemy is no longer a candidate (dead, dying, hidden, inactive or out of this world).
    Gone(u64),
    /// The enemy is farther than `KEEP_RANGE`.
    Far(u64),
}

/// One hero's lock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LockOn {
    /// The locked enemy (a character id).
    pub target: Option<u64>,
    /// L2 held last tick.
    held: bool,
    /// The tick L2 was last let go, and the enemy locked then.
    released: Option<u64>,
    last: Option<u64>,
    /// The enemies visited in the current chain of quick presses.
    chain: Vec<u64>,
}

fn flat(d: Vec3) -> (f32, f32, f32) {
    let l = d[0].hypot(d[2]);
    (d[0], d[2], l)
}

/// The candidates a press may lock, nearest the centre first: (id, turn from the camera's
/// forward direction in degrees, horizontal distance), each within the cone, `PICK_RANGE` and
/// clear sight; ties (within a degree) go to the nearer.
pub fn order(cands: &[(u64, Vec3)], hero: Vec3, forward: Vec3, clear: impl Fn(u64) -> bool) -> Vec<(u64, f32, f32)> {
    let (fx, fz, fl) = flat(forward);
    if fl < 1e-6 {
        return Vec::new();
    }
    let mut v: Vec<(u64, f32, f32)> = cands
        .iter()
        .filter_map(|&(id, at)| {
            let (dx, dz, d) = flat([at[0] - hero[0], 0.0, at[2] - hero[2]]);
            if d > PICK_RANGE || d < 1e-3 {
                return None;
            }
            let cos = ((dx * fx + dz * fz) / (d * fl)).clamp(-1.0, 1.0);
            let angle = cos.acos().to_degrees();
            (angle <= CONE_DEGREES).then_some((id, angle, d))
        })
        .filter(|c| clear(c.0))
        .collect();
    v.sort_by(|a, b| if (a.1 - b.1).abs() < 1.0 { a.2.total_cmp(&b.2) } else { a.1.total_cmp(&b.1) });
    v
}

impl LockOn {
    /// One tick: `l2` held this tick, `cands` every lockable enemy with its aim point, the hero's
    /// position, the camera's forward direction, the sight test and the tick. Returns the change,
    /// if any; `target` holds the lock.
    pub fn step(&mut self, l2: bool, cands: &[(u64, Vec3)], hero: Vec3, forward: Vec3, clear: impl Fn(u64) -> bool, tick: u64) -> Option<Change> {
        let pressed = l2 && !self.held;
        let let_go = !l2 && self.held;
        self.held = l2;
        if let_go {
            self.released = Some(tick);
            self.last = self.target.take();
            return self.last.map(Change::Released);
        }
        if pressed {
            let order = order(cands, hero, forward, clear);
            let quick = self.released.is_some_and(|t| tick <= t + REPRESS_TICKS);
            if !quick {
                self.chain.clear();
                self.target = order.first().map(|c| c.0);
                if let Some(id) = self.target {
                    self.chain.push(id);
                }
                return self.target.map(Change::Picked);
            }
            if let Some(last) = self.last.filter(|l| !self.chain.contains(l)) {
                self.chain.push(last);
            }
            let mut pick = order.iter().map(|c| c.0).find(|id| !self.chain.contains(id));
            if pick.is_none() {
                // All visited: round again, from any but the one just left.
                self.chain.retain(|&id| Some(id) == self.last);
                pick = order.iter().map(|c| c.0).find(|&id| Some(id) != self.last).or(self.last.filter(|l| order.iter().any(|c| c.0 == *l)));
            }
            self.target = pick;
            if let Some(id) = pick.filter(|id| !self.chain.contains(id)) {
                self.chain.push(id);
            }
            return pick.map(Change::Next);
        }
        let id = self.target?;
        match cands.iter().find(|c| c.0 == id) {
            None => {
                self.target = None;
                Some(Change::Gone(id))
            }
            Some(&(_, at)) if flat([at[0] - hero[0], 0.0, at[2] - hero[2]]).2 > KEEP_RANGE => {
                self.target = None;
                Some(Change::Far(id))
            }
            _ => None,
        }
    }

    /// Drop the lock and forget the presses (a door, a hero switch, the mod switched off).
    pub fn clear(&mut self) {
        *self = Self { held: self.held, ..Self::default() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERO: Vec3 = [0.0, 0.0, 0.0];
    const NORTH: Vec3 = [0.0, 0.0, 1.0];

    fn all(_: u64) -> bool {
        true
    }

    #[test]
    fn the_enemy_nearest_the_centre_in_the_cone_range_and_sight() {
        let cands = [
            (1, [8.0, 0.0, 10.0]),  // 38.7 degrees off
            (2, [2.0, 0.0, 15.0]),  // 7.6 degrees off
            (3, [-1.0, 0.0, 30.0]), // nearer the centre but beyond 25
            (4, [-10.0, 0.0, 5.0]), // 63 degrees off: outside the cone
            (5, [0.0, 0.0, -6.0]),  // behind
        ];
        let o = order(&cands, HERO, NORTH, all);
        assert_eq!(o.iter().map(|c| c.0).collect::<Vec<_>>(), vec![2, 1]);
        // Out of sight: the next one.
        let o = order(&cands, HERO, NORTH, |id| id != 2);
        assert_eq!(o.first().map(|c| c.0), Some(1));
        // Within a degree, the nearer first.
        let o = order(&[(7, [0.2, 0.0, 20.0]), (8, [0.0, 0.0, 10.0])], HERO, NORTH, all);
        assert_eq!(o.iter().map(|c| c.0).collect::<Vec<_>>(), vec![8, 7]);
    }

    #[test]
    fn held_it_stays_let_go_it_drops() {
        let cands = [(1, [0.0, 0.0, 10.0]), (2, [5.0, 0.0, 10.0])];
        let mut l = LockOn::default();
        assert_eq!(l.step(true, &cands, HERO, NORTH, all, 10), Some(Change::Picked(1)));
        // The camera turns toward 2: still 1 while held.
        assert_eq!(l.step(true, &cands, HERO, [1.0, 0.0, 2.0], all, 11), None);
        assert_eq!(l.target, Some(1));
        assert_eq!(l.step(false, &cands, HERO, NORTH, all, 12), Some(Change::Released(1)));
        assert_eq!(l.target, None);
        // Nothing in view: no lock.
        assert_eq!(l.step(true, &cands, HERO, [0.0, 0.0, -1.0], all, 200), None);
        assert_eq!(l.target, None);
    }

    #[test]
    fn a_quick_press_moves_on_and_a_late_one_starts_over() {
        // 1 straight ahead, 3 at 16.7 degrees to the left, 2 at 21.8 to the right.
        let cands = [(1, [0.0, 0.0, 10.0]), (2, [4.0, 0.0, 10.0]), (3, [-3.0, 0.0, 10.0])];
        let mut l = LockOn::default();
        assert_eq!(l.step(true, &cands, HERO, NORTH, all, 0), Some(Change::Picked(1)));
        l.step(false, &cands, HERO, NORTH, all, 20);
        assert_eq!(l.step(true, &cands, HERO, NORTH, all, 20 + REPRESS_TICKS), Some(Change::Next(3)));
        // The camera now centred on 3: 1 is nearer the centre than 2, but visited, so 2.
        let on_three = [-3.0, 0.0, 10.0];
        l.step(false, &cands, HERO, on_three, all, 100);
        assert_eq!(l.step(true, &cands, HERO, on_three, all, 110), Some(Change::Next(2)));
        // All visited: round again, from the one nearest the centre but the one just left.
        let on_two = [4.0, 0.0, 10.0];
        l.step(false, &cands, HERO, on_two, all, 120);
        assert_eq!(l.step(true, &cands, HERO, on_two, all, 125), Some(Change::Next(1)));
        // A late press: the centre one again.
        l.step(false, &cands, HERO, NORTH, all, 130);
        assert_eq!(l.step(true, &cands, HERO, on_two, all, 131 + REPRESS_TICKS), Some(Change::Picked(2)));
    }

    #[test]
    fn one_enemy_a_quick_press_keeps_it() {
        let cands = [(9, [0.0, 0.0, 10.0])];
        let mut l = LockOn::default();
        l.step(true, &cands, HERO, NORTH, all, 0);
        l.step(false, &cands, HERO, NORTH, all, 5);
        assert_eq!(l.step(true, &cands, HERO, NORTH, all, 10), Some(Change::Next(9)));
    }

    #[test]
    fn gone_or_far_drops_it() {
        let mut l = LockOn::default();
        l.step(true, &[(1, [0.0, 0.0, 10.0])], HERO, NORTH, all, 0);
        // Beyond 25 but within 35: kept.
        assert_eq!(l.step(true, &[(1, [0.0, 0.0, 30.0])], HERO, NORTH, all, 1), None);
        assert_eq!(l.step(true, &[(1, [0.0, 0.0, 36.0])], HERO, NORTH, all, 2), Some(Change::Far(1)));
        l.step(false, &[], HERO, NORTH, all, 3);
        l.step(true, &[(1, [0.0, 0.0, 10.0])], HERO, NORTH, all, 300);
        assert_eq!(l.step(true, &[], HERO, NORTH, all, 301), Some(Change::Gone(1)));
        assert_eq!(l.target, None);
        // Still held after it went: no new lock until a new press.
        assert_eq!(l.step(true, &[(2, [0.0, 0.0, 10.0])], HERO, NORTH, all, 302), None);
    }
}
