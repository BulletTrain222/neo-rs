//! Foliage patches drawn (SPEC-0060 Behavior 1 to 3, 6): the plants of the play's built patches
//! with their family model (the near model, else the far model) from the world pack's type-8
//! children by registry id (283 to 320 from resource 9), each with its yaw, scale and colour.
//! Bushes draw their main model scaled by the bush's draw scale, and their cut model in state 0.
//! No fades or far batches yet (see `neopets_sim::foliage`).
use crate::play::Play;
use bevy::prelude::*;
use neopets_data::Disc;
use neopets_data::archive::ArchiveIndex;
use std::collections::HashMap;

/// A bush plant's part: (pack, patch, plant, whether it is the cut model).
#[derive(Component, Clone, Copy)]
pub struct BushPart {
    pack: u32,
    patch: usize,
    plant: usize,
    cut: bool,
}

/// Build the models one world's patches draw: each patch model and, for bushes, the cut model.
/// A plant's frame: its yaw about up, then up turned onto its up axis (the ground normal for the
/// families that take it; SPEC-0060 Placement step 5).
fn plant_rotation(q: &neopets_sim::foliage::Placed) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, Vec3::from(q.up)) * Quat::from_rotation_y(q.yaw)
}

pub fn models(disc: &mut Disc, index: &ArchiveIndex, play: &Play, pack: u32) -> Result<HashMap<u16, neopets_data::model::ModelData>, String> {
    let Some(patches) = play.foliage.get(&pack) else { return Ok(HashMap::new()) };
    let mut ids: Vec<u16> = patches.iter().map(|p| p.model).collect();
    ids.extend(patches.iter().filter(|p| !p.bushes.is_empty()).filter_map(|p| neopets_sim::foliage::cut_model(p.model)));
    // The far sprite models (SPEC-0060 Behavior 4 far batch).
    ids.extend(patches.iter().filter_map(|p| p.kind.far));
    ids.sort_unstable();
    ids.dedup();
    // The test stage's plants borrow their models from a disc pack (the reed field's world: 909).
    let source = if pack == crate::play::STAGE_PACK || pack == crate::play::FIELD_PACK { play.stage_foliage.unwrap_or(pack) } else { pack };
    let bytes = index.read(disc, source)?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
    let mut shared: Option<(Vec<u8>, Vec<neopets_data::resource::Chunk>)> = None;
    let mut out = HashMap::new();
    for id in ids {
        let model = if (283..=320).contains(&id) {
            if shared.is_none() {
                let b = index.read(disc, neopets_data::effect::RESOURCE)?;
                let c = neopets_data::resource::walk_chunks(&b, None)?.chunks;
                shared = Some((b, c));
            }
            let (b, c) = shared.as_ref().unwrap();
            neopets_data::model::build_roles(b, c, None, Some(&[id - 283]))?
        } else {
            neopets_data::model::build_roles(&bytes, &chain.chunks, None, Some(&[id]))?
        };
        if std::env::var_os("NEOPETS_TRACE_FOLIAGE_MODELS").is_some() {
            println!("foliage model {id}: {} parts, bounds {:?} to {:?}, first part {} vertices", model.parts.len(), model.min, model.max, model.parts.first().map_or(0, |p| p.positions.len()));
        }
        if !model.parts.is_empty() {
            out.insert(id, model);
        }
    }
    Ok(out)
}

/// Whether static plants are merged per patch (NEOPETS_FOLIAGE_NOMERGE: one entity per plant and
/// part, as before; diagnostic).
pub fn merge_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NEOPETS_FOLIAGE_NOMERGE").is_none())
}

