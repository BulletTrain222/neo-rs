//! NPC walking (SPEC-0056 Navigation step, Route step, Wall confinement, Blocked flag, Travel by
//! root motion; SPEC-0029 Behavior 2b goal latch): steering toward a walk target over a
//! navigation mesh, the navmesh confinement, and travel by the playing clip's root step.
//! The steering look-ahead (SPEC-0029 2a) shifts the goal around the host's `avoid` list.
//! Not covered: the batched goal locate's 50-per-tick budget (the goal is located in full each
//! tick), the occupancy quirk, cell list B, the character push and moving objects.

use crate::hero::{Vec3, basis, steer};
use crate::motion::Body;
use crate::nav::NavMesh;

/// An obstacle of the steering look-ahead: a vertical finite cylinder, with the character it is (0: none), which
/// that character's own walk skips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub point: Vec3,
    pub radius: f32,
    pub length: f32,
    pub owner: u32,
    /// Both lanes are tested (the kind-3 cylinders); blocks, grid-cell entries and characters
    /// test only the first lane, P + s to W + s (SPEC-0029 2a quirk).
    pub both_lanes: bool,
}

/// The radius and length of a block's, or another character's, obstacle.
pub const OBSTACLE_RADIUS: f32 = 5.0;
pub const OBSTACLE_LENGTH: f32 = 20.0;

/// The lane's segment against an obstacle's upright cylinder: the finite-cylinder line test (SPEC-0018 Line against
/// cylinder), which counts only a crossing of the surface strictly inside the segment. So a lane that starts and ends
/// within the cylinder meets nothing: a walker beside its own target, with its chaser there too, goes straight to it
/// (report 230: Rose circled an Ixi Spearman standing at her route point for good). This build's reading that the
/// look-ahead uses this test, asked as R-0304.
fn segment_meets(a: Vec3, b: Vec3, o: &Obstacle) -> bool {
    let base = [o.point[0], o.point[1] - 0.5 * o.length, o.point[2]];
    crate::eye_pass::segment_cylinder(a, b, base, [0.0, 1.0, 0.0], o.length, o.radius)
}

/// The answer of one call of the batched walk probe (SPEC-0018 Incremental locate, probe form).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    On,
    /// Not found, with the scan cursor left set: the search goes on with the next call.
    Later,
    /// Not found, with the cursor clear: the whole mesh has been searched.
    Off,
}

/// SPEC-0029 2a: the goal point for the walk target w. The two lanes one unit to each side of the straight line are
/// tested against the obstacles; of the hits, the one nearest p is passed on the side given by the hero's position
/// relative to it, by R + 5.0, on the mesh, or else w. While the mesh search of the first side is still going on, w is
/// kept for the tick. `own`: the walker's own entry, skipped (SPEC-0029 2a: no follow-pair exemption; R-0304 (c)). Also
/// returns the obstacle met, for the debug line.
pub fn look_ahead(p: Vec3, w: Vec3, hero: Vec3, avoid: &[Obstacle], own: u32, probe: impl FnMut(Vec3) -> Probe) -> (Vec3, Option<Obstacle>) {
    look_ahead_sided(p, w, hero, avoid, own, false, probe)
}

/// `look_ahead`; with `own_side` (this build's, bug report 443), another walker is passed on the side of it where this
/// walker already stands, not the hero's side of it. Two walkers that touch each other each took the other's hero side,
/// the same point for both, and walked on together in step without parting: the three Whinnies of the farm's pen stood
/// inside each other for minutes. On one spot, the walker with the lower id takes the other side.
pub fn look_ahead_sided(p: Vec3, w: Vec3, hero: Vec3, avoid: &[Obstacle], own: u32, own_side: bool, mut probe: impl FnMut(Vec3) -> Probe) -> (Vec3, Option<Obstacle>) {
    let (dx, dz) = (w[0] - p[0], w[2] - p[2]);
    let l = dx.hypot(dz);
    if l <= 1e-6 {
        return (w, None);
    }
    // s = unit(d x up).
    let s = [-dz / l, 0.0, dx / l];
    let lane = |k: f32, q: Vec3| [q[0] + k * s[0], q[1], q[2] + k * s[2]];
    let hit = avoid
        .iter()
        .filter(|o| o.owner == 0 || o.owner != own)
        .filter(|o| segment_meets(lane(1.0, p), lane(1.0, w), o) || (o.both_lanes && segment_meets(lane(-1.0, p), lane(-1.0, w), o)))
        .min_by(|a, b| hdist(a.point, p).total_cmp(&hdist(b.point, p)));
    let Some(&o) = hit else { return (w, None) };
    let (ux, uz) = (o.point[0] - hero[0], o.point[2] - hero[2]);
    let m = ux.hypot(uz).max(1e-6);
    let mut n = [-uz / m, 0.0, ux / m];
    if own_side && o.owner != 0 {
        let s = (p[0] - o.point[0]) * n[0] + (p[2] - o.point[2]) * n[2];
        if if s.abs() > 0.05 { s < 0.0 } else { own < o.owner } {
            n = [-n[0], 0.0, -n[2]];
        }
    }
    let d = o.radius + 5.0;
    let first = [o.point[0] + d * n[0], w[1], o.point[2] + d * n[2]];
    let second = [o.point[0] - d * n[0], w[1], o.point[2] - d * n[2]];
    let to = match probe(first) {
        Probe::On => first,
        Probe::Later => w,
        Probe::Off if probe(second) == Probe::On => second,
        Probe::Off => w,
    };
    (to, Some(o))
}

