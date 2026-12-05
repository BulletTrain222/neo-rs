//! The Cloud Beast's body in motion (this build's own art and animation; the disc has no
//! model, skeleton or clips for this cut boss, SPEC-0010 Placement and reachability).
//!
//! The stand-in model (`placeholder::cloud_beast`, the user's Tempest Golem or the procedural
//! Cloudbreaker) is one mesh with no rig. Here it gets a small rig of this build's own: five
//! bones (body, the two arms, the head and the wisp tail) with pivots placed from the model's
//! bounds, and every vertex weighted to the body and at most two others by smooth falloffs of
//! its place, so the arms swing and the head turns without tearing the mesh. It is drawn
//! through the GPU skinning path (`gpu_skin`), as characters are.
//!
//! The pose follows the boss's stand-in clip (`neopets_sim::cloudbeast::clip_len` ids): an idle
//! breath, the fidget's flex, the gust's wind-up and thrust, both arms raised to call the
//! lightning, the shock's arms flung wide, an overhead slam for the bouncing balls, the guard's
//! crossed arms in the reaction, a recoil for the special reply, and a slump at the defeat.
//! Each bone eases toward its target, so clips blend instead of snapping. The body's bob, lean
//! and scale (`Play::cloud_pose`) stay as before; these poses ride on top.

use bevy::prelude::*;

use crate::gpu_skin;
use crate::play::GolemView;
use crate::PlayState;
use neopets_data::anim::Affine;
use neopets_data::model::ModelData;

pub const BONES: usize = 5;
const BODY: usize = 0;
const ARM_A: usize = 1;
const ARM_B: usize = 2;
const HEAD: usize = 3;
const TAIL: usize = 4;

/// A bone's parent (the body has none).
const PARENT: [Option<usize>; BONES] = [None, Some(BODY), Some(BODY), Some(BODY), Some(BODY)];

/// The rig: bone pivots in model space (the model faces +z, its ground at y 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    pub pivots: [[f32; 3]; BONES],
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Rig {
    /// Pivots from the model's bounds: the body's middle, the shoulders at 0.62 of the half
    /// width and 0.74 of the height, the neck at 0.80, the tail's root at 0.22.
    pub fn of(min: [f32; 3], max: [f32; 3]) -> Self {
        let h = (max[1] - min[1]).max(1e-3);
        let w = min[0].abs().max(max[0].abs()).max(1e-3);
        let y = |f: f32| min[1] + f * h;
        Rig { pivots: [[0.0, y(0.45), 0.0], [-0.62 * w, y(0.74), 0.0], [0.62 * w, y(0.74), 0.0], [0.0, y(0.80), 0.0], [0.0, y(0.22), 0.0]] }
    }

    /// The bones and weights of a vertex at `p`: the body, plus the arm on its side and the head
    /// or the tail, normalised (three influences, as the skinning path takes).
    pub fn weights(min: [f32; 3], max: [f32; 3], p: [f32; 3]) -> ([u16; 3], [f32; 3]) {
        let h = (max[1] - min[1]).max(1e-3);
        let w = min[0].abs().max(max[0].abs()).max(1e-3);
        let (nx, ny) = (p[0] / w, (p[1] - min[1]) / h);
        let below_shoulder = 1.0 - smooth(0.66, 0.80, ny);
        let arm_a = smooth(0.40, 0.64, -nx) * below_shoulder;
        let arm_b = smooth(0.40, 0.64, nx) * below_shoulder;
        let centre = 1.0 - smooth(0.30, 0.50, nx.abs());
        let head = smooth(0.80, 0.90, ny) * centre;
        let tail = (1.0 - smooth(0.12, 0.25, ny)) * centre;
        let (arm, arm_w) = if arm_a >= arm_b { (ARM_A, arm_a) } else { (ARM_B, arm_b) };
        let (end, end_w) = if head >= tail { (HEAD, head) } else { (TAIL, tail) };
        let body_w = (1.0 - arm_w - end_w).max(0.0);
        let sum = (body_w + arm_w + end_w).max(1e-6);
        ([BODY as u16, arm as u16, end as u16], [body_w / sum, arm_w / sum, end_w / sum])
    }
}

