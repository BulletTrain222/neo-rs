//! This build's stand-in drawings of two Gelert Assassin effects that the specs do not name (asked
//! as R-0310 (a) and (b)). Both looks are this build's own, made here (nothing is read from the
//! disc for them).
//!
//! - The light arc's beam (SPEC-0013 4.8; reports 280, 282 and 306): for now a solid cylinder
//!   from ball A to ball B (the user's requests of 2026-12-06, until R-0322 says how the original
//!   draws it), opaque and steady, with flat round ends. Its side is white down the middle and
//!   magenta toward its outline as the camera sees it (the cylinder is turned about its own axis
//!   each frame so its colours line up with the camera; a cylinder looks the same at any turn),
//!   and each end is white in the middle and magenta at the rim. It is thicker than the beam's
//!   hit cylinder (radius 1.0), about as thick as the band the user's pictures of the original
//!   show. It is drawn from `Play::gelert_arcs`, the live arcs' ball pairs of this tick; effect
//!   4009 runs on him and on both balls besides (`Play::arc_look`).
//! - The rainbow dash (SPEC-0013 4.8, state 17 with clips 44 and 45; reports 283 and 307):
//!   four-point star sparkles left in the air behind the boss while he runs between the rainbow
//!   locators (points 0 to 7, not the end clip), each living 30 ticks and turning from yellow
//!   through green, cyan and blue to purple as it ages; shaped after the user's screenshots of
//!   the original.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::{set_if, PlayState};

/// Arcs drawn at once (the boss and, in principle, a clone).
const ARCS: usize = 2;
/// The beam cylinder's radius (the hit cylinder's is 1.0; the band in the user's pictures of the
/// original looks about 3.6 across) and the sides around it.
const RADIUS: f32 = 1.8;
const SIDES: usize = 48;

/// Sparkles alive at once, each one's life in ticks, sparkles started per dashing boss per tick.
const SPARKS: usize = 360;
const SPARK_LIFE: u64 = 30;
const SPARKS_PER_TICK: usize = 4;
/// A sparkle's full width when new.
const SPARK_SIZE: f32 = 0.75;
/// Its colours as it ages, newest first.
const RAINBOW: [[f32; 3]; 6] = [[1.0, 0.95, 0.55], [0.95, 0.9, 0.25], [0.45, 1.0, 0.4], [0.3, 0.95, 1.0], [0.35, 0.5, 1.0], [0.75, 0.35, 1.0]];

/// The beam cylinder of an arc (its index in `Play::gelert_arcs`).
#[derive(Component)]
pub struct ArcBeam(usize);

/// One pooled rainbow sparkle quad.
#[derive(Component)]
pub struct Spark(usize);

/// A small integer hash to a value in -1..1 (placement and twinkle; no game RNG is used).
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

const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const MAGENTA: [f32; 3] = [0.88, 0.22, 0.95];

/// The beam's colour at distance `d` from its middle as the camera sees it (0 the middle, 1 the
/// outline): white, turning magenta toward the outline, as linear vertex colour.
fn beam_colour(d: f32) -> [f32; 4] {
    let m = smoothstep(0.4, 0.92, d);
    let c: [f32; 3] = std::array::from_fn(|k| WHITE[k] + (MAGENTA[k] - WHITE[k]) * m);
    Color::srgb(c[0], c[1], c[2]).to_linear().to_f32_array()
}

/// The beam's cylinder: length 1 along x (from -0.5 to 0.5), radius 1, closed with a flat end at
/// each side. Angle 0 around it is +z, the side turned to the camera, so a point at angle a looks
/// sin a from the middle.
fn beam_mesh() -> Mesh {
    let (mut positions, mut normals, mut uvs, mut colours, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let ring = |k: usize| {
        let angle = std::f32::consts::TAU * k as f32 / SIDES as f32;
        (angle.sin(), angle.cos())
    };
    // The side: a pair of vertices (one at each end) for each step around.
    for k in 0..=SIDES {
        let (y, z) = ring(k);
        for x in [-0.5f32, 0.5] {
            positions.push([x, y, z]);
            normals.push([0.0, y, z]);
            uvs.push([x + 0.5, k as f32 / SIDES as f32]);
            colours.push(beam_colour(y.abs()));
        }
    }
    for k in 0..SIDES as u32 {
        let (l0, r0, l1, r1) = (2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 3);
        indices.extend([l0, r0, l1, r0, r1, l1]);
    }
    // The ends: a fan from a white middle to a magenta rim.
    for x in [-0.5f32, 0.5] {
        let centre = positions.len() as u32;
        positions.push([x, 0.0, 0.0]);
        normals.push([x.signum(), 0.0, 0.0]);
        uvs.push([0.5, 0.5]);
        colours.push(beam_colour(0.0));
        for k in 0..=SIDES {
            let (y, z) = ring(k);
            positions.push([x, y, z]);
            normals.push([x.signum(), 0.0, 0.0]);
            uvs.push([0.5 + 0.5 * y, 0.5 + 0.5 * z]);
            colours.push(beam_colour(1.0));
        }
        for k in 0..SIDES as u32 {
            let (p, q) = (centre + 1 + k, centre + 2 + k);
            indices.extend(if x > 0.0 { [centre, q, p] } else { [centre, p, q] });
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.insert_indices(Indices::U32(indices));
    mesh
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

#[derive(Default)]
pub struct Made {
    ready: bool,
    rainbow: Vec<Handle<StandardMaterial>>,
}

/// The light arc's beam: see the module notes.
pub fn sync(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    mut beams: Query<(&ArcBeam, &mut Transform, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut made: Local<Made>,
) {
    let Some(state) = state else { return };
    if !made.ready {
        made.ready = true;
        let cylinder = meshes.add(beam_mesh());
        let beam = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() });
        for arc in 0..ARCS {
            commands.spawn((ArcBeam(arc), Mesh3d(cylinder.clone()), MeshMaterial3d(beam.clone()), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
        }
        return;
    }
    let play = &state.play;
    let Some(camera) = cameras.iter().next() else { return };
    let eye = camera.translation();
    for (beam, mut t, mut vis) in &mut beams {
        let placed = play.gelert_arcs.get(beam.0).and_then(|&(a, b)| {
            let (a, b) = (Vec3::from(a), Vec3::from(b));
            let length = a.distance(b);
            (length > 1e-3).then(|| {
                // The cylinder along A to B, its angle 0 (+z) turned to the camera.
                let along = (b - a) / length;
                let mid = (a + b) * 0.5;
                let toward = (eye - mid).reject_from_normalized(along).try_normalize().unwrap_or_else(|| along.any_orthonormal_vector());
                Transform::from_translation(mid).with_rotation(Quat::from_mat3(&Mat3::from_cols(along, toward.cross(along), toward))).with_scale(Vec3::new(length, RADIUS, RADIUS))
            })
        });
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