/// One call of the probe form (SPEC-0018 Incremental locate): the cached goal triangle, then up to 50 triangles from the
/// cursor. A cursor past the end is cleared, and that call finds nothing.
pub fn probe_locate(m: &NavMesh, cached: Option<usize>, cursor: &mut Option<usize>, q: Vec3) -> Probe {
    if cached.is_some_and(|t| t < m.len() && m.contains(t, q)) {
        return Probe::On;
    }
    let from = cursor.unwrap_or(0);
    if from >= m.len() {
        *cursor = None;
        return Probe::Off;
    }
    if (from..m.len().min(from + PROBE_BATCH)).any(|t| m.contains(t, q)) {
        *cursor = None;
        return Probe::On;
    }
    *cursor = Some(from + PROBE_BATCH);
    Probe::Later
}

/// Triangles tested in one call of the probe form.
pub const PROBE_BATCH: usize = 50;

/// What the navigation step asks of the character's animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    /// Play the movement clip of the current locomotion mode.
    Move,
    /// Play the idle picker.
    Idle,
}

/// How the facing follows the steered direction: along it, away from it (a back gait; with the hero's place, never
/// with the back to him) or across it (a side gait; `was` is the facing the step began with).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Turn {
    #[default]
    Forward,
    Back(Option<Vec3>),
    Side { right: bool, was: Vec3 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    /// The body: position, velocity and the physics of SPEC-0040 Behavior 14A.
    pub body: Body,
    /// How far the last motion tick moved the character across the ground (after the navmesh
    /// confinement): the enemy's speed of SPEC-0038 sequencer state 7 (R-0252).
    pub last_step: f32,
    /// What the last confinement did (the debug line): a bit for each boundary edge that answered
    /// at the position (1, 2, 4) or ahead (8, 16, 32), and 64 for the put-back.
    pub contact: u8,
    /// Facing (B3) and the move direction the steering writes (the facing follows it).
    pub facing: Vec3,
    pub radius: f32,
    /// The obstacles of the steering look-ahead this tick (the host's list), and its own id there.
    pub avoid: std::sync::Arc<Vec<Obstacle>>,
    pub avoid_id: u32,
    /// Another walker is passed on this walker's own side of it (`look_ahead_sided`; this build's, the Whinnies').
    pub own_side: bool,
    /// Navigation-mesh index (None: no mesh) and the triangles of the step.
    pub mesh: Option<usize>,
    current: Option<usize>,
    last_valid: Option<usize>,
    c0: Option<usize>,
    t0: Option<usize>,
    steer_point: Vec3,
    latch: bool,
    /// The goal locate's misses since it last held, and the last good goal: while the latch holds the goal stays there;
    /// it clears after ceil(T / 50) misses, the batch that ends at the mesh's last triangle (SPEC-0056 TV-0056-R228a).
    misses: usize,
    last_goal: Option<Vec3>,
    /// The probe form's scan cursor (SPEC-0018; 0 at set-up), and the obstacle the look-ahead met this tick (debug).
    probe_cursor: Option<usize>,
    met: Option<Obstacle>,
    pub arrived: bool,
    /// Blocked flag and timer (set to 120 by the confinement).
    pub blocked: bool,
    pub blocked_timer: u32,
    /// The motion record's lock word (+0x280; SPEC-0056 Lock value): a one-tick flag that skips
    /// the edge guard and the off-mesh restore; cleared at the end of every motion tick.
    pub lock: bool,
    /// The class kind query returns 1 (SPEC-0040 Behavior 14E): the edge guard applies. On for
    /// every walker (no hero walks with one).
    pub edge_guard: bool,
    /// A can-fly 1 enemy in flight (SPEC-0040 Behavior 14D item 7): the no-gravity flag, which
    /// also skips the ground projection; its height comes from the caller's height keeper.
    pub float: bool,
    /// Locomotion modes 3, 4 and 8 steer toward minus the direction (SPEC-0029 Behavior 2,
    /// Steering by mode); set by the caller for the step.
    pub reverse: bool,
    /// The back and side gaits of a fight (SPEC-0038 Behavior 51 items 6 and 7): what the steered direction does to
    /// the facing. Set for one navigation step by `gait_step`.
    pub turn: Turn,
    saved: Vec3,
    id: u32,
}

fn hdist(a: Vec3, b: Vec3) -> f32 {
    ((b[0] - a[0]).powi(2) + (b[2] - a[2]).powi(2)).sqrt()
}

fn dir(a: Vec3, b: Vec3) -> Vec3 {
    [b[0] - a[0], 0.0, b[2] - a[2]]
}

impl Walker {
    pub fn new(position: Vec3, facing: Vec3, radius: f32, weight: f32, id: u32) -> Self {
        Self {
            body: Body::new(position, weight),
            facing,
            radius,
            mesh: None,
            last_step: 0.0,
            contact: 0,
            current: None,
            last_valid: None,
            c0: None,
            t0: None,
            steer_point: position,
            latch: true,
            misses: 0,
            last_goal: None,
            probe_cursor: Some(0),
            met: None,
            arrived: false,
            blocked: false,
            blocked_timer: 0,
            lock: false,
            edge_guard: true,
            float: false,
            reverse: false,
            turn: Turn::Forward,
            saved: position,
            id,
            avoid: Default::default(),
            avoid_id: id,
            own_side: false,
        }
    }

    pub fn position(&self) -> Vec3 {
        self.body.position
    }

    /// Place the body at a point with its velocity cleared (a scripted placement).
    pub fn place(&mut self, p: Vec3) {
        self.body.position = p;
        self.body.velocity = [0.0; 3];
        self.saved = p;
    }

    /// The current walk waypoint (the steer point of the route step).
    pub fn waypoint(&self) -> Vec3 {
        self.steer_point
    }

    /// The navmesh triangle it stands in (for the traces).
    pub fn triangle(&self) -> Option<usize> {
        self.current
    }

    /// A fresh block: the confinement pushed during the previous tick.
    pub fn fresh_block(&self) -> bool {
        self.blocked && self.blocked_timer == 120
    }

