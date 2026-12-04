//! This build's stand-in drawing of the Gelert Assassin's light arc (SPEC-0013 4.8). The spec
//! gives the arc's path and its three hit shapes (ball A, ball B and the beam between them) but
//! not the effect its set-up starts (asked as R-0310), so this look is this build's own, not the
//! original's: a purple glow as wide as the beam's hit cylinder (radius 1.0) with a bright core
//! from ball A to ball B, a jagged bolt along it re-drawn every 3 ticks, and a glowing ball at
//! each end. It is drawn from `Play::gelert_arcs`, the live arcs' ball pairs of this tick.

use bevy::prelude::*;

use crate::{set_if, PlayState};

/// Arcs drawn at once (the boss and, in principle, a clone).
const ARCS: usize = 2;
/// Segments of the jagged bolt.
const BOLT: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Glow,
    Core,
    Bolt(usize),
    Ball(usize),
}

/// One drawn piece of arc `arc`.
#[derive(Component)]
pub struct ArcPart {
    arc: usize,
    kind: Kind,
}

/// A small integer hash to a value in -1..1 (the bolt's bends; no game RNG is used).
fn jitter(seed: u64, arc: usize, i: usize, axis: u64) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (arc as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (i as u64).wrapping_mul(0x1656_67B1_9E37_79F9) ^ axis.wrapping_mul(0x27D4_EB2F_1656_67C5);
    x ^= x >> 31;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 29;
    (x & 0xFFFF) as f32 / 32767.5 - 1.0
}

/// A unit cylinder (radius 1, height 1 along Y) stretched from p to q with radius r.
fn segment(p: Vec3, q: Vec3, r: f32) -> Option<Transform> {
    let d = q - p;
    let l = d.length();
    (l > 1e-3).then(|| Transform::from_translation((p + q) * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::Y, d / l)).with_scale(Vec3::new(r, l, r)))
}

pub fn sync(mut commands: Commands, state: Option<Res<PlayState>>, mut parts: Query<(&ArcPart, &mut Transform, &mut Visibility)>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut made: Local<bool>) {
    let Some(state) = state else { return };
    if !*made {
        *made = true;
        let line = meshes.add(Cylinder::new(1.0, 1.0));
        let ball = meshes.add(Sphere::new(1.0));
        let glow = materials.add(StandardMaterial { base_color: Color::srgba(0.55, 0.15, 0.95, 0.45), unlit: true, alpha_mode: AlphaMode::Add, ..default() });
        let core = materials.add(StandardMaterial { base_color: Color::srgb(0.92, 0.78, 1.0), unlit: true, ..default() });
        let bolt = materials.add(StandardMaterial { base_color: Color::srgba(0.85, 0.55, 1.0, 0.95), unlit: true, alpha_mode: AlphaMode::Add, ..default() });
        for arc in 0..ARCS {
            for kind in [Kind::Glow, Kind::Core].into_iter().chain((0..BOLT).map(Kind::Bolt)).chain((0..2).map(Kind::Ball)) {
                let (mesh, material) = match kind {
                    Kind::Glow => (line.clone(), glow.clone()),
                    Kind::Core => (line.clone(), core.clone()),
                    Kind::Bolt(_) => (line.clone(), bolt.clone()),
                    Kind::Ball(_) => (ball.clone(), glow.clone()),
                };
                commands.spawn((ArcPart { arc, kind }, Mesh3d(mesh), MeshMaterial3d(material), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
            }
        }
        return;
    }
    let play = &state.play;
    let seed = play.ticks / 3;
    for (part, mut t, mut vis) in &mut parts {
        let Some(&(a, b)) = play.gelert_arcs.get(part.arc) else {
            set_if(&mut vis, Visibility::Hidden);
            continue;
        };
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let along = (b - a).normalize_or_zero();
        let side = along.cross(Vec3::Y).normalize_or_zero();
        let placed = match part.kind {
            Kind::Glow => segment(a, b, 1.0),
            Kind::Core => segment(a, b, 0.18),
            Kind::Bolt(i) => {
                let point = |k: usize| {
                    let f = k as f32 / BOLT as f32;
                    let bend = if k == 0 || k == BOLT { Vec3::ZERO } else { side * 0.55 * jitter(seed, part.arc, k, 0) + Vec3::Y * 0.55 * jitter(seed, part.arc, k, 1) };
                    a.lerp(b, f) + bend
                };
                segment(point(i), point(i + 1), 0.07)
            }
            Kind::Ball(k) => Some(Transform::from_translation(if k == 0 { a } else { b }).with_scale(Vec3::splat(1.3))),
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
