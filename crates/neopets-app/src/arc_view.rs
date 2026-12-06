//! This build's stand-in drawings of two Gelert Assassin effects that the specs do not name (asked
//! as R-0310 (a) and (b)). Both looks are this build's own, made from textures drawn here (none are
//! read from the disc), and shaped after the user's screenshots of the original.
//!
//! - The light arc's beam (SPEC-0013 4.8; reports 280, 282 and 306, and the user's pictures of the
//!   original of 2026-12-06): a flame band from ball A to ball B, a lavender-white core streaked
//!   with magenta and a magenta fringe whose edges billow and peak like flames, about twice as wide
//!   as the beam's hit cylinder (radius 1.0). It is laid as pieces of about 3 units, each a quad
//!   turned about the beam's axis to face the camera; one flame strip runs on across eight pieces,
//!   and the whole band re-picks one of four strips every 2 ticks so it flickers. A flare of the
//!   same colours sits on each ball. It is drawn from `Play::gelert_arcs`, the live arcs' ball
//!   pairs of this tick; effect 4009 runs on him and on both balls besides (`Play::arc_look`).
//! - The rainbow dash (SPEC-0013 4.8, state 17 with clips 44 and 45; reports 283 and 307):
//!   four-point star sparkles left in the air behind the boss while he runs between the rainbow
//!   locators (points 0 to 7, not the end clip), each living 30 ticks and turning from yellow
//!   through green, cyan and blue to purple as it ages.

use bevy::prelude::*;

use crate::{set_if, PlayState};

/// Arcs drawn at once (the boss and, in principle, a clone).
const ARCS: usize = 2;
/// Flame pieces per arc and the length of each (a longer arc stretches its pieces).
const PIECES: usize = 48;
const PIECE: f32 = 3.0;
/// The band's full width (the hit cylinder is 2.0 across; the user's pictures of the original
/// show a band about twice that).
const WIDTH: f32 = 4.2;
/// Flame strips to flicker between.
const STRIPS: usize = 4;
/// Pieces one strip spans: each piece shows its eighth of the strip, so the flame's lobes run on
/// across the pieces with no repeat at each piece's ends.
const SPAN: usize = 8;
/// The flare drawn on each ball (its full width).
const FLARE: f32 = 3.2;

/// Sparkles alive at once, each one's life in ticks, sparkles started per dashing boss per tick.
const SPARKS: usize = 360;
const SPARK_LIFE: u64 = 30;
const SPARKS_PER_TICK: usize = 4;
/// A sparkle's full width when new.
const SPARK_SIZE: f32 = 0.75;
/// Its colours as it ages, newest first.
const RAINBOW: [[f32; 3]; 6] = [[1.0, 0.95, 0.55], [0.95, 0.9, 0.25], [0.45, 1.0, 0.4], [0.3, 0.95, 1.0], [0.35, 0.5, 1.0], [0.75, 0.35, 1.0]];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Piece(usize),
    Flare(usize),
}

/// One drawn piece of arc `arc`.
#[derive(Component)]
pub struct ArcPart {
    arc: usize,
    kind: Kind,
}

/// One pooled rainbow sparkle quad.
#[derive(Component)]
pub struct Spark(usize);

