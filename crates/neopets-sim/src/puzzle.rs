//! The puzzle pieces of the user's levels in play (docs/EDITOR-ROADMAP.md part 53): a push block made from its piece,
//! a statue's turn, a pressure plate's volume and presses, a hit switch's flips and a gate's switches. The pieces are
//! this build's own level editor's. The block is the game's (SPEC-0048 Movable blocks: its record, placement, pushes
//! and footprint step, with the room as its footprint); the statue turns as the 1353 statues do (SPEC-0041); the plate
//! is pressed by the game's moving-rectangle contacts for the hero and for moving blocks (SPEC-0028 Trigger pass,
//! SPEC-0048 Trigger volumes). The switch's flips and the gate's switches are this build's own.

use crate::block::{Block, Floor};
use crate::level_edit::{Place, Press};
use crate::trigger::{Shape, Volume};

pub type Vec3 = [f32; 3];

/// A statue's turn: 30 ticks (SPEC-0041 1353), then the half-second wait after it, the hero held throughout.
pub const TURN_TICKS: u32 = 30;
pub const TURN_REST: u32 = 30;
pub const TURN_SECONDS: f32 = (TURN_TICKS + TURN_REST) as f32 / 60.0;
/// A hit switch's ticks after a flip in which no blow flips it again (this build's: 0.4 s, as long as SPEC-0048's
/// chain hook is busy).
pub const SWITCH_BUSY: u32 = 24;
/// How far above a plate's top its volume reaches (this build's: the hero's feet stand inside it).
pub const PLATE_REACH: f32 = 1.0;
/// The footprint patch owner of a block's room (`Block::footprint` is (USER_ROOM, the block's piece id)).
pub const USER_ROOM: i32 = -53;

/// A push block of the user's from its piece (SPEC-0048 Movable block record and Placement): size S (its sides) and
/// height H, its box's axes the world's (A +z, B +x, as the second clearance test reads them), its corner half its
/// size back from its middle, placed on the ground `probe` finds; its footprint the room's when it has one.
pub fn user_block<F: Into<Floor>>(place: &Place, room: Option<u32>, probe: impl Fn(f32, f32, f32) -> F) -> Block {
    let (s, h) = (place.size[0], place.size[1]);
    let corner = [place.at[0] - 0.5 * s, place.at[1], place.at[2] - 0.5 * s];
    let mut b = Block::new(s, h, corner, [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], [h, s, s], probe);
    b.footprint = room.map(|id| (USER_ROOM, id));
    b
}

/// Whether a point is inside a block's room: `size` (along x and z) about `middle`.
pub fn room_contains(middle: Vec3, size: [f32; 2], x: f32, z: f32) -> bool {
    (x - middle[0]).abs() <= 0.5 * size[0] && (z - middle[2]).abs() <= 0.5 * size[1]
}

/// A statue's angle and turn (SPEC-0041 1353's statues: a press holds the hero, turns the statue its step over 30
/// ticks, the drawn angle easing as start + step (2u - u^2), u = i / 30; the stored angle takes the step, the done word
/// is the stored angle a whole multiple of 360; half a second's wait, and the hero is let go).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Statue {
    /// The stored angle: degrees from its line's facing.
    pub angle: f32,
    /// A turn under way: the angle it started from, how far it goes, and its tick (from 0; the rest after
    /// `TURN_TICKS`).
    pub turn: Option<(f32, f32, u32)>,
}

impl Statue {
    pub fn new(start: f32) -> Self {
        Statue { angle: start, turn: None }
    }

    /// Whether a turn (or the rest after it) is under way.
    pub fn busy(&self) -> bool {
        self.turn.is_some()
    }

    /// A turn by `by` degrees started; false while one is under way.
    pub fn start(&mut self, by: f32) -> bool {
        if self.turn.is_some() {
            return false;
        }
        self.turn = Some((self.angle, by, 0));
        true
    }

    /// One tick: the stored angle takes the step as the 30 ticks end. Some(true) on the tick the turn ends (the done
    /// word is set), Some(false) as the rest after it ends (the hero is let go), else None.
    pub fn tick(&mut self) -> Option<bool> {
        let (from, by, i) = self.turn.as_mut()?;
        *i += 1;
        if *i == TURN_TICKS {
            self.angle = *from + *by;
            return Some(true);
        }
        if *i >= TURN_TICKS + TURN_REST {
            self.turn = None;
            return Some(false);
        }
        None
    }

