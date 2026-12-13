//! Houses you can enter, in play (docs/EDITOR-ROADMAP.md part 104).
//!
//! - **Into one of the user's interiors** (a world with the `interior` line), by a door piece of a world that isn't
//!   one: as the game's enter-interior job (SPEC-0026 Loading screen and transition fades, Enter interior; SPEC-0027
//!   Tick table B1): the hero held, an 18-frame fade-out to black, the interior made current with the hero on the
//!   door's point when the screen is covered, then 4 ticks (the wait for 5 idle passes, two of them in the placement's
//!   tick) and an 18-frame fade-in. The door he took and the side of it he stood on are kept (`Progress::came_in`).
//! - **Out of one**, by a door piece of it to a world that isn't an interior: as the leave-interior job (Leave
//!   interior; Tick table B2): a 1-frame fade-out, the placement on the second tick after, back at the door he came in
//!   by (5 out from it on the side he stood on, facing away from it: the door landing of SPEC-0006), the same wait and
//!   an 18-frame fade-in. A door of the interior's that goes elsewhere, or one taken with no door to go back to (he
//!   came in some other way, or that door no longer leads here), goes where it says.
//! - **The interior camera**: on the floor of one of the user's interiors the follow camera takes profile 1 (SPEC-0027
//!   Profiles: ground kind 4, the interior's 9.0 and 0.25), and on a flat world of the user's that isn't one, profile 0.
//! - **Across a joined edge** (`join WORLD EDGE`): walking past a flat world's edge with a world joined there makes
//!   that world current with the hero and his camera carried on where they were in its frame, with no fade, as the
//!   game's world swap lets him walk on (SPEC-0006 World swap). Unlike the game, the world beyond isn't drawn before
//!   he crosses, and the world he left isn't kept: it starts again when he comes back.
//!
//! Unlike the game, the outside world isn't kept resident while he is inside: it starts again as he comes out (its
//! characters at their places, its events from their start), as any of the user's worlds does when entered.

use super::*;
use neopets_sim::level_edit::{self as le, Action as Do, Edge};
use neopets_sim::level_house as lh;

/// The enter-interior job's fade-out and both jobs' fade-in: 0.3 s, 18 frames (SPEC-0026).
const HOUSE_FADE: u32 = 18;
/// The leave-interior job's fade-out: 0 s with wait, opaque on the next update.
const LEAVE_FADE: u32 = 1;
/// The ticks from the leave job's start to its placement: the opaque fade-out's update and one more yield.
const LEAVE_YIELDS: u32 = 2;
/// The ticks from a placement to the fade-in (the wait for 5 consecutive idle passes, the first two in the placement's
/// tick: the fade-in starts on R+4, SPEC-0027 Tick tables B1 and B2).
const HOUSE_WAIT: u32 = 4;

/// A trip into or out of one of the user's interiors under way.
#[derive(Clone, Debug, PartialEq)]
pub struct HouseTrip {
    /// The world and point it goes to (point 0 with `land`).
    pub to: (u32, u32),
    pub leaving: bool,
    /// Ticks so far: before the trip, of the fade-out; after it, since the placement.
    pub n: u32,
    /// Whether the trip has been made (main.rs makes it, `edit_go`).
    pub went: bool,
    /// Where he comes out, leaving: before the door he came in by, facing away from it.
    pub land: Option<([f32; 3], [f32; 3])>,
}

/// Whether world `pack` is one of the user's interiors (its file has the `interior` line).
pub fn is_interior(pack: u32) -> bool {
    quests::is_user_world(pack) && pack != race::RACE_WORLD && crate::level_editor::has_level(pack) && crate::level_editor::stored(pack).level.is_some_and(|l| l.interior)
}

impl World {
    /// Part 104: the ground kind of a user's flat world's floor for the camera (it has none of its own): the interior
    /// kind (4) in one of the user's interiors, else none of note (0).
    pub(crate) fn user_ground_kind(&self) -> Option<u32> {
        if self.land_of.is_some() || !quests::is_user_world(self.pack) {
            return None;
        }
        Some(if self.user_level.as_ref().is_some_and(|l| l.interior) { 4 } else { 0 })
    }