/// One mesh holding a copy of `src` for each transform, its positions moved and its normals
/// turned by each (the plants' scales are uniform, so a normal only turns), its other attributes
/// repeated and its indices offset per copy. None for an attribute kind it does not handle.
pub fn merged_copies(src: &Mesh, transforms: &[Transform]) -> Option<Mesh> {
    use bevy::mesh::{Indices, VertexAttributeValues as V};
    let n = src.count_vertices();
    // An empty result (no plants, or a part with no vertices) is no mesh: Bevy's allocator skips
    // a mesh of no vertices but still copies it, and logs "Use-after-free" each time.
    if n == 0 || transforms.is_empty() {
        return None;
    }
    let mut out = Mesh::new(src.primitive_topology(), bevy::asset::RenderAssetUsages::default());
    for (attr, values) in src.attributes() {
        let merged = match values {
            V::Float32x3(p) if attr.id == Mesh::ATTRIBUTE_POSITION.id => V::Float32x3(transforms.iter().flat_map(|t| p.iter().map(move |q| t.transform_point(Vec3::from(*q)).to_array())).collect()),
            V::Float32x3(p) if attr.id == Mesh::ATTRIBUTE_NORMAL.id => V::Float32x3(transforms.iter().flat_map(|t| p.iter().map(move |q| (t.rotation * Vec3::from(*q)).normalize_or_zero().to_array())).collect()),
            V::Float32x3(p) => V::Float32x3(transforms.iter().flat_map(|_| p.iter().copied()).collect()),
            V::Float32x2(p) => V::Float32x2(transforms.iter().flat_map(|_| p.iter().copied()).collect()),
            V::Float32x4(p) => V::Float32x4(transforms.iter().flat_map(|_| p.iter().copied()).collect()),
            _ => return None,
        };
        out.insert_attribute(attr.clone(), merged);
    }
    let indices: Vec<u32> = match src.indices() {
        Some(Indices::U16(i)) => i.iter().map(|&k| k as u32).collect(),
        Some(Indices::U32(i)) => i.clone(),
        None => (0..n as u32).collect(),
    };
    out.insert_indices(Indices::U32((0..transforms.len()).flat_map(|k| indices.iter().map(move |&i| i + (k * n) as u32)).collect()));
    Some(out)
}

