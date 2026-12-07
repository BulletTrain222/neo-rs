//! Whinny riding (the user's request of 2026-12-07): a built-in mod, off by default, and not in
//! the original game. Square beside a roaming Whinny gets the hero on its back; the stick rides
//! it, faster than the hero runs, and Square again gets off. While riding, the hero sits on the
//! Whinny's back (character.rs `apply_seat`, drawn `ride_lift` higher by main.rs), the Whinny
//! follows the hero's place and facing and plays its own walk or run at the ride's speed, and
//! the hero's input is only the stick and Square. The chooser offers nothing else then (no
//! doors, talk, shops or save points). Anything that takes the hero gets him off: a hit, a
//! cutscene, a script hold, a talk, a world change, or a second player. A Whinny left off its
//! own ground walks back onto it before its routine runs again.
use super::*;
use neopets_sim::whinny;

/// How close a Whinny must be to offer the ride, across the ground and in height.
const REACH: f32 = 3.0;
const REACH_UP: f32 = 2.0;
/// The ride's top speed against the hero's own run.
const SPEED: f32 = 1.5;
/// How quickly the ride's speed follows the stick: a share of the gap each tick.
const EASE: f32 = 0.08;
/// How far to the side the hero steps down on getting off.
const STEP_OFF: f32 = 1.8;
/// The longest a Whinny walks home after a ride before it is put on its ground (ticks), and
/// how far from its ground it runs rather than walks.
const TROT_LIMIT: u32 = 1200;
const TROT_RUN: f32 = 8.0;
/// The hero's states the ride lasts through: standing, walking, running, and a jump or fall
/// (the jump itself is not offered).
const RIDE_STATES: std::ops::RangeInclusive<u8> = 1..=12;

/// The ride under way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mounted {
    /// The Whinny's character id and world, and its own navmesh.
    id: u64,
    pack: u32,
    home: Option<usize>,
    /// How much higher the hero is drawn, on the Whinny's back.
    lift: f32,
    /// The ride's speed now and at the top (world units a tick), and the stick's push.
    speed: f32,
    top: f32,
    push: f32,
}

/// A Whinny walking back onto its own ground after a ride: its character id, its navmesh, the
/// ticks so far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trot {
    id: u64,
    home: usize,
    ticks: u32,
}

/// How much higher the hero is drawn on a Whinny: the top of its back less the hero's seat.
/// The back is the Whinny's highest joint over the middle of its body (it and every joint above
/// it within a quarter of the body's length of the root, so the neck, head and ears are left
/// out), plus a little for the body over the bone; the seat is the hero's root less a tenth of
/// its height.
fn lift_onto(whinny: &crate::character::HeroAnim, hero: &crate::character::HeroAnim) -> f32 {
    let bones = whinny.bones();
    let rest = &bones.rest_position;
    let Some(&root) = rest.first() else { return 0.0 };
    let (lo, hi) = rest.iter().fold((f32::MAX, f32::MIN), |(lo, hi), r| (lo.min(r[2]), hi.max(r[2])));
    let reach = 0.25 * (hi - lo).max(0.1);
    let middle = |j: usize| (rest[j][2] - root[2]).abs() <= reach && rest[j][0].abs() < 0.3;
    let in_middle = |mut j: usize| {
        for _ in 0..rest.len() {
            if !middle(j) {
                return false;
            }
            match bones.parents.get(j).copied().flatten() {
                Some(p) if p != j => j = p,
                _ => return true,
            }
        }
        true
    };
    let back = (0..rest.len()).filter(|&j| in_middle(j)).map(|j| rest[j][1]).fold(root[1], f32::max);
    let seat = hero.bones().rest_position.first().map_or(1.0, |r| 0.9 * r[1]);
    (back + 0.08 * root[1] - seat).max(0.0)
}

impl Play {
    /// How much higher the hero is drawn, on the Whinny's back (0 off it).
    pub fn ride_lift(&self) -> f32 {
        self.mounted.map_or(0.0, |m| m.lift)
    }

    pub fn riding(&self) -> bool {
        self.mounted.is_some()
    }

    /// The ridden Whinny's character id.
    pub(super) fn ridden(&self) -> Option<u64> {
        self.mounted.map(|m| m.id)
    }

    /// The Whinnies the ride holds this tick (the ridden one and those walking home): their
    /// routine does not run.
    pub(super) fn ride_busy(&self) -> Vec<u64> {
        self.mounted.iter().map(|m| m.id).chain(self.trotting.iter().map(|t| t.id)).collect()
    }

