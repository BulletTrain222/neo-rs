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

/// A grass plant's sway (SPEC-0060 section 5): its number in build order, the patch's plant
/// count and its scale at rest (the top extent H is the scale's height on the sprite quad).
#[derive(Component, Clone, Copy)]
pub struct Sway {
    plant: usize,
    count: usize,
    base: Vec3,
}

impl Sway {
    /// SPEC-0060 section 5, Sway (High): g = i / 12, j = i mod 12, G = count / 12 + 1; the angle
    /// a = 2 pi (t mod 12) / 12 + j pi / 6 + g 2 pi / G and the top extent H (1 + 0.3 sin a).
    /// One full swing takes 12 s; the bottom edge and the width do not change.
    pub fn top_factor(plant: usize, count: usize, t: f32) -> f32 {
        use std::f32::consts::PI;
        let (g, j, groups) = (plant / 12, plant % 12, count / 12 + 1);
        let a = 2.0 * PI * t.rem_euclid(12.0) / 12.0 + j as f32 * PI / 6.0 + g as f32 * 2.0 * PI / groups as f32;
        1.0 + 0.3 * a.sin()
    }
}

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

/// Where a plant's model is drawn: once at the plant, a flower's eight times round it (section 10, S flowers; their
/// swivel as the hero passes isn't built).
fn copies(q: &neopets_sim::foliage::Placed, family: neopets_sim::foliage::Family) -> Vec<Transform> {
    let whole = Transform::from_translation(Vec3::from(q.position)).with_rotation(plant_rotation(q)).with_scale(Vec3::splat(q.scale));
    if family != neopets_sim::foliage::Family::Flowers {
        return vec![whole];
    }
    (0..8)
        .map(|n| {
            let (yaw, up) = neopets_sim::foliage::flower_copy(n);
            Transform { translation: whole.translation + Vec3::Y * up, rotation: whole.rotation * Quat::from_rotation_y(yaw), scale: whole.scale }
        })
        .collect()
}

/// A bush patch's piece model: each part's mesh and material.
#[derive(Component)]
pub struct PieceParts {
    pack: u32,
    patch: usize,
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
}

/// One part of a flying piece, by its place in the pieces' list.
#[derive(Component)]
pub struct PiecePart(usize);

/// The cut bushes' flying pieces (SPEC-0060 section 6, Debris pieces), at the model's own size. A piece's parts follow its
/// place in the list, and are made again when the list has got longer or shorter.
pub fn sync_pieces(mut commands: Commands, state: Option<Res<crate::PlayState>>, sources: Query<&PieceParts>, mut drawn: Query<(Entity, &PiecePart, &mut Transform)>, mut was: Local<Vec<(u32, usize)>>) {
    let Some(state) = state else { return };
    let pieces = &state.play.bush_pieces;
    if pieces.is_empty() && was.is_empty() {
        return;
    }
    let place = |p: &neopets_sim::foliage::Piece| {
        let [r, u, f] = p.rows.map(|v| Vec3::from(v).normalize_or_zero());
        Transform::from_translation(p.at.into()).with_rotation(Quat::from_mat3(&Mat3::from_cols(r, u, f)))
    };
    let now: Vec<(u32, usize)> = pieces.iter().map(|p| (p.pack, p.patch)).collect();
    if *was != now {
        for (e, ..) in &drawn {
            commands.entity(e).despawn();
        }
        for (i, p) in pieces.iter().enumerate() {
            for (mesh, material) in sources.iter().filter(|s| (s.pack, s.patch) == (p.pack, p.patch)).flat_map(|s| &s.parts) {
                commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), place(p), PiecePart(i)));
            }
        }
        *was = now;
        return;
    }
    for (_, k, mut t) in &mut drawn {
        if let Some(p) = pieces.get(k.0) {
            *t = place(p);
        }
    }
}

/// The foliage models read so far, by (source world, registry id): a world's plants painted again (part 36) don't
/// read the disc again. None for a model the world doesn't register.
#[derive(Default)]
pub struct ModelCache(HashMap<(u32, u16), Option<neopets_data::model::ModelData>>);