/// The target rotation of each bone (in model space, about its pivot) for the boss's clip at
/// progress `p`, `t` seconds of game time, and the lightning's phase.
pub fn target(v: &GolemView, t: f32) -> [Quat; BONES] {
    let pi = std::f32::consts::PI;
    let p = v.progress;
    let x = Quat::from_rotation_x;
    let y = Quat::from_rotation_y;
    let z = Quat::from_rotation_z;
    // An arm turned by (forward raise, outward spread): a raise toward +z is a negative turn
    // about x; outward is +z-turn for the +x arm and -z-turn for the -x arm.
    let arms = |raise: f32, spread: f32| [x(-raise) * z(-spread), x(-raise) * z(spread)];
    let breath = (t * 1.7).sin();
    let mut out = [Quat::IDENTITY; BONES];
    let mut set_arms = |a: [Quat; 2]| {
        out[ARM_A] = a[0];
        out[ARM_B] = a[1];
    };
    if v.dying.is_some() {
        set_arms(arms(-0.35, -0.15));
        out[HEAD] = x(0.55);
        out[BODY] = x(0.25);
        return out;
    }
    match v.clip {
        // Fidget: a double flex, arms pumping out and the head shaking.
        5 => {
            let f = (p * 2.0 * pi).sin().abs();
            set_arms(arms(0.5 * f, 0.7 * f));
            out[HEAD] = y(0.35 * (p * 4.0 * pi).sin());
        }
        // Gust wind-up: arms drawn back and out, the body leaning back.
        6 => {
            let k = smooth(0.0, 1.0, p);
            set_arms(arms(-0.5 * k, 0.3 * k));
            out[BODY] = x(-0.22 * k);
            out[HEAD] = x(-0.15 * k);
        }
        // The gust: both fists thrust forward hard, the body leaning in.
        7 => {
            let k = smooth(0.0, 0.25, p);
            set_arms(arms(1.05 * k, -0.12 * k));
            out[BODY] = x(0.25 * k);
        }
        // Travel and run-out: the arms come back down.
        22 => {
            set_arms(arms(0.9 * (1.0 - p), 0.0));
        }
        // Lightning: both arms raised high, trembling, the head up; the wind-up raises them.
        8 => {
            let k = if v.lightning == Some(0) { smooth(0.0, 0.6, p) } else { 1.0 };
            let shake = 0.05 * (t * 38.0).sin();
            set_arms(arms(1.0 * k + shake, 0.6 * k - shake));
            out[HEAD] = x(-0.45 * k);
            out[BODY] = x(-0.28 * k);
        }
        // Lightning recovery: arms lowering.
        10 => {
            set_arms(arms(1.1 * (1.0 - smooth(0.0, 1.0, p)), 0.3 * (1.0 - p)));
        }
        // Shock: gather in, flung wide with a tremble, then back.
        11 => {
            set_arms(arms(0.6 * p, -0.35 * p));
            out[BODY] = x(0.18 * p);
        }
        12 => {
            let shake = 0.08 * (t * 30.0).sin();
            set_arms(arms(0.3 + shake, 0.9 - shake));
            out[HEAD] = x(-0.35);
        }
        13 => {
            set_arms(arms(0.3 * (1.0 - p), 0.9 * (1.0 - p)));
        }
        // Bouncing balls: both arms up overhead, then a slam down at the ball event (0.5).
        14 => {
            let up = smooth(0.0, 0.42, p) * (1.0 - smooth(0.45, 0.55, p));
            let slam = smooth(0.45, 0.55, p) * (1.0 - smooth(0.75, 1.0, p));
            set_arms(arms(1.3 * up + 0.25 * slam, 0.15 * up));
            out[BODY] = x(-0.3 * up + 0.35 * slam);
            out[HEAD] = x(-0.25 * up + 0.2 * slam);
        }
        // The special reply: recoil from its own bolt, arms flung back, head thrown back.
        15 | 16 => {
            let k = (p * pi).sin();
            set_arms(arms(-0.55 * k, 0.55 * k));
            out[BODY] = x(-0.35 * k);
            out[HEAD] = x(-0.55 * k);
        }
        // The reaction's guard: forearms crossed in front of the face.
        23 => {
            set_arms(arms(1.0, -0.45));
            out[HEAD] = x(0.15);
            out[BODY] = x(0.05 * (t * 9.0).sin());
        }
        // Idle: breathing, a slow sway.
        _ => {
            set_arms(arms(0.08 * breath, 0.06 + 0.05 * (t * 1.1).sin()));
            out[HEAD] = x(0.05 * (t * 1.3).sin()) * y(0.12 * (t * 0.7).sin());
            out[BODY] = y(0.05 * (t * 0.9).sin());
        }
    }
    // The wisp tail always swishes, faster while it attacks.
    let busy = !matches!(v.clip, 4 | 5);
    out[TAIL] = y((if busy { 0.5 } else { 0.35 }) * (t * if busy { 3.5 } else { 2.1 }).sin()) * x(0.15 * (t * 1.6).sin());
    out
}

