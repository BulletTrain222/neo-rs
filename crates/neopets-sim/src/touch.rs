//! Hits and touches (the level editor's roadmap part 90; this build's own, for minigames): when two things touch, and
//! where the hero's blows meet things. Nothing here is the original game's: its minigames are fixed code.

/// The box a thing touches with or is hit in: standing on `at` (its bottom's middle), `size` across, high and deep,
/// square to the world's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub at: [f32; 3],
    pub size: [f32; 3],
}

/// A piece's body (an added thing, an effect, a point or a block): as part 39's targets' box (`TARGET_BOX`).
pub const THING_BODY: [f32; 3] = crate::level_edit::TARGET_BOX;
/// The hero's body: his body cylinder's width (`contact::HERO_RADIUS` round) and height.
pub const HERO_BODY: [f32; 3] = [2.0 * crate::contact::HERO_RADIUS, crate::motion::HERO_HEIGHT, 2.0 * crate::contact::HERO_RADIUS];
/// How far apart across two bodies still touch with no `within`: a character pushed out of the hero stands about this
/// near.
pub const TOUCH_SLACK: f32 = 0.1;
/// The farthest apart across two things may be and still touch (`touch A B within R`).
pub const TOUCH_WITHIN_MOST: f32 = 50.0;
/// The most times a `hit PIECE times N` asks for.
pub const HIT_TIMES_MOST: u32 = 1000;
/// How far below its feet a body is still met (as an event area's floor slack: a blow along the ground).
pub const BODY_FLOOR_SLACK: f32 = crate::level_edit::EVENT_FLOOR_SLACK;

impl Body {
    pub fn new(at: [f32; 3], size: [f32; 3]) -> Body {
        Body { at, size }
    }

    /// Whether point `p` is in the box.
    pub fn contains(&self, p: [f32; 3]) -> bool {
        (p[0] - self.at[0]).abs() <= self.size[0] * 0.5
            && (p[2] - self.at[2]).abs() <= self.size[2] * 0.5
            && (self.at[1] - BODY_FLOOR_SLACK..=self.at[1] + self.size[1]).contains(&p[1])
    }
}

/// Whether two bodies touch: their boxes meet across (or come within `within` of each other there) and their heights
/// overlap.
pub fn touching(a: Body, b: Body, within: f32) -> bool {
    let gap = |k: usize| (a.at[k] - b.at[k]).abs() - (a.size[k] + b.size[k]) * 0.5;
    gap(0) <= within && gap(2) <= within && a.at[1] <= b.at[1] + b.size[1] && b.at[1] <= a.at[1] + a.size[1]
}

/// Whether a blow meets something (parts 35, 39, 53 and 90): one of its segments (a swing's edges, a shot's path this
/// tick, a power's reach), looked at at 9 points along it, has a point `inside`.
pub fn blow_meets(segments: &[([f32; 3], [f32; 3])], inside: impl Fn([f32; 3]) -> bool) -> bool {
    segments.iter().any(|&(p, q)| {
        (0..=8).any(|k| {
            let s = k as f32 / 8.0;
            inside([p[0] + (q[0] - p[0]) * s, p[1] + (q[1] - p[1]) * s, p[2] + (q[2] - p[2]) * s])
        })
    })
}

/// Whether this hit count is one a `hit PIECE times N` runs on: N, 2N, 3N...
pub fn hit_runs(count: u32, times: u32) -> bool {
    count > 0 && count % times.max(1) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_touch_side_by_side_and_within() {
        let hero = Body::new([0.0, 0.0, 0.0], [1.0, 3.5, 1.0]);
        // Side by side across x: 0.5 + 1.0 = 1.5 apart at most.
        assert!(touching(hero, Body::new([1.5, 0.0, 0.0], THING_BODY), 0.0));
        assert!(!touching(hero, Body::new([1.6, 0.0, 0.0], THING_BODY), 0.0));
        assert!(touching(hero, Body::new([1.6, 0.0, 0.0], THING_BODY), 0.2));
        // Diagonally each way counts on its own.
        assert!(touching(hero, Body::new([1.4, 0.0, 1.4], THING_BODY), 0.0));
        // The hero's own body: his radius each side.
        assert!((HERO_BODY[0] - 2.35).abs() < 1e-6 && HERO_BODY[1] == 3.5);
        // Over his head: a thing at 3.5 up meets the top of him; higher misses.
        assert!(touching(hero, Body::new([0.0, 3.5, 0.0], THING_BODY), 0.0));
        assert!(!touching(hero, Body::new([0.0, 3.6, 0.0], THING_BODY), 0.0));
        // Under him: a thing 3 high from 3 down reaches his feet.
        assert!(touching(hero, Body::new([0.0, -3.0, 0.0], THING_BODY), 0.0));
        assert!(!touching(hero, Body::new([0.0, -3.1, 0.0], THING_BODY), 0.0));
        // Either way round.
        let far = Body::new([3.0, 0.0, 0.0], THING_BODY);
        assert_eq!(touching(hero, far, 1.0), touching(far, hero, 1.0));
    }

    #[test]
    fn a_blow_meets_a_box_along_its_segment() {
        let b = Body::new([0.0, 0.0, 5.0], THING_BODY);
        assert!(b.contains([0.9, 2.9, 5.9]) && !b.contains([1.1, 1.0, 5.0]) && !b.contains([0.0, 3.1, 5.0]));
        assert!(b.contains([0.0, -BODY_FLOOR_SLACK, 5.0]) && !b.contains([0.0, -BODY_FLOOR_SLACK - 0.01, 5.0]));
        // A swing's edge from the hero through the box.
        assert!(blow_meets(&[([0.0, 1.0, 0.0], [0.0, 1.0, 8.0])], |p| b.contains(p)));
        // One that stops short, or passes beside.
        assert!(!blow_meets(&[([0.0, 1.0, 0.0], [0.0, 1.0, 3.5])], |p| b.contains(p)));
        assert!(!blow_meets(&[([2.0, 1.0, 0.0], [2.0, 1.0, 8.0])], |p| b.contains(p)));
        // Any of several segments.
        assert!(blow_meets(&[([2.0, 1.0, 0.0], [2.0, 1.0, 8.0]), ([0.0, 1.0, 4.0], [0.0, 1.0, 6.0])], |p| b.contains(p)));
        assert!(!blow_meets(&[], |p| b.contains(p)));
    }

    #[test]
    fn hits_run_at_each_n() {
        assert!(!hit_runs(0, 3) && !hit_runs(1, 3) && !hit_runs(2, 3) && hit_runs(3, 3) && !hit_runs(4, 3) && hit_runs(6, 3));
        assert!(hit_runs(1, 1) && hit_runs(2, 1) && hit_runs(5, 0));
    }
}