pub fn models(disc: &mut Disc, index: &ArchiveIndex, play: &Play, pack: u32, cache: &mut ModelCache) -> Result<HashMap<(u32, u16), neopets_data::model::ModelData>, String> {
    let Some(patches) = play.foliage.get(&pack) else { return Ok(HashMap::new()) };
    // Each patch's models come from its own source (the racetrack's wood: the Farm Road, 934; the reed field: 909; the
    // user's plants: the world each piece names), else from the world it stands in.
    let mut ids: Vec<(u32, u16)> = Vec::new();
    // The bushes' main models: only their first group is the bush (section 3).
    let mut standing = std::collections::HashSet::new();
    for p in patches {
        let src = p.source.unwrap_or(pack);
        ids.push((src, p.model));
        if !p.bushes.is_empty() {
            ids.extend(neopets_sim::foliage::cut_model(p.model).map(|c| (src, c)));
            ids.extend(neopets_sim::foliage::piece_model(p.model).map(|c| (src, c)));
            standing.insert((src, p.model));
        }
        // The far sprite models (SPEC-0060 Behavior 4 far batch).
        ids.extend(p.kind.far.map(|f| (src, f)));
    }
    ids.sort_unstable();
    ids.dedup();
    if cache.0.len() > 256 {
        cache.0.clear();
    }
    let mut out = HashMap::new();
    let mut read: Option<(u32, Vec<u8>, Vec<neopets_data::resource::Chunk>)> = None;
    let mut shared: Option<(Vec<u8>, Vec<neopets_data::resource::Chunk>)> = None;
    for (src, id) in ids {
        if let Some(known) = cache.0.get(&(src, id)) {
            if let Some(m) = known {
                out.insert((src, id), m.clone());
            }
            continue;
        }
        if read.as_ref().is_none_or(|r| r.0 != src) {
            let bytes = index.read(disc, src)?;
            let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
            read = Some((src, bytes, chain.chunks));
        }
        let Some((_, bytes, chunks)) = read.as_ref() else { continue };
        let model = if (283..=320).contains(&id) {
            if shared.is_none() {
                let b = index.read(disc, neopets_data::effect::RESOURCE)?;
                let c = neopets_data::resource::walk_chunks(&b, None)?.chunks;
                shared = Some((b, c));
            }
            let (b, c) = shared.as_ref().unwrap();
            neopets_data::model::build_roles(b, c, None, Some(&[id - 283]))?
        } else if standing.contains(&(src, id)) {
            neopets_data::model::build_standing(bytes, chunks, &[id])?
        } else {
            neopets_data::model::build_roles(bytes, chunks, None, Some(&[id]))?
        };
        if crate::envs::var_os("NEOPETS_TRACE_FOLIAGE_MODELS").is_some() {
            println!("foliage model {id} of {src}: {} parts, bounds {:?} to {:?}, first part {} vertices", model.parts.len(), model.min, model.max, model.parts.first().map_or(0, |p| p.positions.len()));
        }
        let model = (!model.parts.is_empty()).then_some(model);
        if let Some(m) = &model {
            out.insert((src, id), m.clone());
        }
        cache.0.insert((src, id), model);
    }
    Ok(out)
}