/// A small integer hash to a value in -1..1 (flicker and placement; no game RNG is used).
fn jitter(seed: u64, a: usize, i: usize, axis: u64) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (a as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (i as u64).wrapping_mul(0x1656_67B1_9E37_79F9) ^ axis.wrapping_mul(0x27D4_EB2F_1656_67C5);
    x ^= x >> 31;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 29;
    (x & 0xFFFF) as f32 / 32767.5 - 1.0
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

const WHITE: [f32; 3] = [1.0, 0.92, 1.0];
const MAGENTA: [f32; 3] = [0.88, 0.22, 0.95];

/// Colour and alpha at distance d from the centre, where 1 is the flame's edge; streak (0 to 1)
/// mixes magenta into the core as well.
fn flame_texel(d: f32, streak: f32) -> [u8; 4] {
    let m = smoothstep(0.34, 0.8, d).max(0.8 * streak);
    let a = 1.0 - smoothstep(0.6, 1.0, d);
    let c: [f32; 3] = std::array::from_fn(|k| WHITE[k] + (MAGENTA[k] - WHITE[k]) * m);
    [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, (a * 255.0) as u8]
}

/// Flame strip s, spanning `SPAN` pieces: u runs along the beam, v across it (0 the top edge).
/// Each edge's reach is a sum of whole-period waves, so the strip's ends meet and it repeats along
/// a long beam without a seam. The top edge licks higher than the bottom. The waves run from one
/// to eight pieces long down to about a third of a piece, so the edges billow in uneven soft lobes
/// as in the user's pictures of the original.
fn flame_strip(s: usize) -> Image {
    const W: u32 = 128 * SPAN as u32;
    const H: u32 = 64;
    let edge = |u: f32, side: u64, base: f32, amp: f32| {
        let mut e = base;
        for (j, k) in [1.0f32, 3.0, 5.0, 8.0, 13.0, 21.0, 34.0].into_iter().enumerate() {
            let phase = std::f32::consts::PI * jitter(s as u64, j, 0, side);
            let w = amp * (0.5 + 0.5 * jitter(s as u64, j, 1, side).abs()) / (1.0 + j as f32 * 0.35);
            e += w * (std::f32::consts::TAU * k * u + phase).sin();
        }
        e.clamp(0.2, 0.5)
    };
    let mut rgba = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        let dv = (y as f32 + 0.5) / H as f32 - 0.5;
        for x in 0..W {
            let u = x as f32 / W as f32;
            let reach = if dv < 0.0 { edge(u, 0, 0.38, 0.16) } else { edge(u, 1, 0.34, 0.11) };
            // Magenta streaks drawn out along the beam through the white core (the user's
            // pictures): five thin lanes across the band, each wandering a little in v and broken
            // into dashes of about one to three units along it.
            let streak = (0..5usize)
                .map(|l| {
                    let k = [3.0f32, 5.0, 7.0, 9.0, 11.0][l];
                    let lane = (l as f32 - 2.0) * 0.1 + 0.035 * (std::f32::consts::TAU * k * u + std::f32::consts::PI * jitter(s as u64, l, 3, 0)).sin();
                    let on = (std::f32::consts::TAU * (k + 1.0) * u + std::f32::consts::PI * jitter(s as u64, l, 4, 0)).sin().max(0.0);
                    (-((dv - lane) / 0.03).powi(2)).exp() * on
                })
                .fold(0.0f32, f32::max);
            rgba.extend(flame_texel(dv.abs() / reach, streak));
        }
    }
    let mut image = crate::rgba_image(W, H, rgba);
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

/// The ball flare: a round flame of the same colours with ragged lobes.
fn flare_image() -> Image {
    const N: u32 = 64;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = ((x as f32 + 0.5) / N as f32 - 0.5, (y as f32 + 0.5) / N as f32 - 0.5);
            let angle = dy.atan2(dx);
            let reach = 0.36 + 0.06 * (5.0 * angle).sin() + 0.04 * (9.0 * angle + 1.3).sin();
            rgba.extend(flame_texel((dx * dx + dy * dy).sqrt() / reach, 0.0));
        }
    }
    let mut image = crate::rgba_image(N, N, rgba);
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

/// A four-point star: a soft centre and two thin crossed rays, white (the material tints it).
fn star_image() -> Image {
    const N: u32 = 64;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = (((x as f32 + 0.5) / N as f32 - 0.5).abs() * 2.0, ((y as f32 + 0.5) / N as f32 - 0.5).abs() * 2.0);
            let ray = |a: f32, b: f32| (1.0 - a).max(0.0).powi(2) * (-b * b / 0.006).exp();
            let r2 = dx * dx + dy * dy;
            // A bright centre with a soft glow round it (the user's pictures of the original).
            let core = (-r2 / 0.02).exp() + 0.3 * (-r2 / 0.09).exp();
            let a = (ray(dx, dy) + ray(dy, dx) + core).min(1.0);
            rgba.extend([255, 255, 255, (a * 255.0) as u8]);
        }
    }
    let mut image = crate::rgba_image(N, N, rgba);
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