    /// Mesh assignment: locate the character on the new mesh.
    pub fn assign_mesh(&mut self, mesh: Option<usize>, meshes: &[NavMesh]) {
        if self.mesh == mesh {
            return;
        }
        self.mesh = mesh;
        let p = self.position();
        let m = mesh.and_then(|i| meshes.get(i));
        self.current = m.and_then(|m| m.locate(None, p));
        self.last_valid = self.current;
        self.c0 = None;
        self.t0 = None;
        self.saved = p;
    }

    /// Steering toward a point with a weight.
    pub fn steer_to(&mut self, target: Vec3, w: f32) {
        let d = dir(self.position(), target);
        match self.turn {
            Turn::Forward => {}
            // A retreat point off the mesh can lie on the hero's side of the enemy (the nearest triangle's middle):
            // the original then turns its back and walks backward at the hero. This build keeps the face to him.
            Turn::Back(hero) => {
                let away = d.map(|v| -v);
                let to = hero.map_or(away, |h| {
                    let h = dir(self.position(), h);
                    if d[0] * h[0] + d[2] * h[2] > 0.0 { h } else { away }
                });
                self.facing = steer(self.facing, to, w);
                return;
            }
            // Across the steered direction, at 0.1, or at once when that is within 0.9 of the facing the tick began with.
            Turn::Side { right, was } => {
                let to = if right { [d[2], 0.0, -d[0]] } else { [-d[2], 0.0, d[0]] };
                let near = was[0] * to[0] + was[2] * to[2] > 0.9 * d[0].hypot(d[2]);
                self.facing = steer(self.facing, to, if near { 1.0 } else { 0.1 });
                return;
            }
        }
        self.facing = steer(self.facing, if self.reverse { d.map(|v| -v) } else { d }, w);
    }

    /// The goal latch (SPEC-0029 2b): the goal triangle and point for this tick. `w` is the walk target, under which the
    /// triangle is searched, and `g` the look-ahead's point, which only the steering and the arrival test use
    /// (SPEC-0029 2b step 1: the route still leads to the triangle under the walk target).
    fn goal(&mut self, m: &NavMesh, w: Vec3, g: Vec3) -> (Option<usize>, Vec3) {
        match m.locate_full(w) {
            Some(t) => {
                self.latch = true;
                self.misses = 0;
                self.last_goal = Some(g);
                (Some(t), g)
            }
            None if self.latch => {
                self.misses += 1;
                if self.misses >= m.len().div_ceil(50) {
                    self.latch = false;
                }
                // The last-valid triangle is the goal triangle of the last step that had one (SPEC-0029 Layout 1).
                match (self.last_goal, self.last_valid) {
                    (Some(g), t) => (self.t0.filter(|&t| t < m.len()).or_else(|| m.locate_full(g)).or(t), g),
                    (None, Some(t)) => (Some(t), m.centroid(t)),
                    (None, None) => (None, w),
                }
            }
            None => {
                let j = (self.id % 20) as f32 * 0.2 - 2.0;
                let q = if self.id % 2 == 0 { [w[0] + j, w[1], w[2]] } else { [w[0], w[1], w[2] + j] };
                match m.nearest(q) {
                    // The spec stores this triangle as the one under the character too. The wall
                    // confinement reads that word, and a triangle near the goal's edge lines
                    // pushed a character 22 units across the map, or off the mesh and back each
                    // tick, so it stood still whenever the hero was off its mesh (user report
                    // 224). This build keeps the located triangle (R-0300).
                    Some(t) => {
                        self.last_valid = Some(t);
                        (Some(t), m.centroid(t))
                    }
                    None => (None, w),
                }
            }
        }
    }

    /// The debug tools' inspector line.
    pub fn debug(&self) -> String {
        format!("mesh {:?} triangle {:?} goal latch {} misses {} last goal {:?} arrived {} blocked {} timer {} contact {} met {:?}", self.mesh, self.current, self.latch, self.misses, self.last_goal, self.arrived, self.blocked, self.blocked_timer, self.contact, self.met.map(|o| (o.point, o.radius, o.owner)))
    }

    /// SPEC-0056 Wander step 3: the walker is settled (its goal in its own triangle) within 2.5 of the
    /// plane of one of that triangle's boundary edges, or the goal latch has cleared.
    pub fn wander_edge(&self, meshes: &[NavMesh]) -> bool {
        let m = self.mesh.and_then(|i| meshes.get(i));
        let (Some(m), Some(c)) = (m, self.current.filter(|&c| m.is_some_and(|m| c < m.len()))) else { return false };
        if !self.latch {
            return true;
        }
        if self.c0 != Some(c) || self.t0 != Some(c) {
            return false;
        }
        let (tri, p) = (m.triangles[c], self.position());
        (0..3).any(|k| {
            let (v0, v1) = (tri[k], tri[(k + 1) % 3]);
            let (ex, ez) = (v1[0] - v0[0], v1[2] - v0[2]);
            let l = ex.hypot(ez);
            m.neighbours[c][k] < 0 && l > 0.0 && ((p[0] - v0[0]) * -ez + (p[2] - v0[2]) * ex) / l < 2.5
        })
    }