/// Whether static plants are merged per patch (NEOPETS_FOLIAGE_NOMERGE: one entity per plant and
/// part, as before; diagnostic).
pub fn merge_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::envs::var_os("NEOPETS_FOLIAGE_NOMERGE").is_none())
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
    models: &HashMap<(u32, u16), neopets_data::model::ModelData>,
    tag: C,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pass1_materials: &mut Assets<crate::pass1::Pass1Material>,
    images: &mut Assets<Image>,
    merge: bool,
) -> usize {
    let Some(patches) = play.foliage.get(&pack) else { return 0 };
    let mut assets: HashMap<(u32, u16), Vec<(usize, Handle<Mesh>, Handle<StandardMaterial>)>> = HashMap::new();
    // SPEC-0003 How a pass is drawn: a near model's second-pass layer (shared per model and
    // drawn as a child-free twin of each plant's part, with the plant's components so the bush
    // and distance steps move and hide it too), and its environment-mapped pass-0 parts drawn by
    // the pass-1 shader. Far sprites keep one pass.
    type Second = (Vec<(usize, Handle<Mesh>, Handle<crate::pass1::Pass1Material>, Option<[f32; 2]>)>, HashMap<usize, Handle<crate::pass1::Pass1Material>>);
    let mut seconds: HashMap<(u32, u16), Second> = HashMap::new();
    let no_pass1 = crate::envs::var_os("NEOPETS_NO_PASS1").is_some();
    let mut tinted: HashMap<(AssetId<StandardMaterial>, [u8; 4]), Handle<StandardMaterial>> = HashMap::new();
    let mut count = 0;
    for (pi, p) in patches.iter().enumerate() {
        // NEOPETS_HIDE_MODEL=id: patches of that near model are not built (diagnostic).
        if crate::envs::var("NEOPETS_HIDE_MODEL").ok().and_then(|v| v.parse::<u16>().ok()) == Some(p.model) {
            continue;
        }
        let bush = !p.bushes.is_empty() || !p.reeds.is_empty();
        let src = p.source.unwrap_or(pack);
        let mut drawn: Vec<(u16, bool)> = vec![(p.model, false)];
        if let Some(c) = neopets_sim::foliage::cut_model(p.model).filter(|_| !p.bushes.is_empty()) {
            drawn.push((c, true));
        }
        // The pieces a cut throws (`sync_pieces`): their model's parts, kept with the patch.
        if let Some(id) = neopets_sim::foliage::piece_model(p.model).filter(|_| !p.bushes.is_empty()) {
            if let Some(model) = models.get(&(src, id)) {
                let parts = assets.entry((src, id)).or_insert_with(|| crate::part_assets(model, meshes, materials, images)).clone();
                commands.spawn((tag, PieceParts { pack, patch: pi, parts: parts.into_iter().map(|(_, m, k)| (m, k)).collect() }));
            }
        }
        // A family with no near model draws its far sprite (grass).
        let far_only = p.kind.near.is_none();
        // SPEC-0060 section 3: the patch distances, from its overrides or the near model's
        // distance-cull node.
        let lod_of = |id: Option<u16>| id.and_then(|i| models.get(&(src, i))).and_then(|m| m.lod);
        let distances = neopets_sim::foliage::Distances::of(p.overrides, lod_of(p.kind.near), p.kind.far.is_some());
        if crate::envs::var_os("NEOPETS_TRACE_FOLIAGE_MODELS").is_some() {
            println!("foliage patch {pi}: models {:?}/{:?}, overrides {:?}, near lod {:?}, distances {:?}", p.kind.near, p.kind.far, p.overrides, lod_of(p.kind.near), distances);
            let colours: std::collections::BTreeSet<[u8; 4]> = p.plants.iter().map(|q| q.colour).collect();
            let scales = p.plants.iter().fold((f32::MAX, f32::MIN), |(l, h), q| (l.min(q.scale), h.max(q.scale)));
            let tex = p.kind.far.and_then(|f| models.get(&(src, f))).map(|m| {
                let t: Vec<_> = m.textures.iter().map(|t| (t.image.width, t.image.height, t.image.rgba.chunks(4).fold((255u8, 0u8), |(l, h), c| (l.min(c[3]), h.max(c[3]))))).collect();
                (m.min, m.max, t, m.parts.iter().map(|q| (q.alpha, q.program, q.positions.len(), q.colors.clone())).collect::<Vec<_>>())
            });
            println!("  {} plants, colours {colours:?}, scales {scales:.2?}, far model box, textures (w, h, alpha range), parts (ALPHA, program, vertices) {tex:?}", p.plants.len());
        }
        let lod = |role: Role, plane_x: bool| FoliageLod { distances, near: p.kind.near.is_some(), far: p.kind.far.is_some(), role, plane_x };
        // A family with both models also has its far sprites, shown only by the original's
        // distance rule (the Display page's "Distant foliage").
        if let (Some(_), Some(f), false) = (p.kind.near, p.kind.far, merge) {
            if let Some(model) = models.get(&(src, f)) {
                let plane_x = quad_in_x(model);
                let parts = assets.entry((src, f)).or_insert_with(|| crate::part_assets(model, meshes, materials, images)).clone();
                for q in &p.plants {
                    let transform = Transform::from_translation(Vec3::from(q.position)).with_scale(Vec3::splat(q.scale));
                    for (i, mesh, material) in &parts {
                        let m = tinted
                            .entry((material.id(), q.colour))
                            .or_insert_with(|| {
                                let mut base = materials.get(material).cloned().unwrap_or_default();
                                let k = q.colour.map(|b| (b as f32 / 128.0).min(2.0));
                                let f = gamma_blend_factor(model, *i, q.colour);
                                base.base_color = Color::srgba(k[0].min(1.0), k[1].min(1.0), k[2].min(1.0), (k[3].min(1.0) * f).min(1.0));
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
            let Some(model) = models.get(&(src, id)) else { continue };
            let parts = assets.entry((src, id)).or_insert_with(|| crate::part_assets(model, meshes, materials, images)).clone();
            let (second, env) = if far_only {
                Default::default()
            } else {
                seconds
                    .entry((src, id))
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
                        if crate::envs::var_os("NEOPETS_TRACE_PASS1").is_some() && (!second.is_empty() || !env.is_empty()) {
                            println!("foliage model {id}: {} pass-1 parts, {} environment-mapped parts", second.len(), env.len());
                        }
                        (second, env)
                    })
                    .clone()
            };
            // A patch of plants that never move: one entity per model part for all its plants.
            if merge && !bush && !far_only {
                let transforms: Vec<Transform> = p.plants.iter().flat_map(|q| copies(q, p.kind.family)).collect();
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
            // (A far-only sprite is as wide as its model's box, SPEC-0060 Behavior 4 Far sprite size: the grass quad 9
            // units. Reports 248 and 249, the fog too thick, are met by `gamma_blend_factor`.)
            for (k, q, copy) in p.plants.iter().enumerate().flat_map(|(k, q)| copies(q, p.kind.family).into_iter().map(move |t| (k, q, t))) {
                let transform = copy;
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
                            // and the alpha byte / 128 as its opacity, weighted for the GS's
                            // gamma-space blend (`gamma_blend_factor`).
                            if far_only {
                                let k = q.colour.map(|b| (b as f32 / 128.0).min(2.0));
                                let f = gamma_blend_factor(model, *i, q.colour);
                                if crate::envs::var_os("NEOPETS_TRACE_FOLIAGE_MODELS").is_some() {
                                    println!("  far sprite colour {:?}: opacity factor {f:.3}", q.colour);
                                }
                                base.base_color = Color::srgba(k[0].min(1.0), k[1].min(1.0), k[2].min(1.0), (k[3].min(1.0) * f).min(1.0));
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
                    // Grass (a far-only sprite, not a bush or reed) sways (SPEC-0060 section 5).
                    if far_only && !bush {
                        e.insert(Sway { plant: k, count: p.plants.len(), base: transform.scale });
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
    if crate::envs::var_os("NEOPETS_TRACE_FOLIAGE_COUNT").is_some() {
        let mut kinds: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for p in patches {
            let parts = |id: Option<u16>| id.and_then(|i| models.get(&(p.source.unwrap_or(pack), i))).map_or(0, |m| m.parts.len());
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
    mut parts: Query<(&PatchPart, Option<&BushPart>, Option<&FoliageLod>, Option<&Sway>, &mut Transform, &mut Visibility), Without<Camera3d>>,
) {
    let _span = crate::perf::span("sync_bushes");
    let Some(state) = state else { return };
    let eye = cameras.iter().next().map(|c| c.translation());
    let original = settings.original_foliage;
    // NEOPETS_TRACE_FOLIAGE_LOD: the shown near and far plant parts every 60 ticks (diagnostic).
    let trace = crate::envs::var_os("NEOPETS_TRACE_FOLIAGE_LOD").is_some() && state.play.ticks % 60 == 0;
    let (mut near_shown, mut far_shown) = (0, 0);
    // SPEC-0060 section 5: the patch time t gains 1/60 on each logic step; here the play ticks
    // (the original's t starts at 0 with each patch's build and runs only while its logic runs,
    // so the phase can differ; the swing itself is the same). NEOPETS_NO_SWAY: none (diagnostic).
    let sway_t = (state.play.ticks % 720) as f32 / 60.0;
    let no_sway = crate::envs::var_os("NEOPETS_NO_SWAY").is_some();
    // Performance (2026-12-13): the parts come world by world, so the world's patch list is looked
    // up once per run of parts instead of up to three times for each part (std's hash map costs
    // about 20 ns a look-up, and a world has some 1,700 plant parts).
    let mut memo = PatchMemo { map: &state.play.foliage, last: None };
    for (p, b, lod, sway, mut t, mut vis) in &mut parts {
        let mine = memo.get(p.pack);
        // Whether the patch passed its zone gate this pass (none listed: on).
        let mut on = mine.and_then(|v| v.get(p.patch)).is_none_or(|q| q.on);
        // Performance: a transform is written only when it changes (a write marks the entity
        // changed, and Bevy then propagates and prepares it again), and a far sprite turns to the
        // camera only while it is drawn.
        let mut facing: Option<Quat> = None;
        if let (Some(l), Some(e)) = (lod, eye) {
            let to = e - t.translation;
            if original {
                let centre = mine.and_then(|v| v.get(p.patch)).map(|q| Vec3::from(q.centre));
                let gate = centre.is_some_and(|c| c.distance_squared(e) < l.distances.far * l.distances.far);
                let (a, w) = l.distances.weights(to.length(), l.near, l.far);
                on &= gate && if l.role == Role::Near { a > 0.0 } else { w > 0.0 };
            } else if l.role == Role::Far && l.near {
                // Full detail: a family with a near model draws only its near model.
                on = false;
            }
            // The facing is used only by a part that is on (hidden parts keep their last turn).
            if l.role == Role::Far && on {
                let yaw = to.x.atan2(to.z);
                facing = Some(Quat::from_rotation_y(if l.plane_x { yaw - std::f32::consts::FRAC_PI_2 } else { yaw }));
            }
        }
        let shown = match b {
            None => on,
            Some(b) => {
                let Some(patch) = memo.get(b.pack).and_then(|p| p.get(b.patch)) else { continue };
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
        // The sway changes only the height (the sprite quad stands on y 0, so the scale's height
        // moves the top edge alone), every step and whatever the distance; written while drawn.
        if let (true, Some(s), false) = (shown, sway, no_sway) {
            let scale = Vec3::new(s.base.x, s.base.y * Sway::top_factor(s.plant, s.count, sway_t), s.base.z);
            if t.scale != scale {
                t.scale = scale;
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

/// One world's patch list remembered between look-ups (`sync_bushes`).
struct PatchMemo<'a, T> {
    map: &'a HashMap<u32, Vec<T>>,
    last: Option<(u32, Option<&'a Vec<T>>)>,
}

impl<'a, T> PatchMemo<'a, T> {
    fn get(&mut self, pack: u32) -> Option<&'a Vec<T>> {
        if let Some((k, v)) = self.last {
            if k == pack {
                return v;
            }
        }
        let v = self.map.get(&pack);
        self.last = Some((pack, v));
        v
    }
}

/// The floor a far sprite's blend is matched over, as a display byte / 255 (this build's choice):
/// 51, the low end of the mid-tones. NEOPETS_SPRITE_FLOOR=byte sets another and "linear" draws
/// the GS weight unchanged in linear light (diagnostics).
pub(crate) fn sprite_floor() -> Option<f32> {
    match crate::envs::var("NEOPETS_SPRITE_FLOOR").ok().as_deref().map(str::trim) {
        Some("linear") => None,
        Some(v) => Some(v.parse::<f32>().map_or(0.2, |b| (b / 255.0).clamp(0.0, 1.0))),
        None => Some(0.2),
    }
}

/// The factor on a far sprite's opacity that gives, in Bevy's linear-light blend, the GS's result.
/// SPEC-0060 Behavior 4 (Sprite material state): the ordinary blend Cs x As + Cd x (1 - As), with
/// As the texel alpha x A / 128. The GS applies it to the frame's display bytes, in gamma space;
/// over a dark floor the same weight in linear light lifts it several times as much (user reports
/// 248 and 249, 1244's "fog clouds everywhere": a floor byte of 20 went to 63, where the GS's blend
/// of the same sprites gives about 30). This build's choice: the weight exact over the floor of
/// `sprite_floor` for the sprite's alpha-weighted mean colour at its peak opacity. Over a darker
/// floor the sprite still lifts a little more than on the GS, over a brighter one a little less.
pub(crate) fn gamma_blend_factor(m: &neopets_data::model::ModelData, part: usize, colour: [u8; 4]) -> f32 {
    let Some(floor) = sprite_floor() else { return 1.0 };
    let Some(img) = m.parts.get(part).and_then(|p| p.texture).and_then(|t| m.textures.get(t)).map(|t| &t.image) else { return 1.0 };
    let (mut w, mut c, mut top) = (0.0f32, 0.0f32, 0.0f32);
    for px in img.rgba.chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        w += a;
        c += a * (px[0] as f32 + px[1] as f32 + px[2] as f32) / (3.0 * 255.0);
        top = top.max(a);
    }
    if w <= 0.0 {
        return 1.0;
    }
    let k = colour.map(|b| (b as f32 / 128.0).min(1.0));
    let c = (c / w * (k[0] + k[1] + k[2]) / 3.0).clamp(0.0, 1.0);
    linear_weight(c, (top * k[3]).clamp(0.0, 1.0), floor)
}

/// For a colour c drawn at opacity a over a floor d (display values 0 to 1), the factor f such that
/// the linear-light blend at f x a gives the gamma-space blend's result: the sRGB curve of
/// d + (c - d) x a, in linear light, over d. 1 when there is no difference to match.
fn linear_weight(c: f32, a: f32, d: f32) -> f32 {
    let lin = |x: f32| if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
    let (lc, ld) = (lin(c), lin(d));
    if a <= 1e-4 || (lc - ld).abs() < 1e-4 {
        return 1.0;
    }
    ((lin(d + (c - d) * a) - ld) / (lc - ld) / a).clamp(0.0, 1.0 / a)
}

#[cfg(test)]
mod tests {
    use super::linear_weight;

    #[test]
    fn grass_sway_matches_the_test_vector() {
        // SPEC-0060 section 5: H = 1.5, 5 plants (G = 1), t = 0: plant 0 has top 1.5, plant 3
        // (a = 90 degrees) 1.95; at t = 3 s plant 0 has 1.95.
        let top = |i: usize, t: f32| 1.5 * super::Sway::top_factor(i, 5, t);
        assert!((top(0, 0.0) - 1.5).abs() < 1e-5);
        assert!((top(3, 0.0) - 1.95).abs() < 1e-5);
        assert!((top(0, 3.0) - 1.95).abs() < 1e-5);
        // A full swing is 12 s.
        assert!((top(2, 13.0) - top(2, 1.0)).abs() < 1e-5);
    }

    #[test]
    fn a_faint_white_sprite_over_a_dark_floor_takes_about_a_quarter_of_its_weight() {
        // White at the grass's peak opacity 0.0265 over a floor of 0.2: the gamma-space blend
        // gives 0.2212, linear 0.0401 over the floor's 0.0331, which is 0.27 x the weight.
        let f = linear_weight(1.0, 0.0265, 0.2);
        assert!((f - 0.273).abs() < 0.005, "{f}");
        // An opaque sprite keeps its weight, and a darker floor takes less of it.
        assert!((linear_weight(1.0, 1.0, 0.2) - 1.0).abs() < 1e-4);
        assert!(linear_weight(1.0, 0.0265, 0.08) < f);
        // A dark sprite over a brighter floor darkens more in gamma space than in linear light.
        assert!(linear_weight(0.0, 0.1, 0.5) > 1.0);
    }
}