/// The model-space skin matrices of the bones for these rotations (each about its pivot, the
/// children after their parent).
pub fn matrices(rig: &Rig, rot: &[Quat; BONES]) -> [Affine; BONES] {
    let mut out = [Affine::IDENTITY; BONES];
    for b in 0..BONES {
        let p = Vec3::from(rig.pivots[b]);
        let local = Mat4::from_translation(p) * Mat4::from_quat(rot[b]) * Mat4::from_translation(-p);
        let parent = PARENT[b].map_or(Mat4::IDENTITY, |q| to_mat4(&out[q]));
        out[b] = to_affine(&(parent * local));
    }
    out
}

fn to_mat4(a: &Affine) -> Mat4 {
    Mat4::from_cols(Vec3::from(a.cols[0]).extend(0.0), Vec3::from(a.cols[1]).extend(0.0), Vec3::from(a.cols[2]).extend(0.0), Vec3::from(a.t).extend(1.0))
}

fn to_affine(m: &Mat4) -> Affine {
    Affine { cols: [m.x_axis.truncate().to_array(), m.y_axis.truncate().to_array(), m.z_axis.truncate().to_array()], t: m.w_axis.truncate().to_array() }
}

/// The drawn golem: its mesh entity, its joints and its rig, and the eased bone rotations.
#[derive(Default)]
pub struct Golem {
    built: Option<(Entity, Vec<Entity>, Rig)>,
    pose: [Quat; BONES],
    last: Option<f32>,
}

#[derive(Component)]
pub struct GolemMesh;

#[derive(Component)]
pub struct GolemJoint;

/// The skinned mesh of the stand-in model: its rest vertices with the rig's weights.
fn build(model: &ModelData, meshes: &mut Assets<Mesh>) -> Option<(Handle<Mesh>, Rig)> {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let rig = Rig::of(model.min, model.max);
    let mut part = model.parts.first()?.clone();
    let (bones, weights): (Vec<[u16; 3]>, Vec<[f32; 3]>) = part.positions.iter().map(|&p| Rig::weights(model.min, model.max, p)).unzip();
    part.bones = bones;
    part.weights = weights;
    part.lit = false;
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_indices(Indices::U32(part.indices.clone()));
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; part.positions.len()]);
    gpu_skin::prepare_mesh(&mut mesh, &part, BONES);
    Some((meshes.add(mesh), rig))
}