    /// The angle it is drawn at.
    pub fn drawn(&self) -> f32 {
        match self.turn {
            Some((from, by, i)) if i < TURN_TICKS => {
                let u = i as f32 / TURN_TICKS as f32;
                from + by * (2.0 * u - u * u)
            }
            _ => self.angle,
        }
    }

    /// On: facing as its line puts it (the stored angle a whole multiple of 360).
    pub fn on(&self) -> bool {
        same_facing(self.angle, 0.0)
    }

    /// Facing `degrees` from its line's facing, its turn over.
    pub fn faces(&self, degrees: f32) -> bool {
        !self.busy() && same_facing(self.angle, degrees)
    }
}

/// Whether two angles (degrees) face the same way.
pub fn same_facing(a: f32, b: f32) -> bool {
    let r = (a - b).rem_euclid(360.0);
    !(0.01..=359.99).contains(&r)
}

/// The turn (degrees, -180 to 180; 180 rather than -180) from facing `from` to facing `to`, the short way.
pub fn short_way(from: f32, to: f32) -> f32 {
    let d = (to - from).rem_euclid(360.0);
    if d > 180.0 { d - 360.0 } else { d }
}

/// A plate's volume: the game's moving rectangle (kind 4, its switch above zero; fired by contact and by blocks,
/// flags bits 0 and 5) over the plate's box, reaching `PLATE_REACH` above its top.
pub fn plate_volume(place: &Place) -> Volume {
    let [w, h, d] = place.size;
    let [x, y, z] = place.axes();
    let origin = place.point([-w * 0.5, 0.0, -d * 0.5]);
    Volume { kind: 4, flags: 0x21, mask: 0, index: u16::MAX, surface: 0, shape: Shape::Rectangle { origin, axes: [y, x, z], extents: [h + PLATE_REACH, w, d] } }
}

/// Whether a plate is pressed: by the hero's feet (`Volume::hero_touches`: the feet inside its box grown by the hero
/// radius sideways and below), or by an active block (`Volume::block_hits`: its middle inside the box grown by 0.6
/// of its size, at or above the plate's bottom less its height), as `by` lets them.
pub fn plate_pressed(v: &Volume, by: Press, feet: Option<Vec3>, blocks: &[Block]) -> bool {
    let hero = by != Press::Blocks && feet.is_some_and(|f| v.hero_touches(f));
    hero || (by != Press::Hero && blocks.iter().any(|b| b.active != 0 && v.block_hits(b.position, b.size, b.height)))
}

/// A plate's state: on as it is first pressed, off as the last presser leaves it (a `stays` plate stays on). A `flip`
/// sets it until its next press or let-go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plate {
    pub on: bool,
    pub pressed: bool,
}

impl Plate {
    /// This tick's press; whether `on` changed.
    pub fn step(&mut self, pressed: bool, stays: bool) -> bool {
        let was = self.on;
        if pressed && !self.pressed {
            self.on = true;
        } else if !pressed && self.pressed && !stays {
            self.on = false;
        }
        self.pressed = pressed;
        self.on != was
    }
}

/// A hit switch's state: each blow flips it (a `stays` one only on), but not again within `SWITCH_BUSY` ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switch {
    pub on: bool,
    pub busy: u32,
}

impl Switch {
    /// A blow; whether it flipped.
    pub fn struck(&mut self, stays: bool) -> bool {
        if self.busy > 0 || (stays && self.on) {
            return false;
        }
        self.on = !self.on;
        self.busy = SWITCH_BUSY;
        true
    }

    pub fn tick(&mut self) {
        self.busy = self.busy.saturating_sub(1);
    }
}

/// A gate's switches, each tick: `all_on` whether every one is on now, `was` what they were last tick (None before
/// the first). Some(true) when the gate should open (they have all come on), Some(false) when it should shut (one has
/// gone off), None when nothing changed (on the first tick, a gate opens only if they are all on).
pub fn gate_wants(all_on: bool, was: &mut Option<bool>) -> Option<bool> {
    let before = was.replace(all_on);
    match before {
        Some(b) if b == all_on => None,
        None if !all_on => None,
        _ => Some(all_on),
    }
}