/// Spawn one world's plants: each model's parts once as meshes, a material per (part material,
/// plant colour), one entity per plant and part; bush parts carry `BushPart`.
///
/// With `merge` (the Display page's Full distant foliage): a patch of plants that never move
/// (no bushes or reeds, drawn by a near model) is one entity per model part, its plants merged
/// into one mesh, shown and hidden with its patch by the zone gate (performance pass of
/// 2026-11-12: the plants were about half of the world's 8,000 entities, each costing Bevy's
/// per-entity work every frame), and the far twins, which Full detail never shows, are not
/// spawned. The original distant foliage keeps one entity per plant, which its per-plant
/// distances need.
#[allow(clippy::too_many_arguments)]
pub fn spawn<C: Component + Copy>(
    commands: &mut Commands,
    play: &Play,
    pack: u32,
    models: &HashMap<u16, neopets_data::model::ModelData>,
    tag: C,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pass1_materials: &mut Assets<crate::pass1::Pass1Material>,
    images: &mut Assets<Image>,
    merge: bool,
) -> usize {
    let Some(patches) = play.foliage.get(&pack) else { return 0 };
    let mut assets: HashMap<u16, Vec<(usize, Handle<Mesh>, Handle<StandardMaterial>)>> = HashMap::new();
    // SPEC-0003 How a pass is drawn: a near model's second-pass layer (shared per model and
    // drawn as a child-free twin of each plant's part, with the plant's components so the bush
    // and distance steps move and hide it too), and its environment-mapped pass-0 parts drawn by
    // the pass-1 shader. Far sprites keep one pass.
    type Second = (Vec<(usize, Handle<Mesh>, Handle<crate::pass1::Pass1Material>, Option<[f32; 2]>)>, HashMap<usize, Handle<crate::pass1::Pass1Material>>);
    let mut seconds: HashMap<u16, Second> = HashMap::new();
    let no_pass1 = std::env::var_os("NEOPETS_NO_PASS1").is_some();
    let mut tinted: HashMap<(AssetId<StandardMaterial>, [u8; 4]), Handle<StandardMaterial>> = HashMap::new();
    let mut count = 0;
    for (pi, p) in patches.iter().enumerate() {
        // NEOPETS_HIDE_MODEL=id: patches of that near model are not built (diagnostic).
        if std::env::var("NEOPETS_HIDE_MODEL").ok().and_then(|v| v.parse::<u16>().ok()) == Some(p.model) {
            continue;
        }
        let bush = !p.bushes.is_empty() || !p.reeds.is_empty();
        let mut drawn: Vec<(u16, bool)> = vec![(p.model, false)];
        if let Some(c) = neopets_sim::foliage::cut_model(p.model).filter(|_| !p.bushes.is_empty()) {
            drawn.push((c, true));
        }
        // A family with no near model draws its far sprite (grass).
        let far_only = p.kind.near.is_none();
        // SPEC-0060 section 3: the patch distances, from its overrides or the near model's
        // distance-cull node.
        let lod_of = |id: Option<u16>| id.and_then(|i| models.get(&i)).and_then(|m| m.lod);
        let distances = neopets_sim::foliage::Distances::of(p.overrides, lod_of(p.kind.near), p.kind.far.is_some());
        if std::env::var_os("NEOPETS_TRACE_FOLIAGE_MODELS").is_some() {
            println!("foliage patch {pi}: models {:?}/{:?}, overrides {:?}, near lod {:?}, distances {:?}", p.kind.near, p.kind.far, p.overrides, lod_of(p.kind.near), distances);
        }
        let lod = |role: Role, plane_x: bool| FoliageLod { distances, near: p.kind.near.is_some(), far: p.kind.far.is_some(), role, plane_x };
        // A family with both models also has its far sprites, shown only by the original's
        // distance rule (the Display page's "Distant foliage").
        if let (Some(_), Some(f), false) = (p.kind.near, p.kind.far, merge) {
            if let Some(model) = models.get(&f) {
                let plane_x = quad_in_x(model);
                let parts = assets.entry(f).or_insert_with(|| crate::part_assets(model, meshes, materials, images)).clone();
                for q in &p.plants {
                    let transform = Transform::from_translation(Vec3::from(q.position)).with_scale(Vec3::splat(q.scale));
                    for (_, mesh, material) in &parts {
                        let m = tinted
                            .entry((material.id(), q.colour))
                            .or_insert_with(|| {
                                let mut base = materials.get(material).cloned().unwrap_or_default();
                                let k = q.colour.map(|b| (b as f32 / 128.0).min(2.0));
                                base.base_color = Color::srgba(k[0].min(1.0), k[1].min(1.0), k[2].min(1.0), k[3].min(1.0));
                                base.alpha_mode = AlphaMode::Blend;
                                materials.add(base)
                            })
                            .clone();
                        // A far sprite is a flat card turned to the camera: it casts no shadow.
                        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(m), transform, Visibility::Hidden, tag, PatchPart { pack, patch: pi }, lod(Role::Far, plane_x), bevy::light::NotShadowCaster));
                    }
                }
            }
        }
        for (id, cut) in drawn {
            let Some(model) = models.get(&id) else { continue };
            let parts = assets.entry(id).or_insert_with(|| crate::part_assets(model, meshes, materials, images)).clone();
            let (second, env) = if far_only {
                Default::default()
            } else {
                seconds
                    .entry(id)
                    .or_insert_with(|| {
                        let second = crate::pass1_assets(model, meshes, pass1_materials, images);
                        let mut textures: HashMap<usize, Handle<Image>> = HashMap::new();
                        let env: HashMap<usize, Handle<crate::pass1::Pass1Material>> = model
                            .parts
                            .iter()
                            .enumerate()
                            .filter(|(_, q)| q.env_map && !no_pass1)
                            .filter_map(|(i, q)| {
                                let t = q.texture?;
                                let tex = model.textures.get(t)?;
                                let image = textures.entry(t).or_insert_with(|| images.add(crate::model_texture(tex))).clone();
                                Some((i, pass1_materials.add(crate::pass1::env_base_for(image, q.alpha))))
                            })
                            .collect();
                        if std::env::var_os("NEOPETS_TRACE_PASS1").is_some() && (!second.is_empty() || !env.is_empty()) {
                            println!("foliage model {id}: {} pass-1 parts, {} environment-mapped parts", second.len(), env.len());
                        }
                        (second, env)
                    })
                    .clone()
            };
            // A patch of plants that never move: one entity per model part for all its plants.
            if merge && !bush && !far_only {
                let transforms: Vec<Transform> = p.plants.iter().map(|q| Transform::from_translation(Vec3::from(q.position)).with_rotation(plant_rotation(q)).with_scale(Vec3::splat(q.scale))).collect();
                let whole = |mesh: &Handle<Mesh>, meshes: &mut Assets<Mesh>| meshes.get(mesh).and_then(|m| merged_copies(m, &transforms)).map(|m| meshes.add(m));
                for (i, mesh, material) in &parts {
                    let Some(m) = whole(mesh, meshes) else { continue };
                    let base = tinted.entry((material.id(), [0; 4])).or_insert_with(|| materials.add(materials.get(material).cloned().unwrap_or_default())).clone();
                    match env.get(i) {
                        Some(em) => commands.spawn((Mesh3d(m), MeshMaterial3d(em.clone()), Transform::IDENTITY, Visibility::Visible, tag, PatchPart { pack, patch: pi })),
                        None => commands.spawn((Mesh3d(m), MeshMaterial3d(base), Transform::IDENTITY, Visibility::Visible, tag, PatchPart { pack, patch: pi })),
                    };
                }
                for (_, mesh, material, scroll) in &second {
                    let Some(m) = whole(mesh, meshes) else { continue };
                    let mut e = commands.spawn((Mesh3d(m), MeshMaterial3d(material.clone()), Transform::IDENTITY, Visibility::Visible, tag, PatchPart { pack, patch: pi }, bevy::light::NotShadowCaster));
                    if let Some(s) = scroll {
                        e.insert(crate::pass1::Pass1Scroll(*s));
                    }
                }
                count += p.plants.len();
                continue;
            }
            for (k, q) in p.plants.iter().enumerate() {
                let transform = Transform::from_translation(Vec3::from(q.position)).with_rotation(plant_rotation(q)).with_scale(Vec3::splat(q.scale));
                let visibility = if cut { Visibility::Hidden } else { Visibility::Visible };
                for (i, mesh, material) in &parts {
                    let m = tinted
                        .entry((material.id(), if far_only { q.colour } else { [0; 4] }))
                        .or_insert_with(|| {
                            let mut base = materials.get(material).cloned().unwrap_or_default();
                            // SPEC-0060 Plant colour in the draw (R-0072): a plant drawn by its near
                            // model ignores the colour word (the fixed default colour, opaque); one
                            // drawn only by its far sprite takes it as the GS vertex colour with
                            // MODULATE: each channel byte / 128 (64 grey draws at half brightness)
                            // and the alpha byte / 128 as its opacity.
                            if far_only {
                                let k = q.colour.map(|b| (b as f32 / 128.0).min(2.0));
                                base.base_color = Color::srgba(k[0].min(1.0), k[1].min(1.0), k[2].min(1.0), k[3].min(1.0));
                                base.alpha_mode = AlphaMode::Blend;
                            }
                            materials.add(base)
                        })
                        .clone();
                    let role = if far_only { Role::Far } else { Role::Near };
                    let plane_x = far_only && quad_in_x(model);
                    let mut e = match env.get(i) {
                        Some(em) => commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(em.clone()), transform, visibility, tag, PatchPart { pack, patch: pi }, lod(role, plane_x))),
                        None => commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(m), transform, visibility, tag, PatchPart { pack, patch: pi }, lod(role, plane_x))),
                    };
                    if bush {
                        e.insert(BushPart { pack, patch: pi, plant: k, cut });
                    }
                    if role == Role::Far {
                        e.insert(bevy::light::NotShadowCaster);
                    }
                }
                for (_, mesh, material, scroll) in &second {
                    let mut e = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), transform, visibility, tag, PatchPart { pack, patch: pi }, lod(Role::Near, false), bevy::light::NotShadowCaster));
                    if bush {
                        e.insert(BushPart { pack, patch: pi, plant: k, cut });
                    }
                    if let Some(s) = scroll {
                        e.insert(crate::pass1::Pass1Scroll(*s));
                    }
                }
                count += usize::from(!cut);
            }
        }
    }
    if std::env::var_os("NEOPETS_TRACE_FOLIAGE_COUNT").is_some() {
        let mut kinds: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for p in patches {
            let parts = |id: Option<u16>| id.and_then(|i| models.get(&i)).map_or(0, |m| m.parts.len());
            let n = p.plants.len();
            let kind = if !p.bushes.is_empty() { "bush" } else if !p.reeds.is_empty() { "reed" } else if p.kind.near.is_none() { "far-only sprite" } else { "static near" };
            let e = kinds.entry(kind).or_default();
            e.0 += n;
            e.1 += n * if kind == "far-only sprite" { parts(p.kind.far) } else { parts(p.kind.near) };
            if p.kind.near.is_some() && p.kind.far.is_some() {
                let f = kinds.entry("far twin (Original only)").or_default();
                f.0 += n;
                f.1 += n * parts(p.kind.far);
            }
        }
        println!("foliage {pack}: {} patches; plants and entities by kind {kinds:?}", patches.len());
    }
    count
}