    /// The ride is open: the mod on, one player only (no co-op, online or local), and nothing
    /// holding the hero (a script, a cutscene, a talk, a job).
    fn ride_allowed(&self) -> bool {
        self.whinny_riding
            && self.others.is_empty()
            && !self.net_follow
            && !self.net_apart
            && !self.coop_remote
            && !self.held
            && self.job.is_none()
            && !self.cut.is_some_and(|c| c.state != 0)
            && !self.dialogue_open
    }

    /// The rider's input: only the stick (always the run) and Square; the stick's push is kept
    /// for the ride's speed.
    pub(super) fn ride_input(&mut self, input: &mut HeroInput) {
        let Some(m) = self.mounted.as_mut() else { return };
        m.push = neopets_sim::hero::speed_value(input);
        *input = HeroInput { side: input.side, forward: input.forward, run: true, square: input.square, ..HeroInput::default() };
    }

    /// The roaming Whinny the hero may get on: the nearest in reach, wandering or fleeing.
    fn rideable_near(&self) -> Option<u64> {
        if std::env::var_os("NEOPETS_TRACE_WHINNYRIDE").is_some() && self.ticks % 10 == 0 {
            let h = self.player.loco.position();
            let near: Vec<String> = self.characters.iter().filter(|c| c.whinny.is_some() && c.pack == self.world.pack).map(|c| format!("{} {:.1} away {:?} held {} inactive {}", c.id, (c.position[0] - h[0]).hypot(c.position[2] - h[2]), c.whinny.as_ref().map(|w| w.mode), c.held, c.inactive)).collect();
            println!("WHINNYRIDE tick {}: allowed {} state {} carried {:?} airborne {} | {near:?}", self.ticks, self.ride_allowed(), self.player.loco.state, self.player.carried, self.player.loco.airborne());
        }
        if !self.ride_allowed() || !(1..=4).contains(&self.player.loco.state) || self.player.carried.is_some() || self.player.loco.airborne() {
            return None;
        }
        let h = self.player.loco.position();
        self.characters
            .iter()
            .filter(|c| c.pack == self.world.pack && !c.held && !c.inactive && c.walker.is_some() && c.whinny.as_ref().is_some_and(|w| w.rideable()))
            .filter(|c| !self.trotting.iter().any(|t| t.id == c.id))
            .map(|c| (c.id, (c.position[0] - h[0]).hypot(c.position[2] - h[2]), (c.position[1] - h[1]).abs()))
            .filter(|&(_, d, dy)| d < REACH && dy < REACH_UP)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, ..)| id)
    }

    /// The chooser's ride test: on a Whinny, "Get Off" claims Square; beside a roaming one,
    /// "Ride Whinny". Returns whether it claimed.
    pub(super) fn ride_offer_step(&mut self) -> bool {
        let on = self.mounted.is_some();
        let near = if on { None } else { self.rideable_near() };
        if !on && near.is_none() {
            return false;
        }
        self.buyable = None;
        self.buy_caption = None;
        match (self.square_now, near) {
            (true, Some(id)) => self.get_on(id),
            (true, None) => self.get_off(),
            (false, Some(_)) => self.buy_caption = Some(b"Ride Whinny".to_vec()),
            (false, None) => self.buy_caption = Some(b"Get Off".to_vec()),
        }
        true
    }

    /// On: the hero takes the Whinny's place and facing, his weapon put away; the Whinny leaves
    /// its navmesh while it carries him.
    fn get_on(&mut self, id: u64) {
        let pack = self.world.pack;
        let top = SPEED * self.player.hero.travel(4).max(0.05);
        let Some(c) = self.characters.iter_mut().find(|c| c.id == id) else { return };
        let home = c.walker.as_ref().and_then(|w| w.mesh);
        let lift = lift_onto(&c.anim, &self.player.hero);
        let pose = (c.position, c.facing);
        if let Some(wk) = c.walker.as_mut() {
            wk.assign_mesh(None, &self.world.navmeshes);
        }
        self.set_weapon_drawn(false);
        self.place_hero(pose);
        self.mounted = Some(Mounted { id, pack, home, lift, speed: 0.0, top, push: 0.0 });
        self.player.hero.set_seat(true);
        if std::env::var_os("NEOPETS_TRACE_WHINNYRIDE").is_some() {
            println!("WHINNYRIDE on tick {}: Whinny {id} at {:?}, home mesh {home:?}, lift {lift:.2}, top speed {top:.3}", self.ticks, pose.0);
        }
    }

    /// Off: the hero steps down to the Whinny's side where there is ground (else stays put and
    /// the Whinny steps back), and the Whinny's routine starts again from wandering, on its own
    /// ground, on a pen's ground it stands on, or after walking home.
    pub(super) fn get_off(&mut self) {
        let Some(m) = self.mounted.take() else { return };
        self.player.hero.set_seat(false);
        let (p, f) = (self.player.loco.position(), self.player.loco.facing);
        let side = [f[2], 0.0, -f[0]];
        let ground = |x: f32, z: f32| self.world.ground_at(x, z, p[1] + 2.5).filter(|y| (y - p[1]).abs() < 1.0).map(|y| [x, y, z]);
        let step = [1.0, -1.0].into_iter().find_map(|s| ground(p[0] + side[0] * STEP_OFF * s, p[2] + side[2] * STEP_OFF * s));
        let back = ground(p[0] - f[0] * STEP_OFF, p[2] - f[2] * STEP_OFF);
        if let Some(at) = step {
            self.place_hero((at, f));
        }
        let pens: Vec<usize> = self.world.pens.iter().flat_map(|pen| [pen.inner, pen.entrance]).collect();
        let Some(c) = self.characters.iter_mut().find(|c| c.id == m.id) else { return };
        if step.is_none() {
            c.position = back.unwrap_or(c.position);
        }
        if let Some(w) = c.whinny.as_mut() {
            w.after_ride();
        }
        c.anim.play(whinny::IDLE);
        c.anim.set_rate(1.0);
        let meshes = &self.world.navmeshes;
        let holds = |k: usize| meshes.get(k).is_some_and(|mesh| mesh.locate_full(c.position).is_some());
        let mesh = m.home.filter(|&h| holds(h)).or_else(|| pens.iter().copied().find(|&k| holds(k)));
        if let Some(wk) = c.walker.as_mut() {
            wk.place(c.position);
            wk.facing = c.facing;
            match (mesh, m.home) {
                (Some(k), _) => wk.assign_mesh(Some(k), meshes),
                (None, Some(home)) => self.trotting.push(Trot { id: m.id, home, ticks: 0 }),
                (None, None) => {}
            }
        }
        if std::env::var_os("NEOPETS_TRACE_WHINNYRIDE").is_some() {
            println!("WHINNYRIDE off tick {}: hero state {}, Whinny {} on mesh {mesh:?}, walking home {}", self.ticks, self.player.loco.state, m.id, mesh.is_none() && m.home.is_some());
        }
    }

    /// The rider's travel this tick, in place of the idle clip's root step: toward the top
    /// speed times the stick's push while the hero walks or runs, else toward a stop.
    pub(super) fn ride_speed_step(&mut self) {
        let moving = matches!(self.player.loco.state, 2..=4);
        let Some(m) = self.mounted.as_mut() else { return };
        let want = if moving { m.top * m.push.min(1.0) } else { 0.0 };
        m.speed += (want - m.speed) * EASE;
        if want == 0.0 && m.speed < 1e-3 {
            m.speed = 0.0;
        }
        self.player.root_step = [0.0, 0.0, m.speed];
    }

    /// Each tick before the Whinnies' routines: the ride ends if it may no longer go on, else
    /// the ridden Whinny stands under the hero, facing his way, walking or running at the
    /// ride's speed; the Whinnies walking home take their step.
    pub(super) fn ride_tick(&mut self) {
        self.trot_step();
        let Some(m) = self.mounted else { return };
        let state = self.player.loco.state;
        let whinny_here = self.characters.iter().any(|c| c.id == m.id && c.pack == self.world.pack && !c.held && !c.inactive && c.walker.is_some());
        if !(self.ride_allowed() && m.pack == self.world.pack && whinny_here && RIDE_STATES.contains(&state)) {
            self.get_off();
            return;
        }
        let (p, f) = (self.player.loco.position(), self.player.loco.facing);
        let Some(c) = self.characters.iter_mut().find(|c| c.id == m.id) else { return };
        c.position = p;
        c.facing = f;
        if let Some(wk) = c.walker.as_mut() {
            wk.place(p);
            wk.facing = f;
        }
        let (walk, run) = (c.anim.travel(whinny::WALK), c.anim.travel(whinny::RUN));
        let (id, rate) = if m.speed < 0.01 {
            (whinny::IDLE, 1.0)
        } else if walk > 1e-3 && m.speed < 0.5 * (walk + run) {
            (whinny::WALK, m.speed / walk)
        } else {
            (whinny::RUN, m.speed / run.max(1e-3))
        };
        if c.anim.clip_state().action != id {
            c.anim.play(id);
        }
        c.anim.set_rate(rate.clamp(0.4, 3.0));
        // NEOPETS_TRACE_WHINNYRIDE (diagnostic): the ride every 30 ticks.
        if std::env::var_os("NEOPETS_TRACE_WHINNYRIDE").is_some() && self.ticks % 30 == 0 {
            println!("WHINNYRIDE tick {}: at {:.1},{:.1},{:.1} state {state} speed {:.3} of {:.3} (push {:.2}), Whinny clip {id} rate {rate:.2} (walk {walk:.3}, run {run:.3})", self.ticks, p[0], p[1], p[2], m.speed, m.top, m.push);
        }
    }

    /// A Whinny off its own ground after a ride goes straight toward the nearest middle of one
    /// of its ground's triangles (running while far); its routine takes it again once it
    /// stands on that ground (or, after TROT_LIMIT ticks, it is put there).
    fn trot_step(&mut self) {
        if self.trotting.is_empty() {
            return;
        }
        let world = &self.world;
        let mut done = Vec::new();
        for t in self.trotting.iter_mut() {
            t.ticks += 1;
            let c = self.characters.iter_mut().find(|c| c.id == t.id && c.pack == world.pack && !c.inactive);
            let (Some(c), Some(mesh)) = (c, world.navmeshes.get(t.home)) else {
                done.push(t.id);
                continue;
            };
            let Some(wk) = c.walker.as_mut() else {
                done.push(t.id);
                continue;
            };
            let p = wk.position();
            let nearest = (0..mesh.len()).map(|k| mesh.centroid(k)).min_by(|a, b| ((a[0] - p[0]).powi(2) + (a[2] - p[2]).powi(2)).total_cmp(&((b[0] - p[0]).powi(2) + (b[2] - p[2]).powi(2))));
            let home = mesh.locate_full(p).is_some();
            if std::env::var_os("NEOPETS_TRACE_WHINNYRIDE").is_some() && (t.ticks % 60 == 0 || home) {
                println!("WHINNYRIDE trot tick {}: Whinny {} at {:.1},{:.1} home {home} after {} ticks, to {:?}", self.ticks, t.id, p[0], p[2], t.ticks, nearest.map(|q| [q[0].round(), q[2].round()]));
            }
            if home || t.ticks > TROT_LIMIT || nearest.is_none() || c.held {
                if !home {
                    if let Some(at) = nearest {
                        wk.place(at);
                        c.position = at;
                    }
                }
                wk.assign_mesh(Some(t.home), &world.navmeshes);
                done.push(t.id);
                continue;
            }
            // It runs while far from its ground and walks the last of the way.
            let far = nearest.is_some_and(|q| (q[0] - p[0]).hypot(q[2] - p[2]) > TROT_RUN);
            if let Some(goal) = nearest {
                wk.steer_to(goal, 0.2);
            }
            let clip = if far { whinny::RUN } else { whinny::WALK };
            if c.anim.clip_state().action != clip {
                c.anim.play(clip);
            }
            let ground = &world.ground;
            wk.motion_tick(c.root_step, &world.navmeshes, |x, z, cl| ground.as_ref().map_or((0.0, UP), |g| g.probe_normal(x, z, cl)));
            c.position = wk.position();
            c.facing = wk.facing;
        }
        self.trotting.retain(|t| !done.contains(&t.id));
    }

    /// Diagnostic (NEOPETS_DEV_WHINNY): the hero put 2 from the nearest roaming Whinny of this
    /// world, facing it.
    pub fn diag_beside_whinny(&mut self) {
        let h = self.player.loco.position();
        let pack = self.world.pack;
        let Some((id, q, f)) = self
            .characters
            .iter()
            .filter(|c| c.pack == pack && c.whinny.as_ref().is_some_and(|w| w.rideable()))
            .min_by(|a, b| (a.position[0] - h[0]).hypot(a.position[2] - h[2]).total_cmp(&(b.position[0] - h[0]).hypot(b.position[2] - h[2])))
            .map(|c| (c.id, c.position, c.facing))
        else {
            println!("WHINNYRIDE no roaming Whinny in world {pack}");
            return;
        };
        let at = [q[0] + f[2] * 2.0, q[1], q[2] - f[0] * 2.0];
        self.place_hero((at, [q[0] - at[0], 0.0, q[2] - at[2]]));
        println!("WHINNYRIDE hero put beside Whinny {id} at {q:?}");
    }
}