    /// One navigation step toward walk target w (SPEC-0056 Navigation step). Returns the gait
    /// to play; sets `arrived` on arrival. With no mesh the character steers straight at w.
    pub fn nav_step(&mut self, meshes: &[NavMesh], w: Vec3, hero: Vec3) -> Gait {
        let p = self.position();
        let Some(m) = self.mesh.and_then(|i| meshes.get(i)) else {
            if hdist(p, w) < 0.25 {
                self.arrived = true;
                return Gait::Idle;
            }
            self.steer_to(w, 0.3);
            return Gait::Move;
        };
        let c = m.locate(self.current, p);
        if c.is_some() {
            self.current = c;
            self.last_valid = c;
        }
        let Some(c) = c else {
            // Off the mesh: steer to the nearest triangle's centroid.
            if let Some(t) = m.nearest(p) {
                self.current = Some(t);
                self.last_valid = Some(t);
                self.steer_to(m.centroid(t), 0.1);
            }
            return Gait::Move;
        };
        let (cached, mut cursor) = (self.t0, self.probe_cursor);
        let (aside, met) = look_ahead_sided(p, w, hero, &self.avoid, self.avoid_id, self.own_side, |q| probe_locate(m, cached, &mut cursor, q));
        (self.probe_cursor, self.met) = (cursor, met);
        let (t, g) = self.goal(m, w, aside);
        let Some(t) = t else { return Gait::Idle };
        // A goal off the mesh: the search for the triangle nearest to it overwrites both remembered triangles on every
        // tick, so the step always counts as a change, one turn of 0.1 (SPEC-0038 Behavior 51 item 6). The triangle the
        // character stands in is kept all the same (report 224).
        if !self.latch && t != c {
            (self.c0, self.t0) = (None, None);
        }
        let d = hdist(p, g);
        if self.c0 == Some(c) && t == c {
            self.t0 = Some(c);
            if d < 0.25 || self.fresh_block() {
                self.arrived = true;
                self.turn = Turn::Forward;
                self.steer_to(hero, 0.1);
                return Gait::Idle;
            }
            self.steer_to(g, 0.3);
            return Gait::Move;
        }
        if d < 0.25 {
            self.arrived = true;
            return Gait::Idle;
        }
        if self.c0 == Some(c) {
            if self.t0 == Some(t) {
                let k = self.steer_point;
                self.steer_to(k, 0.1);
            } else {
                self.t0 = Some(t);
            }
        } else {
            self.t0 = Some(t);
            self.c0 = Some(c);
        }
        if self.c0 != self.t0 {
            if let Some(e) = m.route(c, t) {
                self.steer_point = m.route_point(c, e, p, g, self.radius + 0.25);
                let k = self.steer_point;
                self.steer_to(k, 0.1);
            }
        } else {
            self.steer_to(g, 0.1);
        }
        Gait::Move
    }

    /// The navigation step of a back gait or a side gait: the same route, latch and arrival as `nav_step`, the facing
    /// opposite to or across the steered direction (SPEC-0038 Behavior 51 items 6 and 7; SPEC-0040 8a).
    pub fn gait_step(&mut self, meshes: &[NavMesh], w: Vec3, hero: Vec3, turn: Turn) -> Gait {
        self.turn = match turn {
            Turn::Side { right, .. } => Turn::Side { right, was: self.facing },
            t => t,
        };
        let g = self.nav_step(meshes, w, hero);
        self.turn = Turn::Forward;
        g
    }

    /// Set a new walk target (the plain setter): the arrival flag is cleared.
    pub fn set_target(&mut self) {
        self.arrived = false;
    }

    /// The motion-record tick of a ground NPC: ground step, travel by root step L through the
    /// facing basis (projected while within 1.0 of the ground), constraint, gravity, the navmesh
    /// confinement, integrator. `probe(x, z, ceiling)` gives the ground height and normal.
    pub fn motion_tick(&mut self, root_step: Vec3, meshes: &[NavMesh], probe: impl Fn(f32, f32, f32) -> (f32, Vec3)) {
        self.body.measure(probe);
        let p0 = self.body.position;
        let [b1, b2, b3] = basis(self.facing);
        let mut d: Vec3 = std::array::from_fn(|k| root_step[0] * b1[k] + root_step[1] * b2[k] + root_step[2] * b3[k]);
        if self.body.gap < 1.0 {
            let n = self.body.normal;
            let dn = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
            d = std::array::from_fn(|k| d[k] - dn * n[k]);
        }
        for k in 0..3 {
            self.body.position[k] += d[k];
        }
        // SPEC-0040 Behavior 14E: with the lock word clear and the ground gap above 2.0 in
        // magnitude, this tick's root step is reversed (P' = P0 - D) and the rest of the pre-step
        // (the ground constraint) is skipped.
        if self.float {
            // No ground projection and no gravity while flying.
        } else if self.edge_guard && !self.lock && self.body.gap.abs() > 2.0 {
            self.body.position = std::array::from_fn(|k| p0[k] - d[k]);
        } else {
            self.body.constrain();
        }
        if !self.float {
            self.body.gravity();
        }
        self.confine(meshes, d);
        self.body.integrate();
        self.lock = false;
        let q = self.body.position;
        self.last_step = (q[0] - p0[0]).hypot(q[2] - p0[2]);
    }

    /// Put back at the last place on the walk mesh when he has come down more than `by` under it (this build's net for the
    /// Ixi Chieftain in the Mines, whose floor ends inside his mesh).
    pub fn rescue(&mut self, by: f32) -> bool {
        let fell = self.mesh.is_some() && self.position()[1] < self.saved[1] - by;
        if fell {
            self.body.position = self.saved;
            self.body.velocity = [0.0; 3];
        }
        fell
    }