/// Whether a far sprite's quad lies in the model's YZ plane (its face along X), else in XY (face
/// along Z): the far models are single upright quads (199 in XY; 203 and 283 in YZ).
fn quad_in_x(m: &neopets_data::model::ModelData) -> bool {
    (m.max[0] - m.min[0]).abs() < (m.max[2] - m.min[2]).abs()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Near,
    Far,
}

/// A plant entity's distances and role (SPEC-0060 sections 3 and 4).
#[derive(Component, Clone, Copy)]
pub struct FoliageLod {
    distances: neopets_sim::foliage::Distances,
    near: bool,
    far: bool,
    role: Role,
    plane_x: bool,
}

/// The patch a plant entity belongs to (for the zone gate).
#[derive(Component, Clone, Copy)]
pub struct PatchPart {
    pub pack: u32,
    pub patch: usize,
}

/// Each frame: a plant shows only while its patch passed the zone gate; a bush's main model
/// shows unless it is cut (state 0), its cut model only then, both at the bush's draw scale.
/// Each frame, also: a far sprite turns upright to face the camera (the camera-facing sprite of
/// SPEC-0060 Behavior 4, kept upright here), and with the Display page's original distant
/// foliage, a plant shows only while its weight for its role is above 0 and its patch lies
/// within the far distance F (the weights are not used as opacity here).
pub fn sync_bushes(
    state: Option<Res<crate::PlayState>>,
    settings: Res<crate::display::DisplaySettings>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    mut parts: Query<(&PatchPart, Option<&BushPart>, Option<&FoliageLod>, &mut Transform, &mut Visibility), Without<Camera3d>>,
) {
    let _span = crate::perf::span("sync_bushes");
    let Some(state) = state else { return };
    let eye = cameras.iter().next().map(|c| c.translation());
    let original = settings.original_foliage;
    // NEOPETS_TRACE_FOLIAGE_LOD: the shown near and far plant parts every 60 ticks (diagnostic).
    let trace = std::env::var_os("NEOPETS_TRACE_FOLIAGE_LOD").is_some() && state.play.ticks % 60 == 0;
    let (mut near_shown, mut far_shown) = (0, 0);
    for (p, b, lod, mut t, mut vis) in &mut parts {
        let mut on = state.play.patch_on(p.pack, p.patch);
        // Performance: a transform is written only when it changes (a write marks the entity
        // changed, and Bevy then propagates and prepares it again), and a far sprite turns to the
        // camera only while it is drawn.
        let mut facing: Option<Quat> = None;
        if let (Some(l), Some(e)) = (lod, eye) {
            let to = e - t.translation;
            if l.role == Role::Far {
                let yaw = to.x.atan2(to.z);
                facing = Some(Quat::from_rotation_y(if l.plane_x { yaw - std::f32::consts::FRAC_PI_2 } else { yaw }));
            }
            let centre = state.play.foliage.get(&p.pack).and_then(|v| v.get(p.patch)).map(|q| Vec3::from(q.centre));
            if original {
                let gate = centre.is_some_and(|c| c.distance_squared(e) < l.distances.far * l.distances.far);
                let (a, w) = l.distances.weights(to.length(), l.near, l.far);
                on &= gate && if l.role == Role::Near { a > 0.0 } else { w > 0.0 };
            } else if l.role == Role::Far && l.near {
                // Full detail: a family with a near model draws only its near model.
                on = false;
            }
        }
        let shown = match b {
            None => on,
            Some(b) => {
                let Some(patch) = state.play.foliage.get(&b.pack).and_then(|p| p.get(b.patch)) else { continue };
                // A reed (SPEC-0060 Behavior 9): drawn along its up axis, its cut piece at the
                // fall's offset, hidden once gone.
                if let (Some(r), Some(q)) = (patch.reeds.get(b.plant), patch.plants.get(b.plant)) {
                    // A far sprite never bends or follows the fall: it stays at the base point,
                    // turned to the camera, until the reed is gone (Reed angles).
                    if lod.is_some_and(|l| l.role == Role::Far) {
                        let want = if on && r.state != 2 { Visibility::Visible } else { Visibility::Hidden };
                        if let (Visibility::Visible, Some(f)) = (want, facing) {
                            if t.rotation != f {
                                t.rotation = f;
                            }
                        }
                        if *vis != want {
                            *vis = want;
                        }
                        continue;
                    }
                    let at = Vec3::from(q.position) + Vec3::from(r.offset);
                    // Its frame rows: model x to right, y to up, z to forward (Reed angles).
                    let rot = Quat::from_mat3(&Mat3::from_cols(Vec3::from(r.right), Vec3::from(r.up), Vec3::from(r.forward())));
                    if t.translation != at {
                        t.translation = at;
                    }
                    if t.rotation != rot {
                        t.rotation = rot;
                    }
                    let want = if on && r.state != 2 { Visibility::Visible } else { Visibility::Hidden };
                    if *vis != want {
                        *vis = want;
                    }
                    continue;
                }
                let (Some(bush), Some(q)) = (patch.bushes.get(b.plant), patch.plants.get(b.plant)) else { continue };
                let scale = Vec3::splat(bush.scale().max(0.0));
                // The bush is drawn along its up axis (the hero bend and spring-back).
                let rot = Quat::from_rotation_arc(Vec3::Y, Vec3::from(bush.up)) * Quat::from_rotation_y(q.yaw);
                if t.scale != scale {
                    t.scale = scale;
                }
                if t.rotation != rot {
                    t.rotation = rot;
                }
                on && (bush.state == 0) == b.cut
            }
        };
        let want = if shown { Visibility::Visible } else { Visibility::Hidden };
        if let (true, Some(f)) = (shown, facing) {
            if t.rotation != f {
                t.rotation = f;
            }
        }
        if trace && shown {
            match lod.map(|l| l.role) {
                Some(Role::Far) => far_shown += 1,
                _ => near_shown += 1,
            }
        }
        if *vis != want {
            *vis = want;
        }
    }
    if trace {
        println!("foliage on tick {}: {near_shown} near parts, {far_shown} far parts shown (original {original})", state.play.ticks);
    }
}