    /// Whether the current world is one of the user's interiors.
    pub fn user_interior(&self) -> bool {
        quests::is_user_world(self.land_of.unwrap_or(self.pack)) && self.user_level.as_ref().is_some_and(|l| l.interior)
    }
}

impl Play {
    /// Whether a house trip runs (the hero is held through it).
    pub fn house_trip_running(&self) -> bool {
        self.house_trip.is_some()
    }

    /// A user's door (`door`, the piece taken; none for an area exit's action) going to `to`: started as a house trip
    /// when it goes into one of the user's interiors from a world that isn't one, or out of one to one of the user's
    /// worlds that isn't one. Whether it was.
    pub(super) fn house_go(&mut self, to: &Do, door: Option<u32>) -> bool {
        let Do::Go { pack, point } = *to else { return false };
        let here = self.edit_pack();
        if pack == here || !quests::is_user_world(pack) || pack == race::RACE_WORLD || !crate::level_editor::has_level(pack) {
            return false;
        }
        let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
        let inside = self.world.user_interior();
        if is_interior(pack) {
            // In: the door he took and the side of it he stood on, for the way back out.
            let came = door.and_then(|id| self.world.user_doors.get(&id).map(|d| (id, lh::door_side(&d.place, self.player.loco.position(), self.player.loco.facing))));
            self.progress.came_in = came.map(|(id, side)| (here, id, side));
            self.fade.out([0; 3], HOUSE_FADE);
            self.house_trip = Some(HouseTrip { to: (pack, point), leaving: false, n: 0, went: false, land: None });
            self.last_door = format!("into the user's interior {pack}, point {point}{}", came.map_or(String::new(), |(id, s)| format!(", by door {id} of world {here} from its {}", if s < 0 { "back" } else { "front" })));
            if trace {
                println!("      HOUSE in to {pack} point {point} on tick {}", self.ticks);
            }
            return true;
        }
        if !inside {
            return false;
        }
        // Out: back at the door he came in by while it still leads here, else where this door goes.
        let back = self.progress.came_in.and_then(|(w, d, side)| way_back(w, d, side, here).map(|land| (w, d, land)));
        self.progress.came_in = None;
        let (to, land) = match back {
            Some((w, _, land)) => ((w, 0), Some(land)),
            None => ((pack, point), None),
        };
        self.fade.out([0; 3], LEAVE_FADE);
        self.house_trip = Some(HouseTrip { to, leaving: true, n: 0, went: false, land });
        self.last_door = match back {
            Some((w, d, _)) => format!("out of the user's interior {here} to world {w}, at door {d}"),
            None => format!("out of the user's interior {here} to world {pack}, point {point}"),
        };
        if trace {
            println!("      HOUSE out of {here} to {} on tick {}: {}", to.0, self.ticks, self.last_door);
        }
        true
    }