    /// SPEC-0056 navmesh confinement: the blocked timer; boundary edges of the current triangle
    /// push the position back to the edge's reach (`respond`); the off-mesh restore puts the
    /// character back at its saved position.
    fn confine(&mut self, meshes: &[NavMesh], step: Vec3) {
        self.contact = 0;
        if self.blocked {
            self.blocked_timer = self.blocked_timer.saturating_sub(1);
            if self.blocked_timer < 1 {
                self.blocked = false;
            }
        }
        let m = self.mesh.and_then(|i| meshes.get(i));
        let (Some(m), Some(c)) = (m, self.current.filter(|&c| m.is_some_and(|m| c < m.len()))) else { return };
        let r = self.radius;
        let tri = m.triangles[c];
        for k in 0..3 {
            if m.neighbours[c][k] >= 0 {
                continue;
            }
            let (v0, v1, opp) = (tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]);
            let (ex, ez) = (v1[0] - v0[0], v1[2] - v0[2]);
            let len = (ex * ex + ez * ez).sqrt();
            if len == 0.0 {
                continue;
            }
            // Inward normal for the positive winding: (−ez, ex) / len.
            let n = [-ez / len, 0.0, ex / len];
            let signed = |q: Vec3| (q[0] - v0[0]) * n[0] + (q[2] - v0[2]) * n[2];
            let along = |q: Vec3| ((q[0] - v0[0]) * ex + (q[2] - v0[2]) * ez) / len;
            // The reach's three tests (R-0194): the opposite vertex, v0 and the second vertex with the
            // next edge's neighbour index as its w.
            let outside = v0[0] * n[0] + v0[2] * n[2];
            let next = m.neighbours[c][(k + 1) % 3] as f32;
            let rho = if signed(opp) >= 2.0 * r && outside >= r && outside * (1.0 - next) >= 2.0 * r { r } else { 0.0 };
            let p = self.position();
            let (d, u) = (signed(p), along(p));
            if d <= rho && (0.0..=len).contains(&u) {
                self.respond(n, (d - rho).abs(), true, step);
                self.contact |= 1 << k;
                self.blocked = true;
                self.blocked_timer = 120;
            } else if (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt() > 0.1 {
                let q = [p[0] + 0.5 * step[0], p[1], p[2] + 0.5 * step[2]];
                if signed(q) <= rho && (0.0..=len).contains(&along(q)) {
                    self.respond(n, 0.0, false, step);
                    self.contact |= 8 << k;
                    self.blocked = true;
                    self.blocked_timer = 120;
                }
            }
        }
        let p = self.position();
        match m.locate(self.current, p) {
            Some(t) => {
                self.current = Some(t);
                self.saved = p;
            }
            // An edge's push lands on its line to a rounding step, outside it half the time, and
            // a corner between two triangles has no edge that answers. A character put back for
            // that made no headway at all while it kept walking the same way. This build slides
            // it along the border instead and puts back only what is further off (R-0300).
            None if !self.lock => {
                let (t, q) = m.beside(c, p, 0.5).map_or((None, self.saved), |(t, q)| (Some(t), q));
                if t.is_some() {
                    self.current = t;
                    self.saved = q;
                }
                self.body.position = q;
                self.contact |= 64;
                self.blocked = true;
                self.blocked_timer = 120;
            }
            None => {}
        }
    }

