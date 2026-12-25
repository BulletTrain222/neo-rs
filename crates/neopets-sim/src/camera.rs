//! The follow camera, mode 0 (SPEC-0027): profile tuning, right-stick spin and elevation, the
//! target distance, the eye on its sphere about the focus, the critically damped spring, the
//! chase and manual elevation, ground clearance, the eye wall push (through a caller hook) and
//! the R3 recentre, plus the load placement with the pull-in setter.
//! Profiles are selected by the ground kind under the hero; the line-of-sight timer and the
//! recentre's line test use the caller's segment query (`clear`).
//! The hold and the side lean frame the hero's target (the host's point). The eye pass after the
//! spring (contact list, failure flag, stuck timer, side swing) is `eye_pass` over the host's
//! primitives; the host's `push` hook is the occlusion clip of the recentre commit and the
//! pull-in setter (`eye_pass::occlusion_clip` in the app). Not covered: the script override profile, the turn leans of states 0x12 and
//! 0x17, the camera visibility test, scripted plays, shakes, the fade ramp and modes other than 0.

use crate::eye_pass::{eye_pass, EyeCtx, EyePrim, EyeState};
use crate::hero::Vec3;

/// SPEC-0027 Projection: focal length 512 on a 640 × 480 canvas, near 1, far 5280.
pub const FOCAL: f32 = 512.0;
pub const SCREEN: (f32, f32) = (640.0, 480.0);
pub const NEAR: f32 = 1.0;

/// The vertical field of view in radians: 2 atan(H / 2S), 50.2 degrees.
pub fn vertical_fov() -> f32 {
    2.0 * (SCREEN.1 / (2.0 * FOCAL)).atan()
}

/// One camera profile (SPEC-0027 Camera profile record): follow distance, default elevation,
/// spring stiffness, spin gain and decay, minimum eye height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub distance: f32,
    pub elevation: f32,
    pub stiffness: f32,
    pub spin_gain: f32,
    pub spin_decay: f32,
}

impl Profile {
    /// Profile 0, the main camera.
    pub const MAIN: Profile = Profile { distance: 10.0, elevation: 0.2, stiffness: 0.085, spin_gain: 0.005, spin_decay: 0.125 };

    /// Profiles 0 to 3 (main, interior, small room, special); only distance and elevation
    /// differ.
    pub fn table(index: usize) -> Profile {
        let (distance, elevation) = [(10.0, 0.2), (9.0, 0.25), (10.0, 0.2), (15.0, 0.6)][index.min(3)];
        Profile { distance, elevation, ..Self::MAIN }
    }

    /// The profile chosen by the ground kind (entry +0x38) under the hero: 3 gives 2, 4 gives
    /// 1, 5 or 6 give 3, any other value 0.
    pub fn for_ground(kind: u32) -> usize {
        match kind {
            3 => 2,
            4 => 1,
            5 | 6 => 3,
            _ => 0,
        }
    }

    fn damping(&self) -> f32 {
        2.0 * self.stiffness.sqrt()
    }
}

/// Ground clearance above the eye's ground (0x2DB3C4) and the 0.65 distance factor (0x2DB3F0).
const CLEARANCE: f32 = 2.0;
const DISTANCE_SHRINK: f32 = 0.65;
/// The eye's push radius (0x2DB400), used by the caller's wall hook.
pub const EYE_RADIUS: f32 = 1.25;

/// Polar (r, yaw, elevation) of an offset (SPEC-0027 Polar convention).
pub fn polar(v: Vec3) -> [f32; 3] {
    let r = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if r == 0.0 {
        return [0.0; 3];
    }
    [r, v[2].atan2(v[0]), std::f32::consts::FRAC_PI_2 - (v[1] / r).clamp(-1.0, 1.0).acos()]
}

/// The inverse: (r cos yaw cos e, r sin e, r sin yaw cos e).
pub fn sphere(p: [f32; 3]) -> Vec3 {
    let [r, yaw, e] = p;
    [r * yaw.cos() * e.cos(), r * e.sin(), r * yaw.sin() * e.cos()]
}

fn wrap(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let mut a = a % TAU;
    if a > PI {
        a -= TAU;
    } else if a < -PI {
        a += TAU;
    }
    a
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Converter A (SPEC-0027 Pad-axis converters): centre 127.5, dead zone 40, range ±87.5.
pub fn converter_a(byte: u8) -> f32 {
    let d = byte as f32 - 127.5;
    if d > 40.0 {
        d - 40.0
    } else if d < -40.0 {
        d + 40.0
    } else {
        0.0
    }
}

/// This build's mouse look: the highest and lowest elevation the mouse sets (radians).
const MOUSE_ELEVATION: f32 = 1.4;

/// This build's Camera turning option: the elevation a full up or down push of the right stick
/// turns in a tick (radians), as the mouse turns it (see `FollowCamera::update`, Step 7).
const STICK_PITCH: f32 = 0.025;

/// This build's Camera turning option: while the player turns the camera, the stuck timer's
/// recentre waits until the eye has been held this many ticks in a row (1 s).
const JAM_WAIT: u32 = 60;

/// The camera's pad input for one tick: the right-stick bytes (0 to 255; X right = 255, Y up =
/// 0) and the R3 held and pressed bits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPad {
    pub right_x: u8,
    pub right_y: u8,
    pub r3_held: bool,
    pub r3_pressed: bool,
    /// This build's mouse look: the turn this tick in radians, [yaw, elevation], applied to the
    /// eye directly (no stick rate cap and no spin lag); the elevation it sets is kept while
    /// the hero moves, until a recentre. Signs as the right stick's: positive yaw as the stick
    /// pushed left, positive elevation as the stick pushed up.
    pub mouse: [f32; 2],
    /// Online (this build's; bug reports 440 and 441): where an online joiner's own camera faced
    /// after its tick, as `Camera::face_yaw`'s yaw. The host turns that player's camera to it after
    /// the update, so both sides move the player the same way (the joiner's mouse turns never
    /// reached the host's copy of its camera). None: the camera as it is.
    pub yaw: Option<f32>,
}

impl Default for CameraPad {
    fn default() -> Self {
        Self { right_x: 128, right_y: 128, r3_held: false, r3_pressed: false, mouse: [0.0; 2], yaw: None }
    }
}

/// What the camera reads of the followed hero (its previous tick's pose).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Followed {
    pub position: Vec3,
    pub facing: Vec3,
    /// The movement heading: the way the stick points while he walks or runs, else his facing. The camera reset goes
    /// behind it (SPEC-0027 Recentre pass, corrected 2026-12: the two differ while he turns).
    pub heading: Vec3,
    pub height: f32,
    /// Recentring gate T: the hero moved in its last motion step and is not in state 1.
    pub moving: bool,
    /// Ground kind of the patch the hero stands on (None: no patch this tick).
    pub ground_kind: Option<u32>,
    /// A camera-locked hero state (Follow camera step 9), and the hero's last step length.
    pub locked: bool,
    pub step: f32,
    /// The hero is in player state 0x12, pushing or pulling a block (the turn lean, R-0271).
    pub pushing: bool,
    /// The Strafe lock-on mod's enemy (this build's own; neopets-sim lock_on.rs): its aim point.
    /// The camera swings behind the hero to face it (`LOCK_TURN` of the way a tick), its sideways
    /// turn from the stick and mouse and its lean toward the target are off meanwhile.
    pub lock_at: Option<Vec3>,
}

/// The Strafe lock-on mod: the share of the way the camera's yaw turns toward behind the hero
/// (facing the locked enemy) each tick.
pub const LOCK_TURN: f32 = 0.12;

