//! The Cloud Beast's attack effects. SPEC-0010's effect definitions 447 to 457 are not on the
//! disc, so all of this is this build's own look (not the original's), drawn from the controller's
//! state (`Play::cloud_fx`) and the burst list (`Play::cloud_bursts`):
//!
//! - the gust: a faint funnel with spinning rings and spiral streaks that widen down its length;
//! - each lightning beam: a forked bolt (a bright core inside a coloured glow, re-drawn every 3
//!   ticks by midpoint displacement, with three side branches), a flash and sparks where it lands,
//!   yellow for the first beam and pale cyan for the second (the bounced or Fog Mote reflected
//!   one), whose start is ringed so the reflect reads;
//! - the lightning wind-up: crackling arcs round the companion's orb, an arc from the boss to the
//!   orb and specks of light drawn into it; then a steady glow while the bolt fires;
//! - the bouncing balls: a glowing core, a halo and crackles;
//! - the shock: a pulsing dome with arcs crawling down it and rings running out over the ground;
//! - the bursts (ball bursts, hits, blocks, the reply and stage changes): a flash and sparks
//!   flying out, coloured by kind;
//! - the storm cloud round the body: drifting puffs that darken by stage, with flickers of
//!   lightning between them from the second stage.
//!
//! Every piece is a line (a thin cylinder), a ball or a ring from fixed pools, coloured from a
//! palette of shared materials (each colour at eight strengths), so a frame only moves entities and
//! swaps handles.

use bevy::prelude::*;

use crate::play::{BurstKind, CloudBurst, CloudDraw};
use crate::PlayState;

/// The pool sizes: lines, balls and rings.
const LINES: usize = 420;
const BALLS: usize = 100;
const RINGS: usize = 16;
/// Strength levels per colour (alpha level / 8).
const LEVELS: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    Line,
    Ball,
    Ring,
}

/// The palette's colours.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tone {
    BoltCore,
    BoltGlow,
    ReflectCore,
    ReflectGlow,
    Gust,
    Streak,
    Ball,
    Halo,
    Shock,
    Arc,
    Spark,
    Block,
    Hurt,
    Orb,
    Puff1,
    Puff2,
    Puff3,
    Stage,
}

const TONES: [Tone; 18] = [
    Tone::BoltCore,
    Tone::BoltGlow,
    Tone::ReflectCore,
    Tone::ReflectGlow,
    Tone::Gust,
    Tone::Streak,
    Tone::Ball,
    Tone::Halo,
    Tone::Shock,
    Tone::Arc,
    Tone::Spark,
    Tone::Block,
    Tone::Hurt,
    Tone::Orb,
    Tone::Puff1,
    Tone::Puff2,
    Tone::Puff3,
    Tone::Stage,
];

impl Tone {
    /// The colour and whether it adds light (else it blends).
    fn colour(self) -> ([f32; 3], bool) {
        match self {
            Tone::BoltCore => ([1.0, 1.0, 0.9], true),
            Tone::BoltGlow => ([1.0, 0.78, 0.22], true),
            Tone::ReflectCore => ([0.9, 1.0, 1.0], true),
            Tone::ReflectGlow => ([0.3, 0.75, 1.0], true),
            Tone::Gust => ([0.85, 0.93, 1.0], false),
            Tone::Streak => ([0.92, 0.97, 1.0], true),
            Tone::Ball => ([1.0, 0.93, 0.45], false),
            Tone::Halo => ([1.0, 0.7, 0.2], true),
            Tone::Shock => ([0.55, 0.8, 1.0], false),
            Tone::Arc => ([0.75, 0.88, 1.0], true),
            Tone::Spark => ([1.0, 0.92, 0.45], true),
            Tone::Block => ([0.55, 0.95, 1.0], true),
            Tone::Hurt => ([1.0, 0.4, 0.2], true),
            Tone::Orb => ([1.0, 0.88, 0.35], true),
            Tone::Puff1 => ([0.86, 0.86, 0.95], false),
            Tone::Puff2 => ([0.62, 0.62, 0.72], false),
            Tone::Puff3 => ([0.38, 0.38, 0.48], false),
            Tone::Stage => ([0.85, 0.7, 1.0], true),
        }
    }

    fn index(self) -> usize {
        TONES.iter().position(|t| *t == self).unwrap_or(0)
    }
}