    /// SPEC-0018 Slide response against a wall of horizontal normal `n` (push, then the clips).
    /// With the velocity plus this tick's step into the wall, a step longer than 0.1 is taken
    /// back along n: a character that leaps or runs at a mesh edge ends inside it and slides
    /// along. Without the take-back it ended on or past the edge line, off the mesh, and was put
    /// back where it had been on every tick (user report 224: Ixi stuck on walls and houses).
    fn respond(&mut self, n: Vec3, depth: f32, push: bool, step: Vec3) {
        let dot = |a: Vec3| a[0] * n[0] + a[2] * n[2];
        let (v, l, f) = (dot(self.body.velocity), dot(step), dot(self.body.force));
        if v + l >= 0.0 && f >= 0.0 && depth <= 0.05 {
            return;
        }
        let mut shift = if push { depth } else { 0.0 };
        if v + l < 0.0 {
            self.body.velocity[0] -= v * n[0];
            self.body.velocity[2] -= v * n[2];
            if (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt() > 0.1 {
                shift -= l;
            }
        }
        self.body.position[0] += shift * n[0];
        self.body.position[2] += shift * n[2];
        if f < 0.0 {
            self.body.force[0] -= f * n[0];
            self.body.force[2] -= f * n[2];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A triangle number from another world's mesh is ignored, not read past this mesh's end.
    #[test]
    fn a_stale_triangle_is_ignored() {
        let m = NavMesh { neighbours: vec![[-1, -1, -1]], triangles: vec![[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 0.0, 10.0]]], ..Default::default() };
        let meshes = [m];
        let mut w = Walker::new([1.0, 0.0, 1.0], [0.0, 0.0, 1.0], 1.0, 1.0, 0);
        w.mesh = Some(0);
        w.current = Some(18);
        w.latch = true;
        assert!(!w.wander_edge(&meshes));
        w.confine(&meshes, [0.0; 3]);
    }

    /// TV-0056-R228a's rule: a goal off the mesh keeps the last good goal for ceil(T / 50) misses, then the nearest triangle
    /// is searched from the goal, not from the walker.
    #[test]
    fn an_off_mesh_goal_searches_from_the_goal() {
        let tri = |x: f32| [[x, 0.0, 0.0], [x + 3.0, 0.0, 0.0], [x, 0.0, 3.0]];
        let m = NavMesh { neighbours: vec![[-1, -1, -1]; 2], triangles: vec![tri(0.0), tri(100.0)], ..Default::default() };
        let mut w = Walker::new([101.0, 0.0, 1.0], [0.0, 0.0, 1.0], 1.0, 1.0, 10);
        let inside = [101.0, 0.0, 1.0];
        let off = [-50.0, 0.0, 1.0];
        assert_eq!(w.goal(&m, inside, inside).1, inside);
        // One miss for a mesh of two triangles, with the last good goal kept.
        assert_eq!(w.goal(&m, off, off).1, inside);
        // Then the centroid of the triangle nearest the goal, far from the walker.
        assert_eq!(w.goal(&m, off, off).1, m.centroid(0));
    }

    /// SPEC-0029 2b step 1: the look-ahead's shifted point is steered to, but the route leads to
    /// the triangle under the walk target, also when the shifted point is off the mesh.
    #[test]
    fn a_shifted_goal_keeps_the_targets_triangle() {
        let tri = |x: f32| [[x, 0.0, 0.0], [x + 3.0, 0.0, 0.0], [x, 0.0, 3.0]];
        let m = NavMesh { neighbours: vec![[-1, -1, -1]; 2], triangles: vec![tri(0.0), tri(100.0)], ..Default::default() };
        let mut w = Walker::new([1.0, 0.0, 1.0], [0.0, 0.0, 1.0], 1.0, 1.0, 10);
        let (target, off) = ([101.0, 0.0, 1.0], [101.0, 0.0, -6.0]);
        assert_eq!(w.goal(&m, target, off), (Some(1), off));
        assert_eq!(w.goal(&m, target, [1.0, 0.0, 1.0]), (Some(1), [1.0, 0.0, 1.0]));
    }

    /// TV-0056-R194e: a reach needs the next edge too.
    #[test]
    fn reach_needs_the_next_edge() {
        for (next, pushed) in [(-1, true), (0, true), (1, false), (3, false)] {
            let m = NavMesh { neighbours: vec![[-1, next, -1]], triangles: vec![[[100.0, 0.0, 100.0], [200.0, 0.0, 100.0], [100.0, 0.0, 200.0]]], ..square() };
            let meshes = [m];
            let mut w = Walker::new([150.0, 0.0, 100.5], [0.0, 0.0, 1.0], 1.175, 1.0, 0);
            w.mesh = Some(0);
            w.current = Some(0);
            w.confine(&meshes, [0.0; 3]);
            assert_eq!(w.blocked, pushed, "next {next}");
            assert_eq!(w.position()[2] > 101.0, pushed, "next {next}");
        }
    }

    /// TV-0056-15 to 18: the confinement's edge push, the take-back of the predicted test, the
    /// off-mesh restore and the far triangle's reach.
    #[test]
    fn confinement_test_vectors() {
        let one = |t: [Vec3; 3]| [NavMesh { neighbours: vec![[-1, -1, -1]], triangles: vec![t], ..Default::default() }];
        let near = one([[-50.0, 0.0, -50.0], [50.0, 0.0, -50.0], [-50.0, 0.0, 50.0]]);
        let far = one([[100.0, 0.0, 100.0], [200.0, 0.0, 100.0], [100.0, 0.0, 200.0]]);
        let run = |m: &[NavMesh], p: Vec3, saved: Vec3, step: Vec3| {
            let mut w = Walker::new(p, [0.0, 0.0, 1.0], 1.175, 1.0, 0);
            (w.mesh, w.current, w.saved) = (Some(0), Some(0), saved);
            w.confine(m, step);
            (w.position(), w.blocked)
        };
        let close = |a: Vec3, b: Vec3| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3);
        let still = [0.0; 3];
        assert_eq!(run(&near, [-49.5, 0.0, 0.0], still, still), ([-49.5, 0.0, 0.0], false));
        let (p, b) = run(&near, [-51.0, 0.0, 0.0], still, still);
        assert!(close(p, [-50.0, 0.0, 0.0]) && b);
        let (p, b) = run(&near, [-49.9, 0.0, 0.0], still, [-0.3, 0.0, 0.0]);
        assert!(close(p, [-49.6, 0.0, 0.0]) && b, "{p:?}");
        let (p, b) = run(&near, [-51.0, 0.0, -51.0], [-45.0, 0.0, 0.0], still);
        assert!(close(p, [-45.0, 0.0, 0.0]) && b);
        for x in [101.0, 99.5] {
            let (p, b) = run(&far, [x, 0.0, 150.0], still, still);
            assert!(close(p, [101.175, 0.0, 150.0]) && b, "{p:?}");
        }
    }

    /// A leap along a wall slides: the step's part along the edge is kept on every tick.
    #[test]
    fn a_leap_at_an_edge_slides_along_it() {
        let meshes = [square()];
        let f = std::f32::consts::FRAC_1_SQRT_2;
        let mut w = Walker::new([9.0, 0.0, 1.0], [f, 0.0, f], 1.0, 5.5, 1);
        w.assign_mesh(Some(0), &meshes);
        for _ in 0..20 {
            w.motion_tick([0.0, 0.0, 0.386], &meshes, flat);
        }
        // 20 steps of 0.273 along z from 1.0.
        assert!(w.position()[2] > 6.0 && w.position()[0] <= 10.0, "{:?}", w.position());
    }

    /// A slow walk at a slant into an edge slides along it at any map coordinate, round its
    /// corner too (R-0300; user report 224).
    #[test]
    fn a_slant_walk_slides_along_the_edge() {
        for (ox, oz) in [(0.0, 0.0), (112.28, 1549.31), (-839.08, 2282.72), (1017.3, -1923.7)] {
            let v = |x: f32, z: f32| [ox + x, 0.0, oz + z];
            let m = [NavMesh { neighbours: vec![[-1, -1, 1], [0, -1, -1]], triangles: vec![[v(0.0, 0.0), v(31.0, 4.3), v(0.0, 40.0)], [v(0.0, 40.0), v(-20.0, 13.0), v(0.0, 0.0)]], ..Default::default() }];
            // Shoved out past the edge on every tick too, as by a hero who keeps pushing.
            for (step, shove) in [(0.083, 0.0), (0.25, 0.0), (0.083, 0.3), (0.25, 0.3)] {
                let mut w = Walker::new(v(25.0, 4.0), [-0.8, 0.0, -0.6], 1.0, 5.5, 0);
                (w.mesh, w.current, w.saved) = (Some(0), Some(0), w.position());
                let mut held = 0;
                let ticks = (20.0 / step) as usize;
                for _ in 0..ticks {
                    let p = w.position();
                    if w.blocked && p[0] > ox + 3.0 {
                        w.body.position[2] -= shove;
                    }
                    w.motion_tick([0.0, 0.0, step], &m, flat);
                    held += usize::from(hdist(p, w.position()) < 0.1 * step);
                }
                assert!(held == 0 && w.blocked, "{held} of {ticks} at ({ox}, {oz}) step {step} shove {shove}");
                assert!(m[0].locate_full(w.position()).is_some());
            }
        }
    }

    /// A goal off the mesh does not make a far triangle's edges the character's walls (R-0300).
    #[test]
    fn an_off_mesh_goal_keeps_the_own_triangle() {
        let tri = |x: f32| [[x, 0.0, 0.0], [x + 10.0, 0.0, 0.0], [x, 0.0, 10.0]];
        let meshes = [NavMesh { neighbours: vec![[-1, -1, -1]; 2], triangles: vec![tri(0.0), tri(100.0)], ..Default::default() }];
        let mut w = Walker::new([2.0, 0.0, 2.0], [0.0, 0.0, 1.0], 1.0, 5.5, 10);
        w.assign_mesh(Some(0), &meshes);
        for _ in 0..10 {
            w.nav_step(&meshes, [120.0, 0.0, 2.0], [120.0, 0.0, 2.0]);
            w.motion_tick([0.0; 3], &meshes, flat);
        }
        assert!(hdist(w.position(), [2.0, 0.0, 2.0]) < 1e-3 && !w.blocked, "{:?}", w.position());
    }

    fn square() -> NavMesh {
        NavMesh {
            kind: 1,
            triangles: vec![
                [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.0, 10.0]],
                [[0.0, 0.0, 0.0], [10.0, 0.0, 10.0], [0.0, 0.0, 10.0]],
            ],
            neighbours: vec![[-1, -1, 1], [0, -1, -1]],
            table: vec![0b0000_1000],
        }
    }