    /// A house trip's ticks (with the events' steps), and the walk across a joined edge.
    pub(super) fn house_step(&mut self) {
        self.join_step();
        let Some(t) = self.house_trip.as_mut() else { return };
        if !t.went {
            t.n += 1;
            if self.fade.alpha < 128.0 || (t.leaving && t.n < LEAVE_YIELDS) {
                return;
            }
            t.went = true;
            t.n = 0;
            let (to, land) = (t.to, t.land);
            self.arrive_next = land;
            self.edit_go = Some(to);
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      HOUSE trip to {} made on tick {}", to.0, self.ticks);
            }
            return;
        }
        // Waiting for main.rs to make the trip.
        if self.edit_go.is_some() || self.land_trip.is_some() {
            return;
        }
        t.n += 1;
        if t.n >= HOUSE_WAIT {
            self.house_trip = None;
            self.fade.fade_in([0; 3], HOUSE_FADE);
        }
    }

    /// Where the next of the user's worlds entered puts the hero instead of its point (`enter_user_world`): the door
    /// he came in by, leaving an interior. Taken.
    pub(super) fn arrive_next_take(&mut self) -> Option<([f32; 3], [f32; 3])> {
        self.arrive_next.take()
    }

    /// Part 104: the hero past an edge of a flat world of the user's with a world joined there: that world entered with
    /// him and his camera carried across (`cross_arrive`). Only into a flat world of the user's that isn't an interior.
    fn join_step(&mut self) {
        if self.house_trip.is_some() || self.door_trip.is_some() || self.load_trip.is_some() || self.job.is_some() || self.edit_go.is_some() || self.land_trip.is_some() || self.crossing.is_some() {
            return;
        }
        if self.world.land_of.is_some() || !quests::is_user_world(self.world.pack) {
            return;
        }
        let Some(level) = self.world.user_level.as_ref().filter(|l| !l.joins.is_empty() && !l.interior) else { return };
        let p = self.player.loco.position();
        let Some(edge) = Edge::past(p[0], p[2]) else {
            self.join_refused = None;
            return;
        };
        let Some(&next) = level.joins.get(&edge) else { return };
        if self.join_refused == Some(edge) {
            return;
        }
        let ok = next != self.world.pack && quests::is_user_world(next) && next != race::RACE_WORLD && crate::level_editor::has_level(next) && crate::level_editor::stored(next).level.as_ref().is_none_or(|l| l.base.is_none() && !l.interior);
        if !ok {
            self.join_refused = Some(edge);
            self.last_door = format!("the {} edge of world {} joins world {next}, which isn't a flat world of the user's that isn't an interior", edge.word(), self.world.pack);
            return;
        }
        self.crossing = Some(edge);
        self.edit_go = Some((next, 0));
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      JOIN across the {} edge of {} into {next} on tick {}", edge.word(), self.world.pack, self.ticks);
        }
    }

    /// The hero's movement and camera before a walk across a joined edge, kept while the world beyond is entered.
    pub(super) fn crossing_take(&mut self) -> Option<(Edge, Locomotion, neopets_sim::camera::FollowCamera)> {
        self.crossing.take().map(|e| (e, self.player.loco.clone(), self.player.camera.clone()))
    }

    /// The hero and his camera put back as they were before the walk across edge `edge`, in the frame of the world
    /// beyond (moved by the edge's offset), still moving.
    pub(super) fn cross_arrive(&mut self, edge: Edge, mut loco: Locomotion, mut camera: neopets_sim::camera::FollowCamera) {
        let o = edge.offset();
        let d = [-o[0], 0.0, -o[1]];
        loco.body.position = [loco.body.position[0] + d[0], loco.body.position[1], loco.body.position[2] + d[2]];
        camera.shift(d);
        self.player.loco = loco;
        self.player.camera = camera;
        self.pet_rejoin = true;
        let feet = self.player.loco.position();
        let w = &mut self.world;
        w.event_run.arrived(w.user_events.iter().map(|(&id, e)| (id, e)), feet);
        self.world.touch_armed = false;
        self.last_door = format!("across the {} edge into world {}", edge.word(), self.world.pack);
    }

    /// The house trip and the way back carried to the next world's Play (a trip onto a land, main.rs `carry_over`),
    /// with the screen's fade while one runs.
    pub fn carry_house(&mut self, old: &Play) {
        self.house_trip = old.house_trip.clone();
        if old.house_trip.is_some() {
            self.fade = old.fade;
        }
    }

    /// A loaded game saved in one of the user's interiors: as the game's load resumes the exterior of a save made in an
    /// interior (SPEC-0025 World keys: key C is never read), it goes back to the door he came in by when that door
    /// still leads there, outside it, facing away. Whether it did.
    pub(super) fn return_outside(&mut self, pack: u32) -> bool {
        if !is_interior(pack) {
            return false;
        }
        let Some((w, land)) = self.progress.came_in.and_then(|(w, d, side)| way_back(w, d, side, pack).map(|l| (w, l))) else { return false };
        self.progress.came_in = None;
        self.arrive_next = Some(land);
        self.enter_user_world(w, None);
        true
    }
}

/// Where the hero comes out of world `w`'s door `d` on its side `side` when it is a door to interior `here`.
fn way_back(w: u32, d: u32, side: i8, here: u32) -> Option<([f32; 3], [f32; 3])> {
    if !crate::level_editor::has_level(w) {
        return None;
    }
    match crate::level_editor::stored(w).pieces.get(&d) {
        Some(le::Piece::Door(door)) if matches!(door.to, Do::Go { pack, .. } if pack == here) => Some(lh::door_landing(&door.place, side)),
        _ => None,
    }
}