impl Followed {
    pub fn focus(&self) -> Vec3 {
        add(self.position, [0.0, self.height, 0.0])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FollowCamera {
    pub profile: Profile,
    pub eye: Vec3,
    pub focus: Vec3,
    /// Target polar P and current polar C (spun yaw).
    pub target: [f32; 3],
    pub current: [f32; 3],
    velocity: Vec3,
    /// Spin value I (radians per tick).
    pub spin: f32,
    /// Elevation target t_e, manual elevation m and the sticky manual flag.
    pub elevation_target: f32,
    /// The negation test of the elevation target (the host's word; SPEC-0027).
    pub negate_elevation: bool,
    pub manual: f32,
    pub manual_flag: bool,
    side_offset: f32,
    /// The side target the offset glides toward (kept unchanged through the hold).
    side_target: f32,
    /// The blended transition (mode 8), while it runs.
    pub blend: Option<Blend>,
    /// The hold counter, and the hero's target (the host's point; SPEC-0027 Hold and lean terms).
    hold: u32,
    pub target_point: Option<Vec3>,
    r3_latch: bool,
    profile_index: Option<usize>,
    /// Consecutive ticks with the eye-to-focus line blocked.
    blocked: u32,
    /// The eye pass words (contact list, failure flags, stuck counter, side swing).
    pub eye_state: EyeState,
    /// The previous tick's final eye (0xF0).
    pub prev_eye: Vec3,
    /// The eye motion direction (0x100): unit(eye after the spin step - previous eye), written
    /// before the spring; cleared by camera reset (so by the pull-in setter and the recentre) and
    /// by the clearance slide. The eye pass reads it as its heading (SPEC-0027 L80).
    pub heading: Vec3,
    /// Diagnostic (NEOPETS_TRACE_EYE): the last recentre pass, (trigger, pick): trigger 1 the
    /// stuck timer, 2 the blocked line, 3 R3; pick 0 behind, 1 front, 2 behind shrunk. And the
    /// count of front picks.
    pub last_recentre: (u8, u8),
    pub front_picks: u32,
    /// This build's option (the host's Camera turning, Free): while the right stick is pushed
    /// (either way, up and down too) the eye goes through walls (no eye pass); while it has been
    /// pushed within the last 150 ticks, the line-of-sight timer does not run the recentre pass
    /// (its count starts again after) and the stuck timer only after a 1 s jam. Off (the default
    /// here) is SPEC-0027's rule.
    pub steer_waits: bool,
    steered: u32,
    /// This build's mouse look: the elevation the mouse set, as an offset over the profile's
    /// default, kept by the chase while the hero moves (cleared by a recentre).
    mouse_pitch: f32,
    /// Consecutive ticks the eye pass has held the eye (the stuck counter running or just run
    /// out), for the option's jam rescue.
    jammed: u32,
    /// The hero's fade level, 0 clear to 128 whole (Fade ramp).
    pub fade: f32,
}

impl FollowCamera {
    /// Follow step 12, the Fade ramp: the hero is clear while the eye is nearer than 1.7, half seen up to 5.0 and whole
    /// from there; the level moves 5 a tick, but for going clear at once.
    pub fn fade_step(&mut self) {
        let d = sub(self.focus, self.eye);
        let v = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if v < 1.7 {
            self.fade = 0.0;
            return;
        }
        let target = if v < 5.0 { (v - 1.7) / 3.3 * 128.0 } else { 128.0 };
        self.fade += (target - self.fade).clamp(-5.0, 5.0);
    }

    /// The camera moved by `d` with everything it follows (docs/EDITOR-ROADMAP.md part 104, this build's own: the hero
    /// walking across a joined edge into the next of the user's worlds keeps his camera as it was, in the new world's
    /// frame). Its polar state, spin and timers are kept; the eye pass's contacts are let go.
    pub fn shift(&mut self, d: Vec3) {
        for p in [&mut self.eye, &mut self.focus, &mut self.prev_eye] {
            *p = add(*p, d);
        }
        if let Some(t) = self.target_point.as_mut() {
            *t = add(*t, d);
        }
        if let Some(b) = self.blend.as_mut() {
            b.pivot = add(b.pivot, d);
        }
        self.eye_state.contacts.clear();
    }

    /// The attach of SPEC-0027 Placement (boot and world load, hook flag 1): the eye at the
    /// position minus d times the facing, through the pull-in setter, then camera reset.
    /// `ground(x, z, ceiling)` is the SPEC-0018 probe; `push` is the eye wall push.
    pub fn attach(hero: &Followed, ground: impl Fn(f32, f32, f32) -> f32, push: impl Fn(&mut Vec3)) -> Self {
        let mut cam = Self {
            profile: Profile::MAIN,
            eye: [0.0; 3],
            focus: hero.focus(),
            target: [0.0; 3],
            current: [0.0; 3],
            velocity: [0.0; 3],
            spin: 0.0,
            elevation_target: 0.0,
            negate_elevation: false,
            manual: 0.0,
            manual_flag: false,
            side_offset: 0.0,
            side_target: 0.0,
            blend: None,
            hold: 0,
            target_point: None,
            r3_latch: false,
            profile_index: None,
            blocked: 0,
            eye_state: EyeState::default(),
            prev_eye: [0.0; 3],
            heading: [0.0; 3],
            last_recentre: (0, 0),
            front_picks: 0,
            steer_waits: false,
            steered: 0,
            mouse_pitch: 0.0,
            jammed: 0,
            fade: 128.0,
        };
        cam.select_profile(hero);
        let d = cam.target_distance(0.0);
        let f = hero.facing;
        let wanted = sub(hero.position, [d * f[0], 0.0, d * f[2]]);
        cam.pull_in(hero, wanted, ground, push);
        cam
    }

    /// The pull-in setter: the eye drops to the focus height, its horizontal offset is halved
    /// when the ground there rises more than 5 above the focus, then the wall push and reset.
    pub fn pull_in(&mut self, hero: &Followed, wanted: Vec3, ground: impl Fn(f32, f32, f32) -> f32, push: impl Fn(&mut Vec3)) {
        let f = hero.focus();
        let mut e = [wanted[0], f[1], wanted[2]];
        if ground(e[0], e[2], f[1] + 5.0) > f[1] + 5.0 {
            e = [f[0] + 0.5 * (e[0] - f[0]), f[1], f[2] + 0.5 * (e[2] - f[2])];
        }
        push(&mut e);
        self.eye = e;
        self.focus = f;
        self.reset();
    }

    /// The world-load attach and the return to normal (SPEC-0027 Placement after a load or
    /// restart, Pose setter with pull-in): the eye the target distance behind the hero's facing,
    /// then the pull-in (level with the focus, halved under high ground), the wall push and reset.
    /// The earlier 5 units at the feet started the camera low and looking up, then it crept back
    /// for about 200 ticks (user's report 26).
    pub fn place_behind(&mut self, hero: &Followed, ground: impl Fn(f32, f32, f32) -> f32, push: impl Fn(&mut Vec3)) {
        self.select_profile(hero);
        let d = self.target_distance(0.0);
        let f = hero.facing;
        let wanted = sub(hero.position, [d * f[0], 0.0, d * f[2]]);
        self.pull_in(hero, wanted, ground, push);
    }

    /// SetToNormalCamera(distance, angle, release) (SPEC-0027 Return to normal with an angle):
    /// eye = feet + distance x unit(A cos(angle) + B sin(angle)), A the facing and B its first row
    /// (0, 1, 0) x A, then the pull-in. Angle 0 is in front of the hero.
    pub fn place_orbit(&mut self, hero: &Followed, distance: f32, angle: f32, ground: impl Fn(f32, f32, f32) -> f32, push: impl Fn(&mut Vec3)) {
        self.select_profile(hero);
        let a = hero.facing;
        let b = [a[2], 0.0, -a[0]];
        let (c, s) = (angle.cos(), angle.sin());
        let w = [a[0] * c + b[0] * s, a[1] * c, a[2] * c + b[2] * s];
        let l = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt().max(1e-6);
        let wanted = [hero.position[0] + distance * w[0] / l, hero.position[1] + distance * w[1] / l, hero.position[2] + distance * w[2] / l];
        self.pull_in(hero, wanted, ground, push);
    }

    /// Camera reset: spin cleared, both polars from the eye, t_e and m its elevation.
    pub fn reset(&mut self) {
        self.spin = 0.0;
        let p = polar(sub(self.eye, self.focus));
        self.target = p;
        self.current = p;
        self.elevation_target = p[2];
        self.manual = p[2];
        self.prev_eye = self.eye;
        self.heading = [0.0; 3];
        self.eye_state.swing_ticks = 0;
    }

    /// Target distance: profile distance × (1 − 0.65 sin² e) + side offset; e ≤ 0 drops the
    /// 0.65 term.
    /// SPEC-0027 Blended transition, the entry: the pivot is the follow focus; no placement, no pivot step.
    pub fn start_blend(&mut self, radius: f32, offset: f32, height: f32, fraction: f32) {
        self.blend = Some(Blend { pivot: self.focus, distance: (radius * radius + height * height).sqrt(), offset, elevation: (height / radius).asin(), fraction, latched: false });
    }

    /// Mode 8's update: the contact pass (a hit latches the camera in place: SPEC-0027 Blocked
    /// latch, R-0274, the pushes are discarded and the entry position is written back), then
    /// distance, yaw and elevation each blended by the fraction toward the hero's forward row plus
    /// the offset.
    pub fn blend_step(&mut self, facing: Vec3, push: impl Fn(&mut Vec3)) {
        let Some(mut b) = self.blend else { return };
        if b.latched {
            return;
        }
        let before = self.eye;
        push(&mut self.eye);
        if self.eye != before {
            self.eye = before;
            b.latched = true;
            self.blend = Some(b);
            return;
        }
        let c = polar(sub(self.eye, b.pivot));
        let k = b.fraction;
        let mut yaw = facing[2].atan2(facing[0]) + b.offset;
        // The sign test, not a shortest arc: opposite signs shift the desired yaw by a full turn.
        if (c[1] < 0.0) != (yaw < 0.0) {
            yaw += if yaw < 0.0 { std::f32::consts::TAU } else { -std::f32::consts::TAU };
        }
        let mix = |old: f32, want: f32, snap: f32| {
            let new = old * (1.0 - k) + want * k;
            if (new - want).abs() < snap { want } else { new }
        };
        let now = [mix(c[0], b.distance, 0.1), mix(c[1], yaw, 1e-6), mix(c[2], b.elevation, 1e-6)];
        self.eye = add(b.pivot, sphere(now));
        self.focus = b.pivot;
        self.velocity = [0.0; 3];
        self.blend = Some(b);
    }

    pub fn target_distance(&self, e: f32) -> f32 {
        let shrink = if e > 0.0 { 1.0 - DISTANCE_SHRINK * e.sin() * e.sin() } else { 1.0 };
        self.profile.distance * shrink + self.side_offset
    }

    /// Step 2: the profile follows the ground kind; with no ground patch it is kept.
    fn select_profile(&mut self, hero: &Followed) {
        if let Some(kind) = hero.ground_kind {
            let index = Profile::for_ground(kind);
            if self.profile_index != Some(index) {
                self.profile_index = Some(index);
                self.profile = Profile::table(index);
            }
        }
    }

    /// One follow tick (SPEC-0027 Follow camera, steps 2 to 11). `clear(a, b)` is the
    /// sight-line test (the segment query with the restriction flag set, then the line-of-sight
    /// sweep); `line(a, b)` is the segment query alone, the recentre pass's line test.
    pub fn update(
        &mut self,
        hero: &Followed,
        mut pad: CameraPad,
        ground: impl Fn(f32, f32, f32) -> f32,
        clearance: impl Fn(f32, f32, f32) -> f32,
        push: impl Fn(&mut Vec3),
        gather: impl Fn(Vec3) -> Vec<EyePrim>,
        clear: impl Fn(Vec3, Vec3) -> bool,
        line: impl Fn(Vec3, Vec3) -> bool,
    ) {
        self.select_profile(hero);
        // The Strafe lock-on mod: no sideways turn by the stick or mouse while locked.
        if hero.lock_at.is_some() {
            pad.right_x = 128;
            pad.mouse[0] = 0.0;
        }
        // The camera's back direction, from the previous tick's rows.
        let back = sub(self.eye, self.focus);
        // Step 3: stick value s and spin input D (no leans yet).
        let s = -converter_a(pad.right_y) / 87.5;
        let b = -converter_a(pad.right_x) / 87.5;
        // The hold: a pushed stick re-arms it for 150 ticks, the side offset and lean cleared meanwhile.
        let base = b * b.abs();
        let mouse_moved = pad.mouse != [0.0; 2];
        if base != 0.0 || pad.mouse[0] != 0.0 {
            self.hold = 150;
        }
        self.steered = if base != 0.0 || s != 0.0 || mouse_moved { 150 } else { self.steered.saturating_sub(1) };
        // This build's Camera turning option (Free): while the player pushes the camera, it goes
        // through walls (the eye pass is skipped; the ground clearance still runs).
        let forcing = self.steer_waits && (base != 0.0 || s != 0.0 || mouse_moved);
        let mut lean = 0.0;
        if self.hold >= 1 {
            self.hold -= 1;
            self.side_offset = 0.0;
        } else if hero.lock_at.is_some() {
            self.side_target = 0.0;
        } else {
            let (forward, first) = self.rows();
            let (l, side) = lean_terms(hero.position, self.target_point, forward, first);
            lean = l;
            self.side_target = side;
        }
        // SPEC-0027 state 0x12 turn lean (R-0271): only while the hero pushes or pulls a block and
        // the drift base is zero.
        if hero.pushing && base == 0.0 {
            let (forward, first) = self.rows();
            lean += push_lean(hero.facing, forward, first);
        }
        // The glide runs on every call, also in the hold, so a hold tick leaves the offset at
        // min(side target, 0.1) (SPEC-0027 Hold and lean terms).
        self.side_offset += (self.side_target - self.side_offset).clamp(-0.1, 0.1);
        let mut d = base + lean;
        d *= d.abs();
        if d > 0.99 {
            d = 1.3;
        } else if d < -0.99 {
            d = -1.3;
        }
        // Step 4: target distance from the elevation stored on the previous tick.
        self.target[0] = self.target_distance(self.current[2]);
        // Step 5: focus.
        self.focus = hero.focus();
        // Step 6: spin, then the eye's polar about the new focus with the yaw spun.
        let p = self.profile;
        self.spin = self.spin + d * p.spin_gain - self.spin * p.spin_decay + self.eye_state.swing_step();
        let mut c = polar(sub(self.eye, self.focus));
        c[1] = wrap(c[1] + self.spin + pad.mouse[0]);
        self.current = c;
        // This build's Camera turning option (Free): the stick's up and down turns the elevation
        // as the mouse does, up to STICK_PITCH a tick (s x |s|, finer near the middle), and it
        // stays where it is left until a recentre. The original's offset in Step 7 is gone then:
        // under the ground clearance's slide, which sets the manual elevation back to the eye's
        // own every tick, a full push took 4.5 s to look up while standing and stopped at 0.8
        // below the profile's while walking, where the mouse looks up at once (user report 361).
        let (s, turn) = if self.steer_waits { (0.0, pad.mouse[1] + s * s.abs() * STICK_PITCH) } else { (s, pad.mouse[1]) };
        // Step 7: elevation target.
        if !hero.moving && self.manual_flag {
            self.manual_step(s);
        } else {
            self.chase_step(s, hero.moving);
        }
        // This build's mouse look: the elevation turned at once, kept by the chase.
        if turn != 0.0 {
            let e = (c[2] + turn).clamp(-MOUSE_ELEVATION, MOUSE_ELEVATION);
            c[2] = e;
            self.current = c;
            self.elevation_target = e;
            self.manual = e;
            self.target[2] = e;
            self.mouse_pitch = e - self.profile.elevation * if self.negate_elevation { -1.0 } else { 1.0 };
        }
        // Step 8: the eye on its sphere (distance and elevation unchanged, yaw spun).
        self.eye = add(self.focus, sphere(c));
        // Step 9: in normal states the target yaw is the eye's own yaw; in a camera-locked state, the yaw
        // of the camera's back direction, and with no spin the eye moves rigidly with the hero.
        let v = sub(self.eye, self.focus);
        self.target[1] = v[2].atan2(v[0]);
        if hero.locked {
            self.target[1] = back[2].atan2(back[0]);
        }
        // The Strafe lock-on mod: the yaw glides toward the back direction from the enemy through
        // the hero, so the hero and the enemy are both in view.
        if let Some(at) = hero.lock_at {
            let b = [hero.position[0] - at[0], hero.position[2] - at[2]];
            if b[0] * b[0] + b[1] * b[1] > 1e-6 {
                let want = b[1].atan2(b[0]);
                self.target[1] = wrap(self.target[1] + LOCK_TURN * wrap(want - self.target[1]));
            }
        }
        if hero.locked {
            let far = add(self.focus, sphere([self.target[0] + 2.0, self.target[1], self.target[2]]));
            if !clear(far, self.focus) && c[0] < self.target[0] {
                self.target[0] = c[0] + hero.step.max(0.1);
            }
            if d == 0.0 {
                self.eye = add(self.focus, sphere(self.target));
                self.velocity = [0.0; 3];
            }
        }
        // The eye motion direction, before the spring.
        let m = sub(self.eye, self.prev_eye);
        let ml = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt();
        self.heading = if ml > 1e-9 { m.map(|c| c / ml) } else { [0.0; 3] };
        // Step 10: spring toward T = F + sphere(P).
        let t = add(self.focus, sphere(self.target));
        let (k, damping) = (p.stiffness, p.damping());
        for i in 0..3 {
            self.velocity[i] += -k * (self.eye[i] - t[i]) - damping * self.velocity[i];
        }
        // The contact-normal exception (SPEC-0027 Eye frozen against a remembered wall): with the
        // hero idle and the stuck counter 0, the move is skipped when the velocity has a
        // non-positive dot with any listed contact normal.
        let v = self.velocity;
        let pinned = !hero.moving
            && self.eye_state.stuck == 0
            && self.eye_state.contacts.iter().any(|(n, _)| n[0] * v[0] + n[1] * v[1] + n[2] * v[2] <= 0.0);
        if !pinned {
            self.eye = add(self.eye, v);
        }
        // Step 11: ground clearance, the eye pass with its stuck timer, R3 recentre.
        // The clearance probes the current world, then the other resident world when the first
        // finds nothing (SPEC-0027 Ground clearance; SPEC-0018 Camera position queries).
        self.clear_ground(&clearance, forcing.then_some(hero.position[1]));
        if forcing {
            // (The Free option, the camera pushed: no wall contacts and no stuck count.)
            self.eye_state.reset_flags();
            self.eye_state.contacts.clear();
        } else {
            let prims = gather(self.eye);
            let (forward, first) = self.rows();
            let ctx = EyeCtx { focus: self.focus, forward, first, moving: hero.moving, hold: self.hold > 0, heading: self.heading, clear: &clear };
            eye_pass(&mut self.eye_state, &mut self.eye, &mut self.velocity, &prims, &ctx);
        }
        // (This build's Camera turning option: no line-of-sight recentre while the player turns the
        // camera, and the stuck timer's only once the eye has been jammed for a whole second; with
        // none at all a camera turned in between posts stayed stuck there: user report 172.)
        let steering = self.steer_waits && self.steered > 0;
        let recover = self.eye_state.finish(&mut self.eye, self.prev_eye);
        if self.stuck_recentre(recover, steering) {
            self.recentre(hero, &ground, &push, &line);
            self.last_recentre.0 = 1;
        }
        // Line-of-sight timer: the 61st consecutive blocked tick runs the recentre pass.
        if steering || clear(self.eye, self.focus) {
            self.blocked = 0;
        } else {
            self.blocked += 1;
            if self.blocked > 60 {
                self.blocked = 0;
                self.recentre(hero, &ground, &push, &line);
                self.last_recentre.0 = 2;
            }
        }
        if !pad.r3_held && self.r3_latch {
            self.r3_latch = false;
        }
        if pad.r3_pressed && !self.r3_latch {
            self.recentre(hero, &ground, &push, &line);
            self.last_recentre.0 = 3;
        }
        self.prev_eye = self.eye;
    }

    /// Whether the stuck timer runs the recentre pass this tick: when it recovers (SPEC-0027), or
    /// with the Camera turning option while the player turns the camera, once the eye has been
    /// held (the stuck counter running or just run out) more than `JAM_WAIT` ticks in a row.
    fn stuck_recentre(&mut self, recover: bool, steering: bool) -> bool {
        self.jammed = if recover || self.eye_state.stuck > 0 { self.jammed + 1 } else { 0 };
        let go = if steering { self.jammed > JAM_WAIT } else { recover };
        if go {
            self.jammed = 0;
        }
        go
    }

    fn chase_step(&mut self, s: f32, moving: bool) {
        // The target is negated while the hero hangs under a panel (state 21, sub-mode 4). (This
        // build: plus the elevation the mouse set.)
        let goal = (self.profile.elevation + s) * if self.negate_elevation { -1.0 } else { 1.0 } + self.mouse_pitch;
        let step = if s.abs() > 0.99 { 0.0175 } else { 0.01 };
        let diff = goal - self.elevation_target;
        self.elevation_target = if diff.abs() < step { goal } else { self.elevation_target + step * diff.signum() };
        if self.target[0] > 0.1 {
            self.target[2] = self.elevation_target;
            self.manual = self.elevation_target;
        }
        self.manual_flag = !moving && s != 0.0;
    }

    fn manual_step(&mut self, s: f32) {
        let k = if s.abs() > 0.99 { 0.0175 } else { 0.01 };
        if s > 0.0 {
            self.manual = if self.manual < 1.5 { self.manual + k * s * s.abs() } else { 1.5 };
        } else if s < 0.0 {
            self.manual = if self.manual > -1.5 { self.manual + k * s * s.abs() } else { -1.5 };
        }
        self.target[2] = self.manual;
        self.elevation_target = self.manual;
    }

    /// Ground clearance: the eye stays 2.0 above the ground under it, sliding toward the focus
    /// when the focus is higher, or rising straight up otherwise.
    /// `floor` (the Free option, the camera pushed through walls): the hero's feet height. The
    /// probe's ceiling is then 2.5 above the eye or the focus, whichever is higher, and with no
    /// ground found under it (outside a room, where nothing is) the floor stands in, so the eye
    /// neither drops below the floor the hero stands on nor is thrown up onto a roof.
    fn clear_ground(&mut self, ground: &impl Fn(f32, f32, f32) -> f32, floor: Option<f32>) {
        let e = self.eye;
        let mut h = match floor {
            Some(_) => ground(e[0], e[2], e[1].max(self.focus[1]) + 2.5),
            None => ground(e[0], e[2], e[1] + 2.5),
        };
        if let Some(fl) = floor {
            if h < -1.0e8 || h > e[1].max(self.focus[1]) + 2.5 {
                h = fl;
            }
        }
        // Ground more than 5 above the focus (the recentre's buried test), with a floor under the eye at most that
        // high: the eye has gone up through a ceiling, and what it found is the floor of the room above. The eye keeps
        // to the floor the hero is over, so it comes back down. Before, it was lifted onto the floor above and kept
        // there: in 1122's waves room a Brute carried the hero up and threw him, the eye went into the ceiling, and it
        // stayed over the arena's floor as he walked on below, the screen dark red (user report 397, "my camera gets
        // stuck on the floor above me"). This build's own rule; SPEC-0027's clearance has no floor above the hero.
        if floor.is_none() && h > self.focus[1] + 5.0 {
            let below = ground(e[0], e[2], self.focus[1] + 2.5);
            if below > -1.0e8 && below < h - 2.0 * CLEARANCE {
                h = below;
            }
        }
        if h < -1.0e8 || e[1] >= h + CLEARANCE {
            return;
        }
        let f = self.focus;
        if f[1] > e[1] && h + CLEARANCE < f[1] {
            let t = (h + CLEARANCE - e[1]) / (f[1] - e[1]);
            self.eye = add(e, sub(f, e).map(|c| c * t));
            // The slide writes the previous eye too and clears the motion direction.
            self.prev_eye = self.eye;
            self.heading = [0.0; 3];
            let p = polar(sub(self.eye, f));
            self.current = p;
            self.target = p;
            self.elevation_target = p[2];
            self.manual = p[2];
        } else {
            self.eye[1] = h + CLEARANCE;
        }
    }

    /// The recentre pass: the eye behind the hero at the default elevation, or in front when
    /// the line from behind is blocked, shrunk toward the focus by 0.25 while its line is
    /// blocked or it is buried (ground more than 5 above the focus), then the wall push and
    /// camera reset. When both candidates are blocked the behind one is shrunk (Medium).
    /// `line(a, b)` is the world segment query alone (restriction flag set), not the sight
    /// line's sweep: a sphere, box or wall group that blocks only the sight line does not move
    /// the eye in front (SPEC-0027 Recentre pass, the two blocked tests; bug report 168).
    pub fn recentre(
        &mut self,
        hero: &Followed,
        ground: &impl Fn(f32, f32, f32) -> f32,
        push: &impl Fn(&mut Vec3),
        line: &impl Fn(Vec3, Vec3) -> bool,
    ) {
        self.r3_latch = true;
        self.manual_flag = false;
        self.mouse_pitch = 0.0;
        let before = self.eye;
        let f = self.focus;
        let d = self.target_distance(self.current[2]);
        // The spring velocity is zeroed on every pass, before any test.
        self.velocity = [0.0; 3];
        let elevation = self.profile.elevation;
        self.elevation_target = elevation;
        // Either test blocks: the line from the focus, or the buried probe (ground more than 5
        // above the focus under a ceiling 5 above it).
        let blocked = |e: Vec3| !line(e, f) || ground(e[0], e[2], f[1] + 5.0) > f[1] + 5.0;
        let flat = |sign: f32| [sign * d * hero.heading[0], 0.0, sign * d * hero.heading[2]];
        let front = {
            let q = polar(flat(1.0));
            [q[0], q[1], elevation]
        };
        // The shrink: a pass runs only while r is above 1.0 (a loop guard, not a floor), so the
        // last radius can be in (0.75, 1.0] and is not tested.
        let shrink = |mut p: [f32; 3]| {
            while p[0] > 1.0 {
                if !blocked(add(f, sphere(p))) {
                    break;
                }
                p[0] -= 0.25;
            }
            p
        };
        let behind = {
            let q = polar(flat(-1.0));
            [q[0], q[1], elevation]
        };
        let (p, pick) = if !blocked(add(f, sphere(behind))) {
            (shrink(behind), 0)
        } else if !blocked(add(f, flat(1.0))) {
            // The front point is tested flat at the focus height; the elevated eye is used untested.
            (front, 1)
        } else {
            (shrink(behind), 2)
        };
        self.last_recentre = (0, pick);
        self.front_picks += u32::from(pick == 1);
        let commit = |c: &mut Self, p: [f32; 3]| {
            c.eye = add(f, sphere(p));
            push(&mut c.eye);
            let v = sub(c.eye, f);
            (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() >= 0.1
        };
        // The second pass (the committed eye closer than 0.1 to the focus) tries the front
        // candidate only; if that fails too the remembered eye is restored. Reset always runs.
        if !commit(self, p) && !commit(self, shrink(front)) {
            self.eye = before;
        }
        self.reset();
    }

    /// The view rows: forward from the eye to the focus, and the row R = up × forward.
    /// The camera's yaw: the polar angle of the eye about the focus (`polar`'s second part).
    pub fn yaw(&self) -> f32 {
        let b = sub(self.eye, self.focus);
        b[2].atan2(b[0])
    }

    /// Online (bug reports 440 and 441): the eye turned about the focus to `yaw` (as `yaw` gives
    /// it), its distance across and its height kept, with the yaw the next tick starts from.
    pub fn face_yaw(&mut self, yaw: f32) {
        let b = sub(self.eye, self.focus);
        let r = b[0].hypot(b[2]);
        if !yaw.is_finite() || r < 1e-4 {
            return;
        }
        self.eye = [self.focus[0] + r * yaw.cos(), self.eye[1], self.focus[2] + r * yaw.sin()];
        self.current[1] = yaw;
    }

    pub fn rows(&self) -> (Vec3, Vec3) {
        let v = sub(self.focus, self.eye);
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(f32::MIN_POSITIVE);
        let f = v.map(|c| c / l);
        let r = [f[2], 0.0, -f[0]];
        (f, r)
    }
}

/// The blended transition's stored values (SPEC-0027 mode 8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blend {
    pub pivot: Vec3,
    distance: f32,
    offset: f32,
    elevation: f32,
    fraction: f32,
    latched: bool,
}

/// SPEC-0027 state 0x12 turn lean (R-0271): with u the hero's body forward vector as it is (not
/// negated, not flattened), d = u . camera forward and s = u . camera first row, the lean is
/// (1 - d) / 2 x 10.0, negated when s > 0.
fn push_lean(u: Vec3, forward: Vec3, first: Vec3) -> f32 {
    let d = dot(u, forward);
    let s = dot(u, first);
    let lean = (1.0 - d) / 2.0 * 10.0;
    if s > 0.0 { -lean } else { lean }
}

/// SPEC-0027 Hold and lean terms: the side lean (1 - d) / 2 x 2.5, negated when the target lies on the first
/// row's side, and the side target (|s| - 2.0, at most 10.0, while d is below 0.5). No target: both 0.
fn lean_terms(hero: Vec3, target: Option<Vec3>, forward: Vec3, first: Vec3) -> (f32, f32) {
    let Some(t) = target else { return (0.0, 0.0) };
    let v = [t[0] - hero[0], 0.0, t[2] - hero[2]];
    let l = (v[0] * v[0] + v[2] * v[2]).sqrt().max(1e-6);
    let u = [v[0] / l, 0.0, v[2] / l];
    let dot3 = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let d = dot3(u, forward);
    let mut lean = (1.0 - d) / 2.0 * 2.5;
    if dot3(u, first) > 0.0 {
        lean = -lean;
    }
    let s = dot3(v, first).abs();
    let side = if d < 0.5 && s > 2.0 { (s - 2.0).min(10.0) } else { 0.0 };
    (lean, side)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: f32, _: f32, _: f32) -> f32 {
        -1.0e9
    }

    fn still(height: f32) -> Followed {
        Followed { position: [0.0; 3], facing: [0.0, 0.0, 1.0], heading: [0.0, 0.0, 1.0], height, moving: false, ground_kind: None, locked: false, step: 0.0, pushing: false, lock_at: None }
    }

    #[test]
    fn the_hero_fades_as_the_camera_closes_in() {
        let hero = still(0.0);
        let mut c = camera_at([0.0, 0.0, -1.9517], &hero);
        (c.focus, c.fade) = ([0.0; 3], 128.0);
        let levels: Vec<f32> = (0..24)
            .map(|_| {
                c.fade_step();
                c.fade
            })
            .collect();
        assert!(levels[0] == 123.0 && levels[22] == 13.0 && (levels[23] - 9.76).abs() < 0.01, "{levels:?}");
        c.eye = [0.0, 0.0, -1.5];
        c.fade_step();
        assert_eq!(c.fade, 0.0);
        c.eye = [0.0, 0.0, -9.0];
        c.fade_step();
        assert_eq!(c.fade, 5.0);
    }

    fn camera_at(eye: Vec3, hero: &Followed) -> FollowCamera {
        let mut c = FollowCamera::attach(hero, none, |_| {});
        c.eye = eye;
        c.focus = hero.focus();
        c.reset();
        c
    }

    #[test]
    fn polar_matches_spec_vector() {
        let p = polar([0.0, 3.9357 - 2.0, -9.5493]);
        assert!((p[0] - 9.7435).abs() < 1e-3 && (p[1] + std::f32::consts::FRAC_PI_2).abs() < 1e-5 && (p[2] - 0.2).abs() < 1e-4, "{p:?}");
        let s = sphere(p);
        assert!((s[1] - 1.9357).abs() < 1e-3 && (s[2] + 9.5493).abs() < 1e-3);
    }

    #[test]
    fn projection_is_64_by_50_degrees() {
        assert!((vertical_fov().to_degrees() - 50.2).abs() < 0.05);
    }

    /// SPEC-0055: the death camera's distance 15.0748 and elevation 5.74 degrees (asin of 0.1) settle in.
    #[test]
    fn blend_settles() {
        let hero = still(2.0);
        let mut c = camera_at([0.0, 2.0, -10.0], &hero);
        c.start_blend(15.0, 0.0, 1.5, 0.01);
        for _ in 0..1500 {
            c.blend_step([0.0, 0.0, 1.0], |_| {});
        }
        let p = polar(sub(c.eye, c.blend.unwrap().pivot));
        assert!((p[0] - 15.0748).abs() < 1e-3 && (p[2] - 0.1f32.asin()).abs() < 1e-3, "{p:?}");
        assert!(p[1].abs() > 0.0);
    }

    /// SPEC-0027's vectors: hero at the origin, camera forward +z, first row +x.
    #[test]
    fn push_lean_vectors() {
        // R-0271 test vectors: camera forward (0, 0, 1), first row (1, 0, 0).
        let (f, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        assert_eq!(push_lean([0.0, 0.0, 1.0], f, x), 0.0);
        assert_eq!(push_lean([1.0, 0.0, 0.0], f, x), -5.0);
        assert_eq!(push_lean([-1.0, 0.0, 0.0], f, x), 5.0);
        assert_eq!(push_lean([0.0, 0.0, -1.0], f, x), 10.0);
    }

    #[test]
    fn lean_vectors() {
        let (f, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let (l, s) = lean_terms([0.0; 3], Some([3.0, 0.0, 4.0]), f, x);
        assert!((l + 0.25).abs() < 1e-5 && s == 0.0);
        let (l, s) = lean_terms([0.0; 3], Some([5.0, 0.0, 1.0]), f, x);
        assert!((l + 1.004855).abs() < 1e-4 && (s - 3.0).abs() < 1e-5, "{l} {s}");
        assert_eq!(lean_terms([0.0; 3], None, f, x), (0.0, 0.0));
    }

    #[test]
    fn target_distance_values() {
        let c = camera_at([0.0, 2.0, -10.0], &still(2.0));
        assert!((c.target_distance(0.2) - 9.7434).abs() < 1e-3);
        assert!((c.target_distance(1.2) - 4.3535).abs() < 1e-3);
        assert!((c.target_distance(-0.1) - 10.0).abs() < 1e-6);
    }

    #[test]
    fn settles_after_a_restart_placement() {
        // SPEC-0027: eye (0, 2.5, -10), focus (0, 2, 0); (r, e) after ticks 1, 5, 10, 20, 30, 60.
        let hero = still(2.0);
        let mut c = camera_at([0.0, 2.5, -10.0], &hero);
        let want = [(1, 10.0100, 0.0508), (5, 9.9955, 0.0652), (10, 9.9740, 0.1007), (20, 9.8865, 0.1774), (30, 9.7914, 0.1965), (60, 9.7439, 0.2000)];
        let mut got = Vec::new();
        for t in 1..=60 {
            c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
            got.push((t, polar(sub(c.eye, c.focus))));
        }
        for (t, r, e) in want {
            let p = got[t - 1].1;
            assert!((p[0] - r).abs() < 2e-3 && (p[2] - e).abs() < 2e-3, "tick {t}: {p:?} vs ({r}, {e})");
        }
        assert!((c.eye[1] - 3.9357).abs() < 2e-3 && (c.eye[2] + 9.5493).abs() < 2e-3, "{:?}", c.eye);
    }

    /// Online (bug reports 440 and 441): the host's copy of a joiner's camera turned to the yaw the
    /// joiner's own camera has faces the same way, at the same distance and height.
    #[test]
    fn face_yaw_turns_the_eye_about_the_focus() {
        let hero = still(2.0);
        let mut c = camera_at([0.0, 3.9357, -9.5493], &hero);
        let (eye, focus) = (c.eye, c.focus);
        let across = (eye[0] - focus[0]).hypot(eye[2] - focus[2]);
        c.face_yaw(1.0);
        assert!((c.yaw() - 1.0).abs() < 1e-5, "{}", c.yaw());
        assert!(((c.eye[0] - c.focus[0]).hypot(c.eye[2] - c.focus[2]) - across).abs() < 1e-4);
        assert_eq!((c.eye[1], c.focus), (eye[1], focus));
        let (forward, _) = c.rows();
        assert!((forward[2].atan2(forward[0]) - (1.0 - std::f32::consts::PI)).abs() < 1e-4);
    }

    /// The Strafe lock-on mod (this build's own): locked in a strafe, the camera swings behind the
    /// hero facing the enemy, and the stick's sideways push does not turn it away.
    #[test]
    fn a_lock_swings_the_camera_behind_the_hero() {
        // The camera south of the hero, the enemy to the east: it ends west of the hero.
        let hero = Followed { locked: true, lock_at: Some([10.0, 1.5, 0.0]), ..still(2.0) };
        let mut c = camera_at([0.0, 3.9357, -9.5493], &hero);
        let pad = CameraPad { right_x: 255, ..Default::default() };
        for _ in 0..240 {
            c.update(&hero, pad, none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
        }
        let v = sub(c.eye, c.focus);
        let l = v[0].hypot(v[2]);
        assert!(v[0] / l < -0.99, "eye {:?} focus {:?}", c.eye, c.focus);
    }

    #[test]
    fn spin_follows_spec_rates() {
        // Profile 0, D = -1.3 held (right stick fully right).
        let hero = still(2.0);
        let mut c = camera_at([0.0, 3.9357, -9.5493], &hero);
        let pad = CameraPad { right_x: 255, ..Default::default() };
        let mut spins = Vec::new();
        for _ in 0..60 {
            c.update(&hero, pad, none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
            spins.push(c.spin);
        }
        for (t, want) in [(1, -0.0065), (2, -0.012188), (6, -0.028663), (20, -0.048401), (60, -0.051983)] {
            assert!((spins[t - 1] - want).abs() < 1e-5, "tick {t}: {}", spins[t - 1]);
        }
    }

    #[test]
    fn chase_and_manual_elevation() {
        let mut c = camera_at([0.0, 2.0, -10.0], &still(2.0));
        c.elevation_target = 0.0;
        c.target[0] = 10.0;
        // Chase toward 1.0 (profile 0.2 + stick 0.8), moving: 0.01 per tick.
        c.chase_step(0.8, true);
        assert!((c.elevation_target - 0.01).abs() < 1e-6);
        for _ in 1..99 {
            c.chase_step(0.8, true);
        }
        assert!((c.elevation_target - 0.99).abs() < 1e-4);
        // Manual overshoot: from 1.499 with a full push, 1.5165 then 1.5.
        c.manual = 1.499;
        c.manual_step(1.0);
        assert!((c.manual - 1.5165).abs() < 1e-5);
        c.manual_step(1.0);
        assert_eq!(c.manual, 1.5);
    }

    #[test]
    fn the_stick_looks_up_as_the_mouse_does_with_the_option() {
        // User report 361: with the Camera turning option, the stick pushed full (255: the eye
        // goes down, looking up) over flat ground turns the elevation STICK_PITCH a tick down to
        // the mouse's limit, standing or walking, and it stays there when let go. Without the
        // option the original's chase runs (`manual_raise_while_standing`).
        let flat = |_: f32, _: f32, _: f32| 0.0;
        let push = CameraPad { right_y: 255, ..CameraPad::default() };
        let e = |c: &FollowCamera| polar(sub(c.eye, c.focus))[2];
        for moving in [false, true] {
            let mut hero = still(3.5);
            hero.moving = moving;
            let mut c = camera_at([0.0, 5.0, -9.5], &hero);
            c.steer_waits = true;
            let start = e(&c);
            for _ in 0..20 {
                c.update(&hero, push, flat, flat, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
            }
            assert!((e(&c) - (start - 20.0 * STICK_PITCH)).abs() < 0.01, "moving {moving}: {} from {start}", e(&c));
            for _ in 0..60 {
                c.update(&hero, push, flat, flat, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
            }
            assert!((e(&c) + MOUSE_ELEVATION).abs() < 1e-3, "moving {moving}: {}", e(&c));
            for _ in 0..120 {
                c.update(&hero, CameraPad::default(), flat, flat, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
            }
            assert!((e(&c) + MOUSE_ELEVATION).abs() < 0.01, "moving {moving}: kept, {}", e(&c));
        }
    }

    #[test]
    fn manual_raise_while_standing() {
        // Right stick Y full up while standing, profile 0: (e, r) at ticks 30, 60, 120.
        let hero = still(2.0);
        let mut c = camera_at([0.0, 3.9357, -9.5493], &hero);
        let pad = CameraPad { right_y: 0, ..Default::default() };
        let mut got = Vec::new();
        for _ in 0..120 {
            c.update(&hero, pad, none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
            got.push(polar(sub(c.eye, c.focus)));
        }
        for (t, e, r) in [(30, 0.6185, 8.5087), (60, 1.1375, 5.3794), (120, 1.5, 3.5330)] {
            let p = got[t - 1];
            assert!((p[2] - e).abs() < 3e-3 && (p[0] - r).abs() < 3e-3, "tick {t}: {p:?}");
        }
    }

    #[test]
    fn an_eye_through_a_ceiling_comes_back_down_but_a_hill_still_lifts_it() {
        // Report 397: a room with its floor at 0 under a floor above at 20 (a slab from 18 to 20); the eye went up into
        // the slab at 19.5 with the hero at 0. The floor above is not its ground: it is not lifted onto it.
        let hero = still(2.0);
        let rooms = |_: f32, _: f32, c: f32| if c >= 20.0 { 20.0 } else if c >= 0.0 { 0.0 } else { -1.0e9 };
        let mut c = camera_at([0.0, 19.5, -8.0], &hero);
        c.clear_ground(&rooms, None);
        assert_eq!(c.eye[1], 19.5, "lifted onto the floor above");
        // Over the hero's own floor, ground a little above the eye still lifts it, as before.
        let mut c = camera_at([0.0, 1.0, -8.0], &hero);
        c.clear_ground(&rooms, None);
        assert_eq!(c.eye[1], 2.0);
        // A hill behind the hero, with nothing under its surface: the eye is lifted above it, as before.
        let hill = |_: f32, _: f32, c: f32| if c >= 12.0 { 12.0 } else { -1.0e9 };
        let mut c = camera_at([0.0, 10.0, -8.0], &hero);
        c.clear_ground(&hill, None);
        assert_eq!(c.eye[1], 14.0);
    }

    #[test]
    fn pull_in_drops_to_focus_height_and_halves_under_high_ground() {
        // SPEC-0027 Placement: P (10, 0, 5), f (0.6, 0, 0.8), height H: the posed eye (4, ·, -3)
        // becomes (4, H, -3), or (7, H, 1) when the ground there is above H + 5.
        let hero = Followed { locked: false, step: 0.0, pushing: false, position: [10.0, 0.0, 5.0], facing: [0.6, 0.0, 0.8], heading: [0.6, 0.0, 0.8], height: 3.5, moving: false, ground_kind: None, lock_at: None };
        let mut c = FollowCamera::attach(&hero, none, |_| {});
        c.pull_in(&hero, [4.0, 2.5, -3.0], none, |_| {});
        assert!((c.eye[0] - 4.0).abs() < 1e-5 && c.eye[1] == 3.5 && (c.eye[2] + 3.0).abs() < 1e-5);
        c.pull_in(&hero, [4.0, 2.5, -3.0], |_, _, _| 9.0, |_| {});
        assert!((c.eye[0] - 7.0).abs() < 1e-5 && (c.eye[2] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn profiles_follow_the_ground_kind() {
        assert_eq!([3, 4, 5, 6, 0, 7].map(Profile::for_ground), [2, 1, 3, 3, 0, 0]);
        let mut hero = still(2.0);
        let mut c = camera_at([0.0, 2.0, -10.0], &hero);
        hero.ground_kind = Some(5);
        c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
        assert_eq!((c.profile.distance, c.profile.elevation), (15.0, 0.6));
        // Profile 3 at elevation 0.6: target distance 11.8915.
        assert!((c.target_distance(0.6) - 11.8915).abs() < 1e-3);
        hero.ground_kind = None;
        c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
        assert_eq!(c.profile.distance, 15.0, "kept without a ground patch");
    }

    #[test]
    fn blocked_line_recentres_on_the_61st_tick() {
        let hero = still(2.0);
        let mut c = camera_at([3.0, 2.0, 9.0], &hero);
        for _ in 0..60 {
            c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |a, _| a[2] < 0.0, |_, _| true);
        }
        assert!(c.eye[2] > 0.0, "still in front after 60 blocked ticks");
        c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |a, _| a[2] < 0.0, |_, _| true);
        assert!(c.eye[2] < 0.0, "behind the hero after the 61st: {:?}", c.eye);
    }

    #[test]
    fn the_mouse_turns_the_eye_at_once_and_keeps_its_elevation() {
        // This build's mouse look: a yaw turn moves the eye that tick (the stick's would build
        // up through the spin), and an elevation turn is kept while the hero walks on.
        let mut hero = still(2.0);
        let mut c = camera_at([0.0, 2.0, -9.0], &hero);
        let before = polar(sub(c.eye, c.focus));
        let pad = CameraPad { mouse: [0.5, 0.0], ..CameraPad::default() };
        c.update(&hero, pad, none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
        let after = polar(sub(c.eye, c.focus));
        assert!((wrap(after[1] - before[1]) - 0.5).abs() < 0.02, "{before:?} -> {after:?}");
        let pad = CameraPad { mouse: [0.0, 0.6], ..CameraPad::default() };
        c.update(&hero, pad, none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
        let want = c.current[2];
        hero.moving = true;
        for _ in 0..300 {
            c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
        }
        assert!((c.current[2] - want).abs() < 0.05, "kept {want} -> {}", c.current[2]);
        // A recentre returns to the default elevation.
        c.recentre(&hero, &none, &|_: &mut Vec3| {}, &|_, _| true);
        assert_eq!(c.mouse_pitch, 0.0);
    }

    #[test]
    fn a_pushed_camera_goes_through_walls_with_the_option() {
        // The user's request of 2026-11-26: forced by the stick, the eye is not held by what the
        // eye pass would hold it on; let go, the pass runs again.
        let hero = still(2.0);
        let pad = CameraPad { right_x: 255, ..CameraPad::default() };
        let gathered = std::cell::Cell::new(0);
        let gather = |e: Vec3| {
            gathered.set(gathered.get() + 1);
            vec![EyePrim::Sphere { centre: [e[0], e[1], e[2] + 1.0], radius: 1.0 }]
        };
        let run = |waits: bool, pad: CameraPad| {
            let mut c = camera_at([0.0, 2.0, -9.0], &hero);
            c.steer_waits = waits;
            for _ in 0..30 {
                c.update(&hero, pad, none, none, |_| {}, &gather, |_, _| true, |_, _| true);
            }
            c.eye
        };
        let free = |pad: CameraPad| {
            let mut c = camera_at([0.0, 2.0, -9.0], &hero);
            for _ in 0..30 {
                c.update(&hero, pad, none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
            }
            c.eye
        };
        gathered.set(0);
        assert_eq!(run(true, pad), free(pad), "through the sphere");
        assert_eq!(gathered.get(), 0);
        assert_ne!(run(false, pad), free(pad), "held by it without the option");
        gathered.set(0);
        run(true, CameraPad::default());
        assert_eq!(gathered.get(), 30, "the pass runs when the stick is let go");
    }

    #[test]
    fn a_jammed_eye_is_freed_after_a_second_while_turning_with_the_option() {
        // User report 172: with the option, an eye held by the eye pass while the player turns
        // the camera (the stuck counter running 1, 2, 3 and recovering, again and again, as at
        // the 909 lookout's posts) is still recentred, after 1 s of it instead of on the 4th tick.
        let hero = still(2.0);
        for steering in [false, true] {
            let mut c = camera_at([0.0, 2.0, -9.0], &hero);
            let first = (1..=200).find(|t| {
                let recover = t % 4 == 0;
                c.eye_state.stuck = if recover { 0 } else { t % 4 };
                c.stuck_recentre(recover, steering)
            });
            assert_eq!(first, Some(if steering { JAM_WAIT + 1 } else { 4 }), "steering {steering}");
            // A free tick starts the count again.
            c.eye_state.stuck = 0;
            assert!(!c.stuck_recentre(false, steering) && c.jammed == 0);
        }
    }

    #[test]
    fn turning_the_camera_holds_the_timer_recentre_with_the_option() {
        // This build's Camera turning option: a sight line blocked for good does not put the eye
        // back while the stick is pushed (sideways or up), and does 61 ticks after the 150-tick
        // wait; without the option it does on the 61st tick (SPEC-0027).
        let hero = still(2.0);
        let push = |x: u8, y: u8| CameraPad { right_x: x, right_y: y, ..CameraPad::default() };
        for (waits, pad) in [(true, push(255, 128)), (true, push(128, 0)), (false, push(255, 128))] {
            let mut c = camera_at([0.0, 2.0, 9.0], &hero);
            c.steer_waits = waits;
            for _ in 0..100 {
                c.update(&hero, pad, none, none, |_| {}, |_| Vec::new(), |_, _| false, |_, _| true);
            }
            assert_eq!(c.last_recentre.0 == 2, !waits, "waits {waits} pad {pad:?}");
            if waits {
                for _ in 0..150 + 59 {
                    c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| false, |_, _| true);
                }
                assert_eq!(c.last_recentre.0, 0, "not yet");
                c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| false, |_, _| true);
                assert_eq!(c.last_recentre.0, 2, "61 ticks after the wait");
            }
        }
    }

    #[test]
    fn a_sight_blocker_alone_recentres_behind_not_in_front() {
        // Bug report 168: the sight line is blocked (as by a sphere's horizontal circle under
        // the hero) but the world segment query is clear, so the 61st tick puts the eye behind.
        let hero = still(2.0);
        let mut c = camera_at([0.0, 2.0, -9.0], &hero);
        for _ in 0..61 {
            c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| false, |_, _| true);
        }
        assert_eq!(c.last_recentre, (2, 0), "the blocked-line timer, behind");
        assert!(c.eye[2] < 0.0, "behind the hero: {:?}", c.eye);
    }

    #[test]
    fn recentre_shrinks_while_the_line_is_blocked() {
        // Behind is clear only within 3.0; the front is always blocked.
        let hero = still(2.0);
        let mut c = camera_at([0.0, 2.0, 9.0], &hero);
        let f = c.focus;
        let clear = |a: Vec3, b: Vec3| {
            let v = sub(a, b);
            (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() <= 3.0 + 1e-4 && a[2] < 0.0
        };
        c.recentre(&hero, &none, &|_: &mut Vec3| {}, &clear);
        let r = polar(sub(c.eye, f))[0];
        assert!(r <= 3.0 + 1e-4 && r > 2.75, "{r}");
    }

    #[test]
    fn hold_glides_the_side_offset_to_at_most_its_step() {
        // SPEC-0027 Hold and lean terms: the glide runs in the hold too, toward the stale target.
        let hero = still(2.0);
        let mut c = camera_at([0.0, 4.0, -9.0], &hero);
        c.side_target = 3.0;
        c.hold = 10;
        c.update(&hero, CameraPad::default(), none, none, |_| {}, |_| Vec::new(), |_, _| true, |_, _| true);
        assert!((c.side_offset - 0.1).abs() < 1e-6, "{}", c.side_offset);
    }
}