    fn flat(_: f32, _: f32, _: f32) -> (f32, Vec3) {
        (0.0, [0.0, 1.0, 0.0])
    }

    /// SPEC-0029 2a: the side comes from the hero's position, and the mesh decides between the candidates.
    #[test]
    fn look_ahead_shifts_around_the_nearest_obstacle() {
        let o = |x: f32, z: f32, owner: u32| Obstacle { point: [x, 0.0, z], radius: OBSTACLE_RADIUS, length: OBSTACLE_LENGTH, owner, both_lanes: true };
        let (p, w, hero) = ([0.0; 3], [0.0, 0.0, 30.0], [0.0, 0.0, 40.0]);
        // Clear lanes: w unchanged.
        let on = |q: bool| if q { Probe::On } else { Probe::Off };
        let look = |avoid: &[Obstacle], own: u32, f: &dyn Fn(Vec3) -> Probe| look_ahead(p, w, hero, avoid, own, f).0;
        assert_eq!(look(&[o(20.0, 15.0, 2)], 1, &|_| Probe::On), w);
        // Nearest of two; u = (0, -1) from the hero's side, n = (1, 0): the first candidate is O + 10 n.
        assert_eq!(look(&[o(0.0, 20.0, 2), o(0.0, 10.0, 3)], 1, &|_| Probe::On), [10.0, 0.0, 10.0]);
        // Off the mesh: the second, then w.
        assert_eq!(look(&[o(0.0, 10.0, 3)], 1, &|q| on(q[0] < 0.0)), [-10.0, 0.0, 10.0]);
        assert_eq!(look(&[o(0.0, 10.0, 3)], 1, &|_| Probe::Off), w);
        // The first side's search still going on: w for this tick, and the second side is not tried.
        assert_eq!(look(&[o(0.0, 10.0, 3)], 1, &|q| if q[0] < 0.0 { Probe::On } else { Probe::Later }), w);
        // Its own entry is skipped; so is one above the lanes.
        assert_eq!(look(&[o(0.0, 10.0, 1)], 1, &|_| Probe::On), w);
        // A lane that leaves the cylinder meets it; one that starts and ends inside does not.
        assert_ne!(look(&[o(0.0, 3.0, 3)], 1, &|_| Probe::On), w);
        assert_eq!(look_ahead(p, [0.0, 0.0, 3.0], hero, &[o(0.0, 2.0, 3)], 1, |_| Probe::On).0, [0.0, 0.0, 3.0]);
        let high = Obstacle { point: [0.0, 30.0, 10.0], radius: 5.0, length: 20.0, owner: 2, both_lanes: true };
        assert_eq!(look(&[high], 1, &|_| Probe::On), w);
    }

    #[test]
    fn touching_walkers_part_on_their_own_sides() {
        // Bug report 443: walkers 1 and 2 touch, each heading past the other; the hero's side of either is -x for both.
        let o = |x: f32, owner: u32| Obstacle { point: [x, 0.0, 0.0], radius: OBSTACLE_RADIUS, length: OBSTACLE_LENGTH, owner, both_lanes: true };
        let (a, b, hero) = ([-0.2, 0.0, 0.0], [0.2, 0.0, 0.0], [0.0, 0.0, -40.0]);
        let go = |p: Vec3, them: Obstacle, own: u32, sided: bool| look_ahead_sided(p, [p[0], 0.0, 30.0], hero, &[them], own, sided, |_| Probe::On).0;
        // The spec's rule: both make for a point on the same side (-x), 5 past the other.
        let (ga, gb) = (go(a, o(b[0], 2), 1, false), go(b, o(a[0], 1), 2, false));
        assert!(ga[0] < -5.0 && gb[0] < -5.0, "{ga:?} {gb:?}");
        // Own side: each keeps to its own, so they part.
        let (ga, gb) = (go(a, o(b[0], 2), 1, true), go(b, o(a[0], 1), 2, true));
        assert!(ga[0] < -5.0 && gb[0] > 5.0, "{ga:?} {gb:?}");
        // On one spot: the lower id takes the other side.
        let (ga, gb) = (go([0.0; 3], o(0.0, 2), 1, true), go([0.0; 3], o(0.0, 1), 2, true));
        assert!(ga[0] * gb[0] < 0.0, "{ga:?} {gb:?}");
        // Not a walker (owner 0): the hero's side, as the spec, for b too.
        assert!(go(b, o(a[0], 0), 2, true)[0] < -5.0);
    }