/// One pooled piece.
#[derive(Component)]
pub struct FxSlot {
    shape: Shape,
    index: usize,
}

/// The palette: each tone at strengths 1 to 8.
#[derive(Resource)]
pub struct FxPalette(Vec<Handle<StandardMaterial>>);

impl FxPalette {
    fn get(&self, tone: Tone, level: u8) -> Handle<StandardMaterial> {
        self.0[tone.index() * LEVELS as usize + (level.clamp(1, LEVELS) - 1) as usize].clone()
    }
}

/// A frame's pieces: (transform, tone, strength 1 to 8) per shape.
#[derive(Default)]
struct Painter {
    lines: Vec<(Transform, Tone, u8)>,
    balls: Vec<(Transform, Tone, u8)>,
    rings: Vec<(Transform, Tone, u8)>,
}

/// A strength from a 0..1 amount (0 draws nothing).
fn level(k: f32) -> u8 {
    (k.clamp(0.0, 1.0) * LEVELS as f32).ceil() as u8
}

/// A hash of three integers to 0..1 (this build's own jitter, no game data).
pub(crate) fn jitter(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// A unit direction from the hash (uniform enough on the sphere for sparks).
fn direction(a: u32, b: u32, c: u32) -> Vec3 {
    let z = 2.0 * jitter(a, b, c) - 1.0;
    let t = std::f32::consts::TAU * jitter(a, b + 1, c);
    let r = (1.0 - z * z).max(0.0).sqrt();
    Vec3::new(r * t.cos(), z, r * t.sin())
}

/// Two unit vectors across a direction.
fn across(dir: Vec3) -> (Vec3, Vec3) {
    let side = dir.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    (side, side.cross(dir))
}

/// The points of a jagged bolt from a to b: `depth` rounds of midpoint displacement, each new
/// midpoint pushed across the segment by up to `rough` of its length (the first push capped at
/// `cap` units, each later round at half the cap before it). 2^depth + 1 points.
pub(crate) fn bolt_points(a: Vec3, b: Vec3, seed: u32, depth: u32, rough: f32, cap: f32) -> Vec<Vec3> {
    let mut pts = vec![a, b];
    for round in 0..depth {
        let mut next = Vec::with_capacity(pts.len() * 2);
        for (i, w) in pts.windows(2).enumerate() {
            let (p, q) = (w[0], w[1]);
            let d = q - p;
            let l = d.length();
            let (side, up) = across(d / l.max(1e-4));
            let amp = (l * rough).min(cap * 0.5f32.powi(round as i32));
            let u = jitter(seed, round * 97 + 1, i as u32) - 0.5;
            let v = jitter(seed, round * 97 + 2, i as u32) - 0.5;
            next.push(p);
            next.push((p + q) * 0.5 + (side * u + up * v) * 2.0 * amp);
        }
        next.push(b);
        pts = next;
    }
    pts
}

impl Painter {
    /// A line from a to b of radius r (the unit cylinder is along +Y, centred).
    fn line(&mut self, a: Vec3, b: Vec3, r: f32, tone: Tone, k: f32) {
        let d = b - a;
        let l = d.length();
        let lv = level(k);
        if l > 1e-3 && lv > 0 && a.is_finite() && b.is_finite() {
            self.lines.push((Transform { translation: (a + b) * 0.5, rotation: Quat::from_rotation_arc(Vec3::Y, d / l), scale: Vec3::new(r, l, r) }, tone, lv));
        }
    }

    fn path(&mut self, pts: &[Vec3], r: f32, tone: Tone, k: f32) {
        for w in pts.windows(2) {
            self.line(w[0], w[1], r, tone, k);
        }
    }

    fn ball(&mut self, c: Vec3, s: Vec3, tone: Tone, k: f32) {
        let lv = level(k);
        if lv > 0 && c.is_finite() && s.is_finite() {
            self.balls.push((Transform::from_translation(c).with_scale(s), tone, lv));
        }
    }

    /// A ring of radius r round centre c, facing along axis.
    fn ring(&mut self, c: Vec3, axis: Vec3, r: f32, spin: f32, tone: Tone, k: f32) {
        let lv = level(k);
        if let (Some(axis), true) = (axis.try_normalize(), lv > 0 && c.is_finite()) {
            self.rings.push((Transform { translation: c, rotation: Quat::from_rotation_arc(Vec3::Y, axis) * Quat::from_rotation_y(spin), scale: Vec3::splat(r) }, tone, lv));
        }
    }

    /// A forked bolt: the jagged main path (core and glow), three branches and a soft glow round
    /// the whole beam.
    fn bolt(&mut self, a: Vec3, b: Vec3, seed: u32, thick: f32, core: Tone, glow: Tone, t: f32) {
        let pts = bolt_points(a, b, seed, 4, 0.3, 1.4);
        self.path(&pts, 0.06 * thick, core, 1.0);
        self.path(&pts, 0.2 * thick, glow, 0.35);
        let l = (b - a).length();
        for k in 0..3u32 {
            let j = 2 + (jitter(seed, 50, k) * (pts.len() - 5) as f32) as usize;
            let along = (pts[j + 1] - pts[j]).try_normalize().unwrap_or(Vec3::Y);
            let (side, up) = across(along);
            let dir = (along + (side * (jitter(seed, 51, k) - 0.5) + up * (jitter(seed, 52, k) - 0.5)) * 1.8).normalize_or(along);
            let len = (l * (0.1 + 0.15 * jitter(seed, 53, k))).clamp(1.0, 4.5);
            let fork = bolt_points(pts[j], pts[j] + dir * len, seed ^ (k + 1) * 7919, 2, 0.4, 0.8);
            self.path(&fork, 0.035 * thick, core, 0.8);
            self.path(&fork, 0.12 * thick, glow, 0.25);
        }
        self.line(a, b, (0.35 + 0.08 * (t * 30.0).sin()) * thick, glow, 0.1);
    }

    /// Short sparks flying out from c: n lines, `out` units out, each `len` long.
    fn sparks(&mut self, c: Vec3, seed: u32, n: u32, out: f32, len: f32, r: f32, tone: Tone, k: f32) {
        for i in 0..n {
            let d = direction(seed, 11, i);
            let o = out * (0.7 + 0.6 * jitter(seed, 12, i));
            self.line(c + d * o, c + d * (o + len), r, tone, k);
        }
    }
}

/// The burst's look by kind: (flash colour, spark colour, size).
fn burst_look(kind: BurstKind) -> (Tone, Tone, f32) {
    match kind {
        BurstKind::Spark => (Tone::Orb, Tone::Spark, 1.0),
        BurstKind::Block => (Tone::Block, Tone::Block, 1.1),
        BurstKind::Hurt => (Tone::Hurt, Tone::Spark, 1.0),
        BurstKind::Stage => (Tone::Stage, Tone::Arc, 1.3),
        BurstKind::Reflect => (Tone::ReflectCore, Tone::Block, 2.0),
    }
}

/// Everything to draw this frame.
fn paint(d: Option<&CloudDraw>, bursts: &[CloudBurst], ticks: u64) -> Painter {
    let mut p = Painter::default();
    let t = ticks as f32 / 60.0;
    let pi = std::f32::consts::PI;
    if let Some(d) = d {
        // The gust.
        if let Some((o, e, fade)) = d.gust {
            let (o, e) = (Vec3::from(o), Vec3::from(e));
            let k = (128 - fade.clamp(0, 128)) as f32 / 128.0;
            if let Some(axis) = (e - o).try_normalize() {
                let len = (e - o).length();
                let (side, up) = across(axis);
                p.line(o, e, 1.6, Tone::Gust, 0.2 * k + 0.05);
                for i in 0..6 {
                    let f = ((i as f32 + t * 2.5) / 6.0).fract();
                    p.ring(o + axis * len * f, axis, 1.2 + 1.6 * f, t * 6.0 + i as f32, Tone::Streak, 0.45 * k * (f * pi).sin());
                }
                let at = |f: f32, a: f32| o + axis * len * f + (side * a.cos() + up * a.sin()) * (0.9 + 1.7 * f);
                for s in 0..18 {
                    let f = (s as f32 / 18.0 + t * 0.9).fract();
                    let a = s as f32 * 2.4 + t * 7.0 + f * 8.0;
                    p.line(at(f, a), at((f + 0.05).min(1.0), a + 0.6), 0.06, Tone::Streak, 0.6 * k * (f * pi).sin());
                }
            }
        }
        // The beams.
        let thick = 1.0 + 0.15 * (d.stage.max(1) - 1) as f32;
        let frame = (ticks / 3) as u32;
        for &(a, e, second) in &d.beams {
            let (a, e) = (Vec3::from(a), Vec3::from(e));
            let (core, glow) = if second { (Tone::ReflectCore, Tone::ReflectGlow) } else { (Tone::BoltCore, Tone::BoltGlow) };
            let seed = frame.wrapping_mul(7) ^ if second { 0x5bd1 } else { 0 };
            p.bolt(a, e, seed, thick, core, glow, t);
            let flick = jitter(frame, 3, second as u32);
            p.ball(a, Vec3::splat(0.4 + 0.2 * flick), glow, 0.5);
            p.ball(e, Vec3::splat(0.25 + 0.15 * flick), core, 0.9);
            p.ball(e, Vec3::splat(0.45 + 0.25 * flick), glow, 0.4);
            p.sparks(e, frame ^ 0x77, 5, 0.3, 0.6 + 0.6 * flick, 0.04, Tone::Spark, 0.8);
            if second {
                // The turn: a ring where the second beam leaves (the shield or the wall).
                p.ring(a, e - a, 1.2 + 0.2 * (t * 24.0).sin(), t * 8.0, Tone::Block, 0.75);
            }
        }
        // The lightning wind-up and fire at the companion's orb.
        if let (Some(o), Some(ph), false) = (d.orb, d.charge, d.hidden) {
            let o = Vec3::from(o);
            let f2 = (ticks / 2) as u32;
            if ph == 0 {
                let flicker = 0.75 + 0.25 * jitter(f2, 3, 9);
                p.ball(o, Vec3::splat(0.8 + 0.6 * flicker), Tone::Orb, 0.6);
                for k in 0..6u32 {
                    if jitter(f2, k, 99) > 0.3 {
                        let end = o + direction(f2, k, 5) * (1.0 + 1.2 * jitter(f2, k, 6));
                        p.path(&bolt_points(o, end, f2.wrapping_mul(13) + k, 2, 0.45, 0.6), 0.035, Tone::Arc, 0.9);
                    }
                }
                if jitter(f2, 7, 7) > 0.45 {
                    let from = Vec3::from(d.body) + Vec3::Y * d.radius * 0.6;
                    p.path(&bolt_points(from, o, f2 ^ 0x3a7, 3, 0.3, 1.0), 0.05, Tone::Arc, 0.7);
                }
                for i in 0..10 {
                    let f = (i as f32 / 10.0 + t * 0.8).fract();
                    let r = 3.5 * (1.0 - f);
                    let a = i as f32 * 2.4 + t * 3.0;
                    p.ball(o + Vec3::new(a.cos() * r, (1.0 - f) * 1.5 * (i as f32).sin(), a.sin() * r), Vec3::splat(0.12), Tone::Orb, f);
                }
            } else {
                p.ball(o, Vec3::splat(1.5 + 0.2 * (t * 40.0).sin()), Tone::Orb, 0.85);
                p.ball(o, Vec3::splat(1.9 + 0.2 * (t * 23.0).sin()), Tone::Halo, 0.15);
            }
        }
        // The bouncing balls.
        for (i, &b) in d.balls.iter().enumerate() {
            let b = Vec3::from(b);
            p.ball(b, Vec3::splat(0.55), Tone::Ball, 1.0);
            p.ball(b, Vec3::splat(1.05 + 0.15 * (t * 20.0 + i as f32).sin()), Tone::Halo, 0.35);
            let s = (ticks / 2) as u32 + i as u32 * 31;
            for k in 0..3 {
                let dir = direction(s, k, 21);
                p.path(&bolt_points(b + dir * 0.4, b + dir * (0.9 + 0.5 * jitter(s, k, 22)), s ^ k, 1, 0.5, 0.3), 0.03, Tone::Arc, 0.75);
            }
        }
        // The shock.
        if let Some((c, r)) = d.shock {
            let c = Vec3::from(c);
            p.ball(c, Vec3::new(r, 0.35 * r, r) * (0.92 + 0.08 * (t * 18.0).sin()), Tone::Shock, 0.22);
            let dome = |th: f32, ph: f32| c + Vec3::new(ph.cos() * th.cos() * r, ph.sin() * 0.35 * r, ph.cos() * th.sin() * r);
            for k in 0..10u32 {
                let mut th = std::f32::consts::TAU * jitter(frame, k, 40);
                let mut pts = Vec::with_capacity(6);
                for s in 0..6u32 {
                    let ph = 1.45 * (1.0 - s as f32 / 5.0);
                    pts.push(dome(th, ph));
                    th += (jitter(frame, k, 41 + s) - 0.5) * 0.5;
                }
                p.path(&pts, 0.05, Tone::Arc, 0.75);
            }
            for k in 0..3 {
                let f = (t * 1.5 + k as f32 / 3.0).fract();
                p.ring(c - Vec3::Y * 0.3 * r * 0.35, Vec3::Y, r * (0.3 + 0.8 * f), 0.0, Tone::Arc, 0.6 * (1.0 - f));
            }
        }
        // The storm cloud round the body.
        if !d.hidden {
            let tone = match d.stage {
                0 | 1 => Tone::Puff1,
                2 => Tone::Puff2,
                _ => Tone::Puff3,
            };
            let strength = match d.stage {
                0 | 1 => 0.42,
                2 => 0.5,
                _ => 0.6,
            };
            let mut puffs = [Vec3::ZERO; 16];
            for (i, at) in puffs.iter_mut().enumerate() {
                let i = i as f32;
                let a = i * 2.399 + t * (0.25 + 0.05 * (i % 3.0));
                let r = d.radius * (0.85 + 0.25 * (i * 1.7).sin()) + 0.3 * (t * 0.9 + i).sin();
                let h = -1.6 + 3.2 * ((i * 0.618).fract()) + 0.25 * (t * 1.3 + i).sin();
                let s = d.radius * (0.32 + 0.08 * (i * 2.3).cos()) * (1.0 + 0.1 * (t * 1.1 + i * 0.7).sin());
                *at = Vec3::from(d.body) + Vec3::new(r * a.cos(), h, r * a.sin());
                p.ball(*at, Vec3::new(s, 0.75 * s, s), tone, strength);
            }
            // Lightning inside the cloud from the second stage (more often in the third).
            if d.stage >= 2 {
                let w = (ticks / 8) as u32;
                let gate = if d.stage >= 3 { 0.35 } else { 0.7 };
                for k in 0..2u32 {
                    if jitter(w, k, 60) > gate {
                        let (i, j) = ((jitter(w, k, 61) * 16.0) as usize % 16, (jitter(w, k, 62) * 16.0) as usize % 16);
                        if i != j {
                            p.path(&bolt_points(puffs[i], puffs[j], w ^ k * 131, 2, 0.35, 0.8), 0.045, Tone::Arc, 0.85);
                        }
                    }
                }
            }
        }
    }
    // The bursts, newest first.
    for (n, b) in bursts.iter().rev().take(14).enumerate() {
        let c = Vec3::from(b.at);
        let total = b.total.max(1) as f32;
        let k = b.left as f32 / total;
        let age = total - b.left as f32;
        let (flash, spark, size) = burst_look(b.kind);
        p.ball(c, Vec3::splat(size * (0.4 + 0.1 * age.min(12.0))), flash, k * 0.9);
        let seed = b.at[0].to_bits() ^ b.at[2].to_bits().rotate_left(7) ^ n as u32;
        p.sparks(c, seed, 7, size * (0.2 + 0.18 * age), 0.7 * size, 0.045, spark, k);
    }
    p.lines.truncate(LINES);
    p.balls.truncate(BALLS);
    p.rings.truncate(RINGS);
    p
}

/// Place the pooled pieces each frame (the pools and palette are made on first need).
pub fn sync(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    palette: Option<Res<FxPalette>>,
    mut slots: Query<(&FxSlot, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let _span = crate::perf::span("cloud_fx");
    let Some(state) = state else { return };
    let play = &state.play;
    let draw = play.cloud_fx();
    if draw.is_none() && play.cloud_bursts.is_empty() && slots.is_empty() {
        return;
    }
    let Some(palette) = palette else {
        let mut handles = Vec::with_capacity(TONES.len() * LEVELS as usize);
        for tone in TONES {
            let ([r, g, b], add) = tone.colour();
            for lv in 1..=LEVELS {
                handles.push(materials.add(StandardMaterial {
                    base_color: Color::srgba(r, g, b, lv as f32 / LEVELS as f32),
                    unlit: true,
                    alpha_mode: if add { AlphaMode::Add } else { AlphaMode::Blend },
                    cull_mode: None,
                    depth_bias: 1.0,
                    ..default()
                }));
            }
        }
        let first = handles[0].clone();
        let line = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(6));
        let ball = meshes.add(Sphere::new(1.0).mesh().uv(14, 9));
        let ring = meshes.add(Torus::new(0.93, 1.0).mesh().minor_resolution(6).major_resolution(32));
        for (shape, mesh, n) in [(Shape::Line, line, LINES), (Shape::Ball, ball, BALLS), (Shape::Ring, ring, RINGS)] {
            for index in 0..n {
                commands.spawn((FxSlot { shape, index }, Mesh3d(mesh.clone()), MeshMaterial3d(first.clone()), Transform::IDENTITY, Visibility::Hidden, bevy::light::NotShadowCaster));
            }
        }
        commands.insert_resource(FxPalette(handles));
        return;
    };
    let painted = paint(draw.as_ref(), &play.cloud_bursts, play.ticks);
    for (slot, mut tr, mut vis, mut mat) in &mut slots {
        let list = match slot.shape {
            Shape::Line => &painted.lines,
            Shape::Ball => &painted.balls,
            Shape::Ring => &painted.rings,
        };
        match list.get(slot.index) {
            Some(&(x, tone, lv)) => {
                crate::set_if(&mut tr, x);
                let h = palette.get(tone, lv);
                if mat.0 != h {
                    mat.0 = h;
                }
                crate::set_if(&mut vis, Visibility::Visible);
            }
            None => crate::set_if(&mut vis, Visibility::Hidden),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw() -> CloudDraw {
        CloudDraw {
            gust: Some(([0.0, 3.0, 0.0], [0.0, 3.0, 20.0], 10)),
            beams: vec![([0.0, 8.0, 0.0], [5.0, 1.5, 18.0], false), ([5.0, 1.5, 18.0], [0.0, 6.0, 0.0], true)],
            balls: vec![[1.0, 1.0, 1.0]; 5],
            shock: Some(([0.0, 3.0, 0.0], 8.0)),
            body: [0.0, 3.75, 0.0],
            radius: 3.0,
            hidden: false,
            orb: Some([0.0, 8.0, 0.0]),
            charge: Some(0),
            stage: 3,
        }
    }

    #[test]
    fn bolts_join_their_ends_and_stay_near_the_line() {
        let (a, b) = (Vec3::new(0.0, 8.0, 0.0), Vec3::new(5.0, 1.5, 18.0));
        for seed in 0..50 {
            let pts = bolt_points(a, b, seed, 4, 0.3, 1.4);
            assert_eq!(pts.len(), 17);
            assert_eq!((pts[0], pts[16]), (a, b));
            let dir = (b - a).normalize();
            for q in &pts {
                let off = (*q - a) - dir * (*q - a).dot(dir);
                assert!(off.length() < 4.0, "seed {seed}: {q:?} is {} off the line", off.length());
            }
        }
    }

    #[test]
    fn every_piece_is_finite_and_fits_the_pools() {
        let bursts: Vec<CloudBurst> = (0..20).map(|i| CloudBurst { at: [i as f32, 2.0, 0.0], left: 1 + i % 20, total: 20, kind: BurstKind::Hurt }).collect();
        for ticks in [0u64, 1, 59, 600, 12345] {
            let p = paint(Some(&draw()), &bursts, ticks);
            assert!(p.lines.len() <= LINES && p.balls.len() <= BALLS && p.rings.len() <= RINGS);
            assert!(p.lines.len() > 100, "{} lines", p.lines.len());
            for (x, _, lv) in p.lines.iter().chain(&p.balls).chain(&p.rings) {
                assert!(x.translation.is_finite() && x.scale.is_finite() && x.rotation.is_finite());
                assert!((1..=LEVELS).contains(lv));
            }
        }
    }

    #[test]
    fn nothing_without_a_fight() {
        let p = paint(None, &[], 100);
        assert!(p.lines.is_empty() && p.balls.is_empty() && p.rings.is_empty());
    }

    #[test]
    fn a_hidden_cloud_draws_no_puffs_or_orb() {
        let mut d = draw();
        d.hidden = true;
        d.gust = None;
        d.beams.clear();
        d.balls.clear();
        d.shock = None;
        let p = paint(Some(&d), &[], 100);
        assert!(p.balls.is_empty() && p.lines.is_empty());
    }
}