/// A place turned `degrees` about its own up through `pivot` (a statue's model, about the statue).
pub fn turned_about(rest: &Place, pivot: Vec3, up: Vec3, degrees: f32) -> Place {
    crate::level_edit::turned(rest, pivot, up, degrees.to_radians())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SPEC-0041 1353's test vector: from 270 a statue is on after 2 presses (360), and a third press (405) clears it;
    /// the drawn angle eases over 30 ticks and the hero is held 30 more.
    #[test]
    fn statues_turn_as_1353s() {
        let mut s = Statue::new(270.0);
        assert!(!s.on());
        for press in 1..=3 {
            assert!(s.start(45.0));
            assert!(!s.start(45.0), "a press during a turn is left out");
            let mut ended = None;
            for i in 0..TURN_TICKS + TURN_REST {
                if i < TURN_TICKS {
                    let u = i as f32 / 30.0;
                    assert!((s.drawn() - (270.0 + 45.0 * (press - 1) as f32 + 45.0 * (2.0 * u - u * u))).abs() < 1e-3);
                }
                if let Some(e) = s.tick() {
                    ended = Some((i, e));
                    if e {
                        assert_eq!(i + 1, TURN_TICKS);
                    }
                }
            }
            assert_eq!(ended, Some((TURN_TICKS + TURN_REST - 1, false)));
            assert!(!s.busy());
            assert_eq!(s.on(), press == 2, "press {press}: angle {}", s.angle);
        }
        // 90 and 45 need 6 and 7 presses.
        for (start, n) in [(90.0, 6), (45.0, 7)] {
            let mut s = Statue::new(start);
            let mut k = 0;
            while !s.on() {
                s.start(45.0);
                while s.tick() != Some(false) {}
                k += 1;
            }
            assert_eq!(k, n);
        }
        assert!(Statue::new(360.0).faces(0.0) && Statue::new(-90.0).faces(270.0));
        assert_eq!(short_way(350.0, 10.0), 20.0);
        assert_eq!(short_way(10.0, 350.0), -20.0);
        assert_eq!(short_way(0.0, 180.0), 180.0);
    }

    #[test]
    fn plates_switches_and_gates() {
        let place = Place { at: [0.0, 0.0, 0.0], turn: [0.0; 3], size: [2.0, 0.2, 2.0] };
        let v = plate_volume(&place);
        // The hero's feet on it, and beside it within the hero radius (1.175), but not 1.3 off its edge.
        assert!(plate_pressed(&v, Press::Both, Some([0.0, 0.0, 0.0]), &[]));
        assert!(plate_pressed(&v, Press::Both, Some([2.1, 0.0, 0.0]), &[]));
        assert!(!plate_pressed(&v, Press::Both, Some([2.3, 0.0, 0.0]), &[]));
        assert!(!plate_pressed(&v, Press::Blocks, Some([0.0, 0.0, 0.0]), &[]));
        // A 2-wide block's middle within 1.2 of its edge presses it; 1.0 farther does not.
        let b = user_block(&Place { at: [3.0, 0.0, 0.0], turn: [0.0; 3], size: [2.0, 2.0, 2.0] }, None, |_, _, _| Floor { height: Some(0.0), patch: None });
        assert_eq!(b.position, [3.0, 0.0, 0.0]);
        assert!(!plate_pressed(&v, Press::Both, None, std::slice::from_ref(&b)));
        let b2 = user_block(&Place { at: [2.0, 0.0, 0.0], turn: [0.0; 3], size: [2.0, 2.0, 2.0] }, Some(7), |_, _, _| Floor { height: Some(0.0), patch: None });
        assert_eq!(b2.footprint, Some((USER_ROOM, 7)));
        assert!(plate_pressed(&v, Press::Blocks, None, &[b2.clone()]));
        assert!(!plate_pressed(&v, Press::Hero, None, &[b2]));
        let mut p = Plate::default();
        assert!(p.step(true, false) && p.on);
        assert!(!p.step(true, false));
        assert!(p.step(false, false) && !p.on);
        assert!(p.step(true, true) && !p.step(false, true) && p.on);
        let mut s = Switch::default();
        assert!(s.struck(false) && s.on);
        assert!(!s.struck(false), "busy after a flip");
        for _ in 0..SWITCH_BUSY {
            s.tick();
        }
        assert!(s.struck(false) && !s.on);
        let mut was = None;
        assert_eq!(gate_wants(false, &mut was), None);
        assert_eq!(gate_wants(false, &mut was), None);
        assert_eq!(gate_wants(true, &mut was), Some(true));
        assert_eq!(gate_wants(true, &mut was), None);
        assert_eq!(gate_wants(false, &mut was), Some(false));
        let mut first = None;
        assert_eq!(gate_wants(true, &mut first), Some(true));
        assert!(room_contains([0.0; 3], [8.0, 4.0], 4.0, -2.0) && !room_contains([0.0; 3], [8.0, 4.0], 4.1, 0.0));
    }
}