    /// SPEC-0018 test vectors: 120 triangles, 50 a call.
    #[test]
    fn walk_probe_scans_fifty_triangles_a_call() {
        let tri = |k: usize| {
            let x = 10.0 * k as f32;
            [[x, 0.0, 0.0], [x, 0.0, 4.0], [x + 4.0, 0.0, 0.0]]
        };
        let m = NavMesh { kind: 1, triangles: (0..120).map(tri).collect(), neighbours: vec![[-1; 3]; 120], table: Vec::new() };
        let m = if m.contains(0, [1.0, 0.0, 1.0]) { m } else { NavMesh { triangles: m.triangles.iter().map(|t| [t[0], t[2], t[1]]).collect(), ..m } };
        let at = |k: usize| [10.0 * k as f32 + 1.0, 0.0, 1.0];
        let mut c = Some(0);
        assert_eq!((probe_locate(&m, None, &mut c, at(75)), c), (Probe::Later, Some(50)));
        assert_eq!((probe_locate(&m, None, &mut c, at(75)), c), (Probe::On, None));
        let off = [1.0, 0.0, 50.0];
        for want in [Some(50), Some(100), Some(150)] {
            assert_eq!((probe_locate(&m, None, &mut c, off), c), (Probe::Later, want));
        }
        assert_eq!((probe_locate(&m, None, &mut c, off), c), (Probe::Off, None));
        assert_eq!((probe_locate(&m, None, &mut c, off), c), (Probe::Later, Some(50)));
        // The cached triangle holds it: the cursor is left as it was.
        assert_eq!((probe_locate(&m, Some(75), &mut c, at(75)), c), (Probe::On, Some(50)));
    }

    /// SPEC-0038 Behavior 51 item 6's vectors: one triangle whose way out is the edge on z = 0, radius 3.0, the pair of
    /// triangles and the edge point K unchanged since the last tick.
    #[test]
    fn side_and_back_gaits_turn_by_the_edge_point() {
        let k = [3.634, 0.0, 0.0];
        let turned = |at: Vec3, facing: Vec3, turn: Turn, w: f32, times: usize| {
            let mut wk = Walker::new(at, facing, 3.0, 0.3, 1);
            wk.turn = turn;
            (0..times).for_each(|_| wk.steer_to(k, w));
            wk.facing
        };
        let x = [1.0, 0.0, 0.0];
        let side = Turn::Side { right: false, was: x };
        let f = turned([2.0, 0.0, 3.0], x, side, 0.3, 2);
        assert!((f[0] - 0.9957).abs() < 1e-3 && (f[2] - 0.0922).abs() < 1e-3, "{f:?}");
        let f = turned([2.5, 0.0, 3.0], x, side, 0.3, 1);
        assert!((f[0] - 0.935).abs() < 1e-3 && (f[2] - 0.353).abs() < 1e-3, "snaps: {f:?}");
        let f = turned([2.0, 0.0, 3.0], [0.0, 0.0, 1.0], Turn::Back(Some([2.0, 0.0, 13.0])), 0.1, 2);
        assert!((f[0] + 0.0922).abs() < 1e-3 && (f[2] - 0.9957).abs() < 1e-3, "{f:?}");
        // The point on the hero's side of the walker: the face stays to the hero.
        let f = turned([2.0, 0.0, -3.0], [0.0, 0.0, 1.0], Turn::Back(Some([2.0, 0.0, 13.0])), 0.1, 2);
        assert!((f[2] - 1.0).abs() < 1e-5, "{f:?}");
    }

    #[test]
    fn walks_across_triangles_to_the_target_by_root_motion() {
        let meshes = [square()];
        let mut w = Walker::new([8.0, 0.0, 2.0], [1.0, 0.0, 0.0], 1.0, 5.5, 1);
        w.assign_mesh(Some(0), &meshes);
        let target = [2.0, 0.0, 8.0];
        let mut moved = false;
        for _ in 0..400 {
            let gait = w.nav_step(&meshes, target, [100.0, 0.0, 100.0]);
            let step = if gait == Gait::Move { [0.0, 0.0, 0.1] } else { [0.0; 3] };
            moved |= gait == Gait::Move;
            w.motion_tick(step, &meshes, flat);
            if w.arrived {
                break;
            }
        }
        assert!(moved && w.arrived, "{:?}", w.position());
        assert!(hdist(w.position(), target) < 0.35, "{:?}", w.position());
    }

    #[test]
    fn a_boundary_edge_holds_the_walker_inside() {
        let meshes = [square()];
        // Walking straight at the x = 10 edge (a boundary of triangle 0).
        let mut w = Walker::new([8.0, 0.0, 2.0], [1.0, 0.0, 0.0], 1.0, 5.5, 1);
        w.assign_mesh(Some(0), &meshes);
        for _ in 0..100 {
            w.motion_tick([0.0, 0.0, 0.2], &meshes, flat);
        }
        assert!(w.position()[0] <= 10.0, "{:?}", w.position());
        assert!(w.blocked);
    }

    #[test]
    fn the_edge_guard_reverses_the_step_over_a_drop() {
        // SPEC-0040 Behavior 14E: with the gap above 2.0 the root step D is reversed (P0 - D);
        // with the lock word set it is kept.
        let drop = |_: f32, _: f32, _: f32| (-10.0, [0.0, 1.0, 0.0]);
        let mut w = Walker::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0, 5.5, 1);
        w.motion_tick([0.0, 0.0, 0.5], &[], drop);
        assert!((w.position()[2] + 0.5).abs() < 1e-4, "{:?}", w.position());
        let mut w = Walker::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0, 5.5, 1);
        w.lock = true;
        w.motion_tick([0.0, 0.0, 0.5], &[], drop);
        assert!((w.position()[2] - 0.5).abs() < 1e-4 && !w.lock, "{:?}", w.position());
        // On flat ground (gap 0) the step is kept.
        let mut w = Walker::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0, 5.5, 1);
        w.motion_tick([0.0, 0.0, 0.5], &[], flat);
        assert!((w.position()[2] - 0.5).abs() < 1e-4);
    }
}