fn additive(images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>, image: Image, colour: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: colour, base_color_texture: Some(images.add(image)), unlit: true, alpha_mode: AlphaMode::Add, double_sided: true, cull_mode: None, ..default() })
}

#[derive(Default)]
pub struct Made {
    strips: Vec<Handle<StandardMaterial>>,
    rainbow: Vec<Handle<StandardMaterial>>,
}

#[allow(clippy::too_many_arguments)]
pub fn sync(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    mut parts: Query<(&ArcPart, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut made: Local<Made>,
) {
    let Some(state) = state else { return };
    if made.strips.is_empty() {
        let quad = meshes.add(Rectangle::new(1.0, 1.0));
        // Piece j of a span shows the strip's u from j / SPAN to (j + 1) / SPAN.
        let spans: Vec<Handle<Mesh>> = (0..SPAN)
            .map(|j| {
                let mut mesh = Mesh::from(Rectangle::new(1.0, 1.0));
                if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
                    for t in uv.iter_mut() {
                        t[0] = (j as f32 + t[0]) / SPAN as f32;
                    }
                }
                meshes.add(mesh)
            })
            .collect();
        made.strips = (0..STRIPS).map(|s| additive(&mut images, &mut materials, flame_strip(s), Color::WHITE)).collect();
        let flare = additive(&mut images, &mut materials, flare_image(), Color::WHITE);
        for arc in 0..ARCS {
            for kind in (0..PIECES).map(Kind::Piece).chain((0..2).map(Kind::Flare)) {
                let (mesh, material) = match kind {
                    Kind::Flare(_) => (quad.clone(), flare.clone()),
                    Kind::Piece(i) => (spans[i % SPAN].clone(), made.strips[0].clone()),
                };
                commands.spawn((ArcPart { arc, kind }, Mesh3d(mesh), MeshMaterial3d(material), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
            }
        }
        return;
    }
    let play = &state.play;
    let Some(camera) = cameras.iter().next() else { return };
    let (eye, turn) = (camera.translation(), camera.compute_transform().rotation);
    let seed = play.ticks / 2;
    for (part, mut t, mut vis, mut material) in &mut parts {
        let Some(&(a, b)) = play.gelert_arcs.get(part.arc) else {
            set_if(&mut vis, Visibility::Hidden);
            continue;
        };
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let length = a.distance(b);
        let placed = match part.kind {
            Kind::Piece(i) => {
                let step = (length / PIECES as f32).max(PIECE);
                let (from, to) = (i as f32 * step, ((i + 1) as f32 * step).min(length));
                (to > from + 1e-3).then(|| {
                    let along = (b - a) / length;
                    let (p, q) = (a + along * from, a + along * to);
                    let mid = (p + q) * 0.5;
                    // The band's top edge (the higher licks) kept upward.
                    let width = along.cross(eye - mid).try_normalize().unwrap_or(Vec3::Y);
                    let width = if width.y < 0.0 { -width } else { width };
                    // One strip for the whole band at a time, so its lobes run on from piece to piece.
                    let strip = (jitter(seed, part.arc, 0, 7).abs() * STRIPS as f32) as usize % STRIPS;
                    if material.0 != made.strips[strip] {
                        material.0 = made.strips[strip].clone();
                    }
                    Transform::from_translation(mid).with_rotation(Quat::from_mat3(&Mat3::from_cols(along, width, along.cross(width)))).with_scale(Vec3::new(to - from, WIDTH, 1.0))
                })
            }
            Kind::Flare(k) => {
                let spin = Quat::from_rotation_z(std::f32::consts::PI * jitter(seed, part.arc, k, 9));
                Some(Transform::from_translation(if k == 0 { a } else { b }).with_rotation(turn * spin).with_scale(Vec3::splat(FLARE)))
            }
        };
        match placed {
            Some(p) => {
                set_if(&mut t, p);
                set_if(&mut vis, Visibility::Visible);
            }
            None => set_if(&mut vis, Visibility::Hidden),
        }
    }
}

/// One live sparkle: where it was left, the tick it started and its own twinkle phase.
#[derive(Clone, Copy)]
struct Sparkle {
    at: Vec3,
    born: u64,
    phase: f32,
}

#[derive(Default)]
pub struct Trail {
    sparks: Vec<Sparkle>,
    last: u64,
    next: usize,
}

/// The rainbow dash's sparkle trail (report 307): see the module notes.
#[allow(clippy::too_many_arguments)]
pub fn sync_rainbow(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    mut quads: Query<(&Spark, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut made: Local<Made>,
    mut trail: Local<Trail>,
) {
    let Some(state) = state else { return };
    if made.rainbow.is_empty() {
        let quad = meshes.add(Rectangle::new(1.0, 1.0));
        let star = images.add(star_image());
        made.rainbow = RAINBOW.iter().map(|c| materials.add(StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), base_color_texture: Some(star.clone()), unlit: true, alpha_mode: AlphaMode::Add, double_sided: true, cull_mode: None, ..default() })).collect();
        for k in 0..SPARKS {
            commands.spawn((Spark(k), Mesh3d(quad.clone()), MeshMaterial3d(made.rainbow[0].clone()), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
        }
        trail.sparks = vec![Sparkle { at: Vec3::ZERO, born: 0, phase: 0.0 }; SPARKS];
        return;
    }
    let play = &state.play;
    let now = play.ticks;
    if now < trail.last {
        // A new run or a reload: drop the old trail.
        trail.sparks.iter_mut().for_each(|s| s.born = 0);
        trail.last = now;
    }
    // Start the sparkles of each tick since the last frame (at most one life's worth).
    let dashing: Vec<Vec3> = play.characters.iter().filter(|c| !c.inactive && !c.deactivated && c.gelert.as_ref().is_some_and(|g| matches!(g.state, neopets_sim::gelert::State::Rainbow(k) if k < 8))).map(|c| Vec3::from(c.position)).collect();
    for tick in (trail.last + 1).max(now.saturating_sub(SPARK_LIFE))..=now {
        for (j, p) in dashing.iter().enumerate() {
            for n in 0..SPARKS_PER_TICK {
                let i = j * SPARKS_PER_TICK + n;
                let at = *p + Vec3::new(0.9 * jitter(tick, i, 0, 1), 1.9 + 1.2 * jitter(tick, i, 0, 2), 0.9 * jitter(tick, i, 0, 3));
                let k = trail.next;
                trail.sparks[k] = Sparkle { at, born: tick, phase: 3.0 * jitter(tick, i, 0, 4) };
                trail.next = (k + 1) % SPARKS;
            }
        }
    }
    trail.last = now;
    let Some(camera) = cameras.iter().next() else { return };
    let turn = camera.compute_transform().rotation;
    for (spark, mut t, mut vis, mut material) in &mut quads {
        let s = trail.sparks[spark.0];
        let age = now.wrapping_sub(s.born);
        if s.born == 0 || age >= SPARK_LIFE {
            set_if(&mut vis, Visibility::Hidden);
            continue;
        }
        let f = age as f32 / SPARK_LIFE as f32;
        let colour = ((f * RAINBOW.len() as f32) as usize).min(RAINBOW.len() - 1);
        if material.0 != made.rainbow[colour] {
            material.0 = made.rainbow[colour].clone();
        }
        let twinkle = 0.75 + 0.25 * (age as f32 * 0.9 + s.phase).sin();
        // The stars keep most of their size to the end of the trail, so its purple tail shows as
        // in the user's pictures of the original (report 307), and shrink away in the last tenth.
        let size = SPARK_SIZE * (1.0 - 0.3 * f) * ((1.0 - f) / 0.1).min(1.0) * twinkle;
        set_if(&mut t, Transform::from_translation(s.at + Vec3::Y * 0.01 * age as f32).with_rotation(turn).with_scale(Vec3::new(size, size, 1.0)));
        set_if(&mut vis, Visibility::Visible);
    }
}
