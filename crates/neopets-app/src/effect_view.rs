//! Effect sprites (SPEC-0034 4.7): each frame the live sprite particles are drawn as
//! camera-facing quads turned by their spin angle, one mesh per material group of the resource-9
//! shader list, with the group's texture and its blend (alpha or additive). The vertex colour is
//! the particle's colour bytes on the GS scale (128 is 1.0). Light emitters are not drawn; model
//! particles are `sync_effect_models` in main.
use crate::PlayState;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Component)]
/// An effect batch: its material group, and the player whose view alone draws it (an item
/// popup's sparkles: 0 player 1, 1 to 3 the others; `coop::view_layer`), None for the shared.
pub struct EffectBatch(pub usize, pub Option<u8>);

/// The trails of one material group.
#[derive(Component)]
pub struct TrailBatch(usize);

/// The trails' material groups (SPEC-0034 2.9 and 3.8), both additive: common object 297's, and
/// 298's for the marker.
const TRAIL_GROUPS: [usize; 2] = [11, 12];

/// A trail batch's mesh and its material, once made.
type TrailMesh = Option<(Handle<Mesh>, Option<Handle<StandardMaterial>>)>;

/// The swing trails (SPEC-0034 3.8 Draw): quads between consecutive samples, from point 1 to point
/// 2 of each, with the sample colours (GS scale). The trail coordinate runs along the texture's S
/// axis and repeats; the side value is 1 at point 1 and 0 at point 2. One mesh for each material
/// group; the quads of one trail are never joined to another's.
#[allow(clippy::too_many_arguments)]
pub fn sync_trails(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    mut batch: Query<(&TrailBatch, &mut Visibility)>,
    mut made: Local<[TrailMesh; 2]>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let _span = crate::perf::span("sync_trails");
    // NEOPETS_PERF_NOFX: the effect and trail meshes are not updated (diagnostic, to measure
    // their uploads).
    if crate::envs::var_os("NEOPETS_PERF_NOFX").is_some() {
        return;
    }
    let Some(state) = state else { return };
    let play = &state.play;
    let k = |x: f32| (x / 128.0).clamp(0.0, 1.0);
    for (group, made) in TRAIL_GROUPS.into_iter().zip(made.iter_mut()) {
        let (mut positions, mut uvs, mut colours, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for t in play.trails.iter().filter(|t| t.record.group == group) {
            for (a, b) in t.segments() {
                let base = positions.len() as u32;
                // Trail coordinate wrap: the first end's is taken modulo 1, the second's follows it.
                let (u0, u1) = (a.u.rem_euclid(1.0), a.u.rem_euclid(1.0) + b.u - a.u);
                for (s, u, side) in [(a, u0, 1.0f32), (a, u0, 0.0), (b, u1, 0.0), (b, u1, 1.0)] {
                    positions.push(if side == 1.0 { s.p1 } else { s.p2 });
                    uvs.push([u, side]);
                    let c = s.colour;
                    colours.push([k(c[0]).powf(2.2), k(c[1]).powf(2.2), k(c[2]).powf(2.2), k(c[3])]);
                }
                indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
        let empty = indices.is_empty();
        pad_empty(&mut positions, &mut uvs, &mut colours, &mut indices);
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        mesh.insert_indices(Indices::U32(indices));
        match made.as_ref() {
            Some((h, _)) => {
                let empty_again = empty && meshes.get(h).is_some_and(|m| m.count_vertices() <= 3);
                if !empty_again {
                    if let Some(mut m) = meshes.get_mut(h) {
                        *m = mesh;
                    }
                }
            }
            None if empty => {}
            None => {
                let material = play.effect_images.get(group).and_then(|g| {
                    let image = g.image.as_ref()?;
                    let mut texture = crate::rgba_image(image.width, image.height, image.rgba.clone());
                    // Both texture axes repeat (3.8 Draw). The sampler was clamped before report
                    // 237, so past the texture's width the ribbon was one smeared column.
                    texture.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
                        address_mode_u: bevy::image::ImageAddressMode::Repeat,
                        address_mode_v: bevy::image::ImageAddressMode::Repeat,
                        ..bevy::image::ImageSamplerDescriptor::linear()
                    });
                    Some(materials.add(StandardMaterial {
                        base_color_texture: Some(images.add(texture)),
                        unlit: true,
                        alpha_mode: if g.additive { AlphaMode::Add } else { AlphaMode::Blend },
                        cull_mode: None,
                        ..default()
                    }))
                });
                let h = meshes.add(mesh);
                if let Some(m) = &material {
                    commands.spawn((TrailBatch(group), Mesh3d(h.clone()), MeshMaterial3d(m.clone()), Transform::default(), Visibility::Visible, bevy::camera::visibility::NoFrustumCulling, bevy::light::NotShadowCaster));
                }
                *made = Some((h, material));
            }
        }
        for (_, mut vis) in batch.iter_mut().filter(|(b, _)| b.0 == group) {
            *vis = if empty { Visibility::Hidden } else { Visibility::Visible };
        }
    }
}

/// An empty batch keeps one triangle of zero size: a mesh with no vertices gives up its GPU
/// buffer slot, and the next write into the same mesh then copied into a slot already freed
/// (Bevy's "Use-after-free: attempted to copy element data for an unallocated key", logged in
/// pairs when the last swing trail ended; user's log of 2026-11-13).
fn pad_empty(positions: &mut Vec<[f32; 3]>, uvs: &mut Vec<[f32; 2]>, colours: &mut Vec<[f32; 4]>, indices: &mut Vec<u32>) {
    if indices.is_empty() {
        positions.extend([[0.0; 3]; 3]);
        uvs.extend([[0.0; 2]; 3]);
        colours.extend([[0.0; 4]; 3]);
        indices.extend([0, 1, 2]);
    }
}

/// The materials made so far, by group, and each batch's mesh.
#[derive(Default)]
pub struct Batches {
    materials: HashMap<usize, Option<Handle<StandardMaterial>>>,
    meshes: HashMap<(usize, Option<u8>), Handle<Mesh>>,
}

#[allow(clippy::too_many_arguments)]
pub fn sync_effects(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    cameras: Query<(&GlobalTransform, Option<&crate::orbit::Orbit>, Option<&crate::coop::PlayerCam>), (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    mut batches: Query<(&EffectBatch, &mut Visibility)>,
    mut made: Local<Batches>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut anchor: Local<Option<Handle<Mesh>>>,
) {
    let _span = crate::perf::span("sync_effects");
    // A mesh of the effect and trail batches' layout (position, UV, colour; 32-bit indices) that
    // never changes. Bevy keeps each vertex layout in its own GPU buffers and frees the changed
    // meshes before placing them again, destroying a buffer left empty; with only the per-frame
    // batches in it, the buffers were destroyed and made anew every frame, about 1 ms a frame in
    // view 27 (performance pass of 2026-11-12). The anchor keeps them alive.
    if anchor.is_none() {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 4]);
        m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; 4]);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 4]);
        m.insert_indices(Indices::U32(vec![0, 0, 0]));
        *anchor = Some(meshes.add(m));
    }
    // NEOPETS_PERF_NOFX: the effect and trail meshes are not updated (diagnostic, to measure
    // their uploads).
    if crate::envs::var_os("NEOPETS_PERF_NOFX").is_some() {
        return;
    }
    let Some(state) = state else { return };
    if cameras.is_empty() {
        return;
    }
    let play = &state.play;
    // An item popup's sparkles are drawn on its player's view alone, turned to that player's
    // camera (co-op: another player's camera close by saw them floating in the world); the rest
    // are shared, turned to the first camera as before.
    let popups: HashMap<usize, u8> = play.popup_effects().into_iter().map(|(h, seat)| (h, seat.map_or(0, |i| i as u8 + 1))).collect();
    let view_of = |p: &neopets_sim::effect::Particle| -> Option<u8> {
        if popups.is_empty() {
            return None;
        }
        let source = play.effects.spawners.get(p.spawner)?.as_ref()?.source?;
        popups.get(&source).copied()
    };
    let facing = |view: Option<u8>| -> Option<(Vec3, Vec3)> {
        let g = match view {
            None => cameras.iter().next(),
            Some(0) => cameras.iter().find(|(_, orbit, pc)| orbit.is_some() && pc.is_none()),
            Some(v) => cameras.iter().find(|(.., pc)| pc.is_some_and(|c| c.0 == v as usize - 1)),
        }?
        .0;
        Some((g.right().as_vec3(), g.up().as_vec3()))
    };
    let mut by_group: HashMap<(usize, Option<u8>), Vec<(&neopets_sim::effect::Particle, [u8; 4])>> = HashMap::new();
    for (p, group) in play.effects.sprites(&play.effect_table) {
        by_group.entry((group, view_of(p))).or_default().push((p, p.bytes()));
    }
    for (&(group, view), sprites) in &by_group {
        let Some((right, up)) = facing(view) else { continue };
        let material = made
            .materials
            .entry(group)
            .or_insert_with(|| {
                let g = play.effect_images.get(group)?;
                let image = g.image.as_ref()?;
                let mut texture = crate::rgba_image(image.width, image.height, image.rgba.clone());
                texture.sampler = bevy::image::ImageSampler::linear();
                Some(materials.add(StandardMaterial {
                    base_color_texture: Some(images.add(texture)),
                    unlit: true,
                    alpha_mode: if g.additive { AlphaMode::Add } else { AlphaMode::Blend },
                    cull_mode: None,
                    ..default()
                }))
            })
            .clone();
        let Some(material) = material else { continue };
        let mut positions = Vec::with_capacity(sprites.len() * 4);
        let mut uvs = Vec::with_capacity(sprites.len() * 4);
        let mut colours = Vec::with_capacity(sprites.len() * 4);
        let mut indices = Vec::with_capacity(sprites.len() * 6);
        for (p, b) in sprites {
            let (s, c) = (neopets_sim::effect::series_sin(p.spin), neopets_sim::effect::series_cos(p.spin));
            let centre = Vec3::from(p.position);
            let base = positions.len() as u32;
            for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                // SPEC-0034 16.4: lane z is the half-width; lane x reaches up to the top edge
                // and lane y down to the bottom edge.
                // The sprite's screen size uses the focal length 512 on both axes against the 3D
                // projection's 409.6 and 477.87, so it is 1.25 times as wide and 1.07 times as tall
                // as a world quad of the same size (16.4, High; user's reports 83 and 85: the
                // fire walls looked thin).
                const WIDE: f32 = 512.0 / 409.6;
                const TALL: f32 = 512.0 / 477.87;
                let (x, y) = (u * p.half[2] * WIDE, if v > 0.0 { p.half[0] } else { -p.half[1] } * TALL);
                positions.push((centre + right * (x * c - y * s) + up * (x * s + y * c)).to_array());
                uvs.push([(u + 1.0) * 0.5, (1.0 - v) * 0.5]);
                // The GS scale: a byte of 128 is 1.0; Bevy blends vertex colour in linear space.
                let k = |x: u8| (x as f32 / 128.0).min(1.0);
                colours.push([k(b[0]).powf(2.2), k(b[1]).powf(2.2), k(b[2]).powf(2.2), k(b[3])]);
            }
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        let empty = indices.is_empty();
        pad_empty(&mut positions, &mut uvs, &mut colours, &mut indices);
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        mesh.insert_indices(Indices::U32(indices));
        match made.meshes.get(&(group, view)) {
            Some(h) => {
                let empty_again = empty && meshes.get(h).is_some_and(|m| m.count_vertices() <= 3);
                if !empty_again {
                    if let Some(mut m) = meshes.get_mut(h) {
                        *m = mesh;
                    }
                }
            }
            None => {
                let h = meshes.add(mesh);
                made.meshes.insert((group, view), h.clone());
                let mut e = commands.spawn((EffectBatch(group, view), Mesh3d(h), MeshMaterial3d(material), Transform::default(), Visibility::Visible, bevy::camera::visibility::NoFrustumCulling, bevy::light::NotShadowCaster));
                if let Some(v) = view {
                    e.insert(bevy::camera::visibility::RenderLayers::layer(crate::coop::view_layer(v.checked_sub(1).map(usize::from))));
                }
            }
        }
    }
    for (b, mut vis) in &mut batches {
        *vis = if by_group.contains_key(&(b.0, b.1)) { Visibility::Visible } else { Visibility::Hidden };
    }
}