/// Spawn, pose and hide the Cloud Beast's skinned body (the boss only; its companion keeps the
/// rigid stand-in drawn with the characters).
#[allow(clippy::type_complexity)]
pub fn sync_golem(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    skin_assets: Res<gpu_skin::SkinAssets>,
    mut joints: Query<&mut GlobalTransform, With<GolemJoint>>,
    mut shown: Query<&mut Visibility, With<GolemMesh>>,
    mut golem: Local<Golem>,
    mut model: Local<Option<Option<ModelData>>>,
) {
    let view = state.as_ref().and_then(|s| s.play.golem_view());
    let Some(v) = view else {
        if let Some((mesh, js, _)) = golem.built.take() {
            commands.entity(mesh).despawn();
            for j in js {
                commands.entity(j).despawn();
            }
        }
        return;
    };
    if golem.built.is_none() {
        let m = model.get_or_insert_with(|| Some(crate::placeholder::cloud_beast()));
        let Some((mesh, rig)) = m.as_ref().and_then(|m| build(m, &mut meshes)) else { return };
        let js: Vec<Entity> = (0..BONES + gpu_skin::DATA_JOINTS + 1).map(|_| commands.spawn((GlobalTransform::IDENTITY, GolemJoint)).id()).collect();
        let material = materials.add(StandardMaterial { unlit: true, cull_mode: None, ..default() });
        let e = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                Visibility::Hidden,
                bevy::mesh::skinning::SkinnedMesh { inverse_bindposes: skin_assets.bindposes.clone(), joints: js.clone() },
                bevy::camera::visibility::NoFrustumCulling,
                GolemMesh,
            ))
            .id();
        golem.built = Some((e, js, rig));
        golem.pose = [Quat::IDENTITY; BONES];
        golem.last = None;
    }
    let Some((mesh, js, rig)) = golem.built.clone() else { return };
    // Ease each bone toward its target: about 1/8 of the way each 60th of a second.
    let t = v.ticks as f32 / 60.0;
    let dt: f32 = golem.last.map_or(1.0, |l| (t - l).clamp(0.0, 0.5));
    golem.last = Some(t);
    let ease = 1.0 - (-dt * 9.0).exp();
    let want = target(&v, t);
    for b in 0..BONES {
        golem.pose[b] = golem.pose[b].slerp(want[b], ease);
    }
    let local = matrices(&rig, &golem.pose);
    let root = bevy::math::Affine3A::from_scale_rotation_translation(Vec3::splat(v.scale), Quat::from_rotation_y(v.facing[0].atan2(v.facing[2])) * Quat::from_rotation_x(v.lean), Vec3::from(v.position) + Vec3::Y * v.bob);
    let lights = neopets_data::light::Lights { ambient: [1.0; 3], directional: [([0.0, 1.0, 0.0], [0.0; 3]); 3] };
    let slots = if v.flash { crate::play::FLASH_COLOUR } else { v.slots };
    let look = gpu_skin::Look { light_rotation: Quat::IDENTITY, lights: &lights, tint: [1.0; 3], slots: &slots, ghost: 1.0, at: v.position };
    for (j, m) in js.iter().zip(gpu_skin::joint_matrices(&root, &local, &look)) {
        if let Ok(mut g) = joints.get_mut(*j) {
            *g = m;
        }
    }
    if let Ok(mut vis) = shown.get_mut(mesh) {
        let want = if v.hidden { Visibility::Hidden } else { Visibility::Inherited };
        if *vis != want {
            *vis = want;
        }
    }
    let _ = time;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_sum_to_one_and_follow_the_side() {
        let (min, max) = ([-3.6, 0.0, -3.1], [3.6, 6.6, 3.1]);
        for p in [[0.0, 3.0, 0.0], [3.3, 2.0, 2.5], [-3.3, 2.0, 2.5], [0.0, 6.4, -0.5], [0.0, 0.3, -0.4], [1.5, 5.0, 0.0]] {
            let (b, w) = Rig::weights(min, max, p);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{p:?} {w:?}");
            assert_eq!(b[0], BODY as u16);
            assert!(w.iter().all(|&x| (0.0..=1.0).contains(&x)));
        }
        // A fist out at +x belongs mostly to the +x arm; the crown to the head; the wisp to the tail.
        let (b, w) = Rig::weights(min, max, [3.3, 2.0, 2.5]);
        assert!(b[1] == ARM_B as u16 && w[1] > 0.9);
        let (b, w) = Rig::weights(min, max, [0.0, 6.5, 0.0]);
        assert!(b[2] == HEAD as u16 && w[2] > 0.9);
        let (b, w) = Rig::weights(min, max, [0.0, 0.2, 0.0]);
        assert!(b[2] == TAIL as u16 && w[2] > 0.9);
    }

    #[test]
    fn rest_pose_keeps_the_model_and_a_raised_arm_moves_its_fist_up() {
        let rig = Rig::of([-3.6, 0.0, -3.1], [3.6, 6.6, 3.1]);
        let rest = matrices(&rig, &[Quat::IDENTITY; BONES]);
        let fist = [3.3, 2.0, 2.5];
        assert!(rest[ARM_B].apply(fist).iter().zip(fist).all(|(a, b)| (a - b).abs() < 1e-5));
        let mut raised = [Quat::IDENTITY; BONES];
        raised[ARM_B] = Quat::from_rotation_x(-1.3);
        let up = matrices(&rig, &raised)[ARM_B].apply(fist);
        assert!(up[1] > rig.pivots[ARM_B][1], "{up:?}");
    }

    #[test]
    fn every_clip_has_a_finite_pose() {
        let mut v = GolemView::default();
        for clip in [4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 22, 23, 99] {
            for p in [0.0, 0.3, 0.5, 0.9, 1.0] {
                v.clip = clip;
                v.progress = p;
                assert!(target(&v, 3.7).iter().all(|q| q.is_finite() && (q.length() - 1.0).abs() < 1e-3), "clip {clip} at {p}");
            }
        }
    }
}
