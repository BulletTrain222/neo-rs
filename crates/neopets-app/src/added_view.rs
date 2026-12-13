//! The level editor's added models (docs/LEVEL-EDITOR.md, part 3; this build's own feature, not the original's): a
//! placed object of any world, drawn where the user put it (its look only: no motion, floors or walls). Each is read
//! from the player's disc the first time it is wanted and kept for the run; nothing is stored.

use bevy::prelude::*;
use neopets_data::model::ModelData;
use neopets_sim::level_edit::{SceneryKey, Thing};
use std::collections::HashMap;
use std::sync::Arc;

/// An added model's root entity: the world it is in and the added thing's id.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct AddedRoot(pub u32, pub u32);

/// A placed object read for drawing elsewhere: its model, the box of its points in its own frame, its size on the
/// disc (its rest matrix's scale: a new copy starts at it), and what kind of kit piece it is at that size, if any (part
/// 56, `level_add::model_kit`: a kit piece snaps to the others).
pub struct Source {
    pub model: Arc<ModelData>,
    pub lo: Vec3,
    pub hi: Vec3,
    pub size: [f32; 3],
    pub kit: Option<neopets_sim::kit::KitKind>,
}

/// The placed objects read so far by (pack, object); None for one with nothing to draw. Likewise the copies of disc
/// worlds' scenery (`Thing::Scenery` and `Thing::SceneryNear`), by what they show, and the scenes they were cut from.
#[derive(Resource, Default)]
pub struct AddedModels {
    sources: HashMap<(u32, u32), Option<Arc<Source>>>,
    /// Those read with a display mask (a level's prize wheel's lit cells, part 39), by (pack, object, mask).
    masked: HashMap<(u32, u32, u32), Option<Arc<Source>>>,
    scenery: HashMap<Look, Option<Arc<Source>>>,
    scenes: HashMap<u32, Option<Arc<crate::level_editor::SceneModel>>>,
}

impl AddedModels {
    /// How many have been read with something to draw.
    pub fn len(&self) -> usize {
        self.sources.values().filter(|s| s.is_some()).count()
    }

    /// The boxes of those with a model, in their own frames.
    pub fn boxes(&self) -> impl Iterator<Item = ((u32, u32), (Vec3, Vec3))> + '_ {
        self.sources.iter().filter_map(|(k, s)| s.as_ref().map(|s| (*k, (s.lo, s.hi))))
    }

    /// The object, read from the disc if it hasn't been.
    pub fn load(&mut self, archive: &mut crate::Archive, pack: u32, object: u32) -> Option<Arc<Source>> {
        self.sources.entry((pack, object)).or_insert_with(|| read_source(archive, pack, object, 0).map(Arc::new)).clone()
    }

    /// The object with display mask `mask` (its tree's layers with those bits hidden, as the worlds' objects are drawn
    /// with their display word), read from the disc if it hasn't been.
    pub fn load_masked(&mut self, archive: &mut crate::Archive, pack: u32, object: u32, mask: u32) -> Option<Arc<Source>> {
        if mask == 0 {
            return self.load(archive, pack, object);
        }
        self.masked.entry((pack, object, mask)).or_insert_with(|| read_source(archive, pack, object, mask).map(Arc::new)).clone()
    }

    /// How many scenery copies have been read with something to draw.
    pub fn scenery_len(&self) -> usize {
        self.scenery.values().filter(|s| s.is_some()).count()
    }

    /// The boxes of the scenery copies read, in their own frames (the bottom middle at the origin).
    pub fn scenery_boxes(&self) -> impl Iterator<Item = (Look, (Vec3, Vec3))> + '_ {
        self.scenery.iter().filter_map(|(k, s)| s.as_ref().map(|s| (*k, (s.lo, s.hi))))
    }

    /// The kit pieces among the models and scenery copies read (part 56), by what they show, with their kinds.
    pub fn kits(&self) -> impl Iterator<Item = (Look, neopets_sim::kit::KitKind)> + '_ {
        let models = self.sources.iter().filter_map(|(&(p, o), s)| Some((Look::Model(p, o), s.as_ref()?.kit?)));
        models.chain(self.scenery.iter().filter_map(|(k, s)| Some((*k, s.as_ref()?.kit?))))
    }

    /// A copy of a disc world's scenery (`Look::Scenery` or `Look::Near`), cut from its scene (read from the disc
    /// once a world). None for a model.
    pub fn load_scenery(&mut self, archive: &mut crate::Archive, look: Look) -> Option<Arc<Source>> {
        if let Some(s) = self.scenery.get(&look) {
            return s.clone();
        }
        let pack = match look {
            Look::Model(..) => return None,
            Look::Scenery(pack, _) | Look::Near(pack, _) => pack,
        };
        let scene = self.scenes.entry(pack).or_insert_with(|| read_scene(archive, pack).map(Arc::new)).clone();
        let source = scene.and_then(|scene| match look {
            Look::Scenery(_, key) => scenery_source(&scene, &[key], None),
            Look::Near(_, bits) => {
                let [x, z, r, w, d, yaw] = bits.map(f32::from_bits);
                let walls = (w > 0.0).then_some([w, d, yaw]);
                let chosen = near_cut(&scene, x, z, r, walls);
                let clip = near_clip(&scene, &chosen, x, z, walls);
                scenery_cut(&scene, &chosen, Some([x, z]), clip.as_ref())
            }
            Look::Model(..) => None,
        })
        .map(Arc::new);
        if source.is_none() {
            warn!("level editor: world {pack} has no scenery to draw for {look:?}");
        }
        self.scenery.insert(look, source.clone());
        source
    }
}

/// World `pack`'s scene as the disc builds it (with the streamed scene's layers, 0).
pub fn read_scene(archive: &mut crate::Archive, pack: u32) -> Option<crate::level_editor::SceneModel> {
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let m = crate::archive_view::world_scene(&mut archive.disc, &archive.index, pack, &bytes, &chain.chunks, false, 0).ok()??;
    Some(crate::level_editor::SceneModel::new(m))
}

/// Pieces of a scene as a model of their own: their triangles moved so that `at` (x, z), or else the middle of their
/// box, at the bottom of their box is at the origin, with only the textures they use (renumbered). None when no
/// piece is found.
pub(crate) fn scenery_source(scene: &crate::level_editor::SceneModel, keys: &[SceneryKey], at: Option<[f32; 2]>) -> Option<Source> {
    let (pieces, by_key) = scene.pieces();
    let chosen: Vec<(usize, Vec<u32>)> = keys.iter().filter_map(|k| by_key.get(k).map(|&i| (i, pieces[i].tris.clone()))).collect();
    scenery_cut(scene, &chosen, at, None)
}

/// How upright a triangle has to be (the share of its normal that points up, at the most) to count as a wall.
const WALL_UPRIGHT: f32 = 0.5;

/// The scenery near a point, as a copy takes it: each piece standing within reach `r` of `x z` and no wider than the
/// reach across, whole; and with `walls` (the footprint of the building copied: width, depth and turn in degrees,
/// round `x z`), of each bigger piece that reaches in (a street's walls joined from house to house in one run of
/// triangles, or walls joined to the ground), its upright triangles standing on the footprint. Without the second, a
/// copied house of Meridell Village had its roof, door and stairs but not its walls (the user's report, 2026-12-12).
/// With the footprint, a whole piece is taken only standing on it or within `WHOLE_PAST` of it (its stairs, porch and
/// signs), so the window frames and braces of the houses beside it in the reach don't float round the copy.
pub(crate) fn near_cut(scene: &crate::level_editor::SceneModel, x: f32, z: f32, r: f32, walls: Option<[f32; 3]>) -> Vec<(usize, Vec<u32>)> {
    let (pieces, _) = scene.pieces();
    let foot = walls.map(|[w, d, yaw]| neopets_sim::level_layout::Rect { at: [x, z], half: [0.5 * w, 0.5 * d], yaw });
    let mut out = Vec::new();
    for (i, q) in pieces.iter().enumerate() {
        let at = q.pivot();
        if (at.x - x).hypot(at.z - z) <= r && (q.hi.x - q.lo.x).max(q.hi.z - q.lo.z) <= 2.0 * r {
            if foot.map_or(true, |f| f.distance(at.x, at.z) <= WHOLE_PAST) {
                out.push((i, q.tris.clone()));
            }
            continue;
        }
        let Some(foot) = foot else { continue };
        if (x.clamp(q.lo.x, q.hi.x) - x).hypot(z.clamp(q.lo.z, q.hi.z) - z) > r {
            continue;
        }
        let Some(part) = scene.model.parts.get(q.part) else { continue };
        let upright: Vec<u32> = q.tris.iter().copied().filter(|&t| upright_on(part, t, &foot)).collect();
        if !upright.is_empty() {
            out.push((i, upright));
        }
    }
    out
}

/// How far past a footprint's edge a wall's middle may stand and still be the building's (its thickness, and eaves).
const WALL_PAST: f32 = 0.75;
/// How far past a footprint's edge a whole piece's middle may stand and still be the building's.
const WHOLE_PAST: f32 = 2.0;

/// Whether triangle `t` of `part` stands upright (a wall's) with its middle on footprint `foot` (or just past it).
fn upright_on(part: &neopets_data::model::MeshPart, t: u32, foot: &neopets_sim::level_layout::Rect) -> bool {
    let corner = |k: usize| part.indices.get(t as usize * 3 + k).and_then(|&v| part.positions.get(v as usize)).map(|&p| Vec3::from(p));
    let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else { return false };
    let mid = (a + b + c) / 3.0;
    let n = (b - a).cross(c - a);
    foot.distance(mid.x, mid.z) <= WALL_PAST && n.length() > 1e-6 && n.y.abs() <= WALL_UPRIGHT * n.length()
}

/// The box a building's copy is cut to: its footprint (width, depth and turn round `x z`), its foot and its top (the
/// lowest and highest of the pieces of its own it takes whole; None without walls or pieces of its own).
pub(crate) fn near_clip(scene: &crate::level_editor::SceneModel, chosen: &[(usize, Vec<u32>)], x: f32, z: f32, walls: Option<[f32; 3]>) -> Option<Clip> {
    let [w, d, yaw] = walls?;
    let (pieces, _) = scene.pieces();
    let own = || chosen.iter().filter(|(i, t)| t.len() == pieces[*i].tris.len()).map(|(i, _)| &pieces[*i]);
    let low = own().map(|q| q.lo.y).fold(f32::MAX, f32::min);
    let high = own().map(|q| q.hi.y).fold(f32::MIN, f32::max);
    (low < f32::MAX).then(|| Clip { foot: neopets_sim::level_layout::Rect { at: [x, z], half: [0.5 * w, 0.5 * d], yaw }, low, high })
}

/// A building's box: the triangles a copy takes of bigger pieces are cut to its footprint grown by `WALL_PAST`, and
/// to between `CLIP_BELOW` under its foot and as far over its top (a terrace's wall reaching down to the street under
/// it lifted the whole copy as high in the air: the user's report, 2026-12-12; a street's walls joined in long
/// triangles stood out of the copy as flat panels, and a taller neighbour's wall over its roof).
pub(crate) struct Clip {
    pub foot: neopets_sim::level_layout::Rect,
    pub low: f32,
    pub high: f32,
}

/// How far under a building's foot (and over its top) what is cut to its box may reach.
const CLIP_BELOW: f32 = 0.25;

impl Clip {
    /// How far inside each of the box's sides (and its floor and top) a point is (negative outside).
    fn inside(&self, p: [f32; 3]) -> [f32; 6] {
        let (s, c) = self.foot.yaw.to_radians().sin_cos();
        let d = [p[0] - self.foot.at[0], p[2] - self.foot.at[1]];
        let (u, v) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
        let (hx, hz) = (self.foot.half[0] + WALL_PAST, self.foot.half[1] + WALL_PAST);
        [hx - u, hx + u, hz - v, hz + v, p[1] - (self.low - CLIP_BELOW), self.high + CLIP_BELOW - p[1]]
    }

    /// A polygon (each corner its place first, then what else it carries) cut to the box: Sutherland and Hodgman's
    /// clipping, side by side, a corner made by a cut taking its edge's corners' values in between.
    fn polygon(&self, mut poly: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
        for side in 0..6 {
            if poly.len() < 3 {
                return Vec::new();
            }
            let dist: Vec<f32> = poly.iter().map(|q| self.inside([q[0], q[1], q[2]])[side]).collect();
            let mut out = Vec::with_capacity(poly.len() + 2);
            for k in 0..poly.len() {
                let (j, (a, b)) = ((k + 1) % poly.len(), (dist[k], dist[(k + 1) % poly.len()]));
                if a >= 0.0 {
                    out.push(poly[k].clone());
                }
                if (a >= 0.0) != (b >= 0.0) {
                    let t = a / (a - b);
                    out.push(poly[k].iter().zip(&poly[j]).map(|(x, y)| x + (y - x) * t).collect());
                }
            }
            poly = out;
        }
        if poly.len() < 3 { Vec::new() } else { poly }
    }
}

/// The upright triangles (walls) of a copy, by area: those of the pieces of its own it takes whole, and those it takes
/// of bigger pieces as cut to `clip` (a building's own pieces make most of its walls: round 3's measure).
pub(crate) fn wall_areas(scene: &crate::level_editor::SceneModel, chosen: &[(usize, Vec<u32>)], clip: Option<&Clip>) -> WallAreas {
    let (pieces, _) = scene.pieces();
    let (mut own, mut cut) = (0.0, 0.0);
    for (i, tris) in chosen {
        let q = &pieces[*i];
        let Some(part) = scene.model.parts.get(q.part) else { continue };
        let whole = tris.len() == q.tris.len();
        for &t in tris {
            let corner = |k: usize| part.indices.get(t as usize * 3 + k).and_then(|&v| part.positions.get(v as usize)).copied();
            let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else { continue };
            let poly = match (whole, clip) {
                (false, Some(clip)) => clip.polygon(vec![a.to_vec(), b.to_vec(), c.to_vec()]),
                _ => vec![a.to_vec(), b.to_vec(), c.to_vec()],
            };
            let at = |k: usize| Vec3::new(poly[k][0], poly[k][1], poly[k][2]);
            let mut n = Vec3::ZERO;
            for k in 1..poly.len().saturating_sub(1) {
                n += (at(k) - at(0)).cross(at(k + 1) - at(0));
            }
            if n.length() > 1e-6 && n.y.abs() <= WALL_UPRIGHT * n.length() {
                if whole { own += 0.5 * n.length() } else { cut += 0.5 * n.length() }
            }
        }
    }
    WallAreas { own, cut }
}

/// A copy's walls by area (`wall_areas`): of the pieces of its own, and what it takes of bigger pieces.
pub(crate) struct WallAreas {
    pub own: f32,
    pub cut: f32,
}

/// Some of a part's triangles cut to a building's box, as a part of their own moved by `m` (as `moved_part`).
fn clipped_part(p: &neopets_data::model::MeshPart, tris: &[u32], clip: &Clip, m: Mat4) -> neopets_data::model::MeshPart {
    let n = p.positions.len();
    let (normals, uvs, colors, raw) = (p.normals.len() == n, p.uvs.len() == n, p.colors.len() == n, p.raw_colors.len() == n);
    let (weights, bones) = (p.weights.len() == n, p.bones.len() == n);
    let pass1 = p.pass1.as_ref().is_some_and(|q| q.uvs.len() == n);
    // A corner as numbers: its place, then each thing it carries, and last the corner it came from (for its bones).
    let blob = |v: usize| -> Vec<f32> {
        let mut b = p.positions[v].to_vec();
        if normals { b.extend(p.normals[v]); }
        if uvs { b.extend(p.uvs[v]); }
        if colors { b.extend(p.colors[v]); }
        if raw { b.extend(p.raw_colors[v].map(f32::from)); }
        if pass1 { b.extend(p.pass1.as_ref().map_or([0.0; 2], |q| q.uvs[v])); }
        if weights { b.extend(p.weights[v]); }
        b.push(v as f32);
        b
    };
    let mut out = neopets_data::model::MeshPart { positions: Vec::new(), normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), raw_colors: Vec::new(), weights: Vec::new(), bones: Vec::new(), indices: Vec::new(), ..p.clone() };
    let mut p1 = Vec::new();
    let mut push = |b: &[f32], out: &mut neopets_data::model::MeshPart| {
        let mut k = 3;
        let mut take = |w: usize| { let r = &b[k..k + w]; k += w; r.to_vec() };
        out.positions.push([b[0], b[1], b[2]]);
        if normals { let v = take(3); out.normals.push((Vec3::new(v[0], v[1], v[2])).normalize_or(Vec3::Y).to_array()); }
        if uvs { let v = take(2); out.uvs.push([v[0], v[1]]); }
        if colors { let v = take(4); out.colors.push([v[0], v[1], v[2], v[3]]); }
        if raw { let v = take(4); out.raw_colors.push([0, 1, 2, 3].map(|i| v[i].round().clamp(0.0, 255.0) as u8)); }
        if pass1 { let v = take(2); p1.push([v[0], v[1]]); }
        if weights { let v = take(3); out.weights.push([v[0], v[1], v[2]]); }
        if bones { out.bones.push(p.bones[(b[b.len() - 1].round() as usize).min(n - 1)]); }
        out.indices.push(out.positions.len() as u32 - 1);
    };
    for &t in tris {
        let corner = |k: usize| p.indices.get(t as usize * 3 + k).map(|&v| v as usize).filter(|&v| v < n);
        let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else { continue };
        let poly = clip.polygon(vec![blob(a), blob(b), blob(c)]);
        for k in 1..poly.len().saturating_sub(1) {
            for q in [&poly[0], &poly[k], &poly[k + 1]] {
                push(q, &mut out);
            }
        }
    }
    if let Some(q) = out.pass1.as_mut() {
        q.uvs = if pass1 { p1 } else { Vec::new() };
    }
    let all: Vec<u32> = (0..out.indices.len() as u32 / 3).collect();
    crate::level_editor::moved_part(&out, &all, m)
}

/// A copy of the pieces `chosen` (each with the triangles of it taken), moved so `at` (or their box's middle) is its
/// place; with `clip`, what it takes of bigger pieces cut to the building's box.
fn scenery_cut(scene: &crate::level_editor::SceneModel, chosen: &[(usize, Vec<u32>)], at: Option<[f32; 2]>, clip: Option<&Clip>) -> Option<Source> {
    let (pieces, _) = scene.pieces();
    if chosen.is_empty() {
        return None;
    }
    let mut lo = Vec3::MAX;
    let mut hi = Vec3::MIN;
    for (i, tris) in chosen {
        let q = &pieces[*i];
        if tris.len() == q.tris.len() {
            lo = lo.min(q.lo);
            hi = hi.max(q.hi);
            continue;
        }
        let part = scene.model.parts.get(q.part)?;
        for &t in tris {
            let corner = |k: usize| part.indices.get(t as usize * 3 + k).and_then(|&v| part.positions.get(v as usize)).map(|p| p.to_vec());
            let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else { continue };
            let poly = match clip {
                Some(clip) => clip.polygon(vec![a, b, c]),
                None => vec![a, b, c],
            };
            for p in poly {
                lo = lo.min(Vec3::new(p[0], p[1], p[2]));
                hi = hi.max(Vec3::new(p[0], p[1], p[2]));
            }
        }
    }
    if lo.x > hi.x {
        return None;
    }
    let pivot = match at {
        Some([x, z]) => Vec3::new(x, lo.y, z),
        None => Vec3::new((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0),
    };
    let mut textures = Vec::new();
    let mut taken: HashMap<usize, usize> = HashMap::new();
    let mut take = |t: usize| -> Option<usize> {
        if let Some(&n) = taken.get(&t) {
            return Some(n);
        }
        textures.push(scene.model.textures.get(t)?.clone());
        taken.insert(t, textures.len() - 1);
        Some(textures.len() - 1)
    };
    let mut parts = Vec::new();
    for (i, tris) in chosen {
        let q = &pieces[*i];
        let source = scene.model.parts.get(q.part)?;
        let mut part = match clip.filter(|_| tris.len() != q.tris.len()) {
            Some(clip) => clipped_part(source, tris, clip, Mat4::from_translation(-pivot)),
            None => crate::level_editor::moved_part(source, tris, Mat4::from_translation(-pivot)),
        };
        if part.indices.is_empty() {
            continue;
        }
        part.texture = match part.texture {
            Some(t) => Some(take(t)?),
            None => None,
        };
        if let Some(p1) = part.pass1.as_mut() {
            p1.texture = take(p1.texture)?;
        }
        parts.push(part);
    }
    let (lo, hi) = (lo - pivot, hi - pivot);
    let model = ModelData { parts, textures, min: lo.to_array(), max: hi.to_array(), world: false, ..ModelData::default() };
    // A copy of one piece can be a kit piece (part 56); the pieces near a point (a tree and its leaves) aren't.
    let kit = if at.is_none() { crate::level_add::model_kit(&model, [1.0; 3]) } else { None };
    Some(Source { model: Arc::new(model), lo, hi, size: [1.0; 3], kit })
}

/// What an added piece shows: a placed object of a disc world, a piece of one's scenery, or the pieces near a point
/// of it (x, z and the reach, as their bits).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Look {
    Model(u32, u32),
    Scenery(u32, SceneryKey),
    Near(u32, [u32; 6]),
}

impl Look {
    /// What `thing` shows, when it is drawn as a model (not a character or an item).
    pub fn of(thing: &Thing) -> Option<Look> {
        Some(match *thing {
            Thing::Model { pack, object } => Look::Model(pack, object),
            Thing::Scenery { pack, tree, leaf, piece } => Look::Scenery(pack, SceneryKey { tree, leaf, piece }),
            Thing::SceneryNear { pack, at, radius, walls } => {
                let [w, d, yaw] = walls.unwrap_or([0.0; 3]);
                Look::Near(pack, [at[0], at[1], radius, w, d, yaw].map(f32::to_bits))
            }
            Thing::Character { .. } | Thing::Item { .. } => return None,
        })
    }
}

/// Placed object `object` of world pack `pack`, built with the display word 0 (as a world first draws its objects).
fn read_source(archive: &mut crate::Archive, pack: u32, object: u32, mask: u32) -> Option<Source> {
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let objects = neopets_data::world::objects(&bytes, &chain.chunks);
    let obj = objects.get(object as usize)?.as_ref()?;
    let model = neopets_data::model::build_tree(&bytes, &chain.chunks, obj.tree.clone()?, mask).ok()?;
    if model.parts.is_empty() {
        return None;
    }
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in model.parts.iter().flat_map(|p| p.positions.iter()) {
        lo = lo.min(Vec3::from(*p));
        hi = hi.max(Vec3::from(*p));
    }
    let size = neopets_sim::level_edit::Place::from_matrix(&obj.rest).size;
    let kit = crate::level_add::model_kit(&model, size);
    Some(Source { model: Arc::new(model), lo, hi, size, kit })
}

/// A model's parts as children of a new root entity, drawn as the worlds draw their blocks (main.rs `sync_worlds`).
pub(crate) fn spawn_model(commands: &mut Commands, root: impl Bundle, m: &ModelData, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, pass1_materials: &mut Assets<crate::pass1::Pass1Material>, images: &mut Assets<Image>) {
    let parts = crate::flip_parts(m, crate::part_assets(m, meshes, materials, images), materials);
    // A part whose vertex alpha fades is drawn as the worlds draw it (scene_merge.rs
    // `split_fading`, SPEC-0003 TEST): its triangles solid at all three corners with its own
    // material, the others blended by their vertex alpha. Cut at 0.5 instead, the soft shadow
    // layer under a copied tree's canopy (1066, colour 0.25, alpha up to 0.8) drew as a black
    // band round the trunk (the Whinny racetrack's trees).
    let parts: Vec<_> = parts
        .into_iter()
        .flat_map(|(k, mesh, material, flip)| {
            let fades = m.parts.get(k).filter(|p| {
                crate::vertex_fades(p) && p.flipbook.is_none() && p.scroll.is_none() && !p.env_map && !(p.alpha.is_some() && crate::pass1::blend_of(p.alpha).0 < 2)
            });
            let base = fades.and_then(|_| meshes.get(&mesh).cloned());
            let (Some(p), Some(base)) = (fades, base) else { return vec![(k, mesh, material, flip)] };
            let (mut solid, mut faded) = (Vec::new(), Vec::new());
            for t in p.indices.chunks_exact(3) {
                let whole = t.iter().all(|&v| p.colors.get(v as usize).is_some_and(|c| c[3] >= 120.0 / 128.0));
                (if whole { &mut solid } else { &mut faded }).extend_from_slice(t);
            }
            let mut out = Vec::new();
            for (indices, blended) in [(solid, false), (faded, true)] {
                if indices.is_empty() {
                    continue;
                }
                let mut piece = base.clone();
                piece.insert_indices(bevy::mesh::Indices::U32(indices));
                let material = if blended { crate::blend_twin(materials, &material) } else { material.clone() };
                out.push((k, meshes.add(piece), material, flip));
            }
            out
        })
        .collect();
    let ranks = crate::draw_order::ranks(m);
    let second = crate::pass1_assets(m, meshes, pass1_materials, images);
    let dst = crate::dest_alpha_materials(m, images, pass1_materials);
    let rank = |k: usize| crate::draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0));
    commands.spawn(root).with_children(|c| {
        for (k, mesh, material, flip) in parts {
            if let Some((d, scroll)) = dst.get(&k) {
                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(d.clone()), Transform::IDENTITY, rank(k)));
                if let Some(s) = scroll {
                    e.insert(crate::pass1::Pass1Scroll(*s));
                }
                continue;
            }
            let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, rank(k)));
            if let Some(f) = flip {
                e.insert(crate::UvFlip(f));
            }
        }
        for (k, mesh, material, scroll) in second {
            let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, crate::draw_order::PartOrder(rank(k).0 + 1)));
            if let Some(s) = scroll {
                e.insert(crate::pass1::Pass1Scroll(s));
            }
        }
    });
}

/// Each frame: the drawn worlds' added models spawned when first wanted, placed from their places and hidden while
/// their edits hide them; despawned when their world, their edit or what they show goes.
#[allow(clippy::too_many_arguments)]
pub fn sync_added_models(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    archive: Option<ResMut<crate::Archive>>,
    mut store: ResMut<AddedModels>,
    mut roots: Query<(Entity, &AddedRoot, &mut Transform, &mut Visibility)>,
    mut built: Local<HashMap<(u32, u32), (Look, u32)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
) {
    let _span = crate::perf::span("sync_added_models");
    // What is wanted: (world, id) to (what it shows, place, hidden, and a wheel's display mask and turn about its depth
    // axis, part 39; part 45: the transform its own clip poses it with).
    let mut want = HashMap::new();
    if let Some(p) = play.as_deref().map(|s| &s.play) {
        let wheels: HashMap<(u32, u32), (u32, f32)> = p.wheel_looks().into_iter().collect();
        let worlds = [Some(&p.world), p.other.as_ref().filter(|_| p.other_drawn())];
        for w in worlds.into_iter().flatten() {
            for (&id, a) in &w.added {
                let Some(look) = Look::of(&a.thing) else { continue };
                let (mask, spin) = wheels.get(&(w.pack, id)).copied().unwrap_or((0, 0.0));
                // A model a sign puts its words on is drawn by sign_view.rs, with them (part 50).
                let signed = w.user_signs.values().any(|s| s.on == Some(id));
                want.insert((w.pack, id), (look, a.place, a.hidden || signed, mask, spin, w.added_posed.get(&id).copied()));
            }
        }
    }
    let placed = |place: &neopets_sim::level_edit::Place, spin: f32, posed: Option<[f32; 16]>| Transform::from_matrix(Mat4::from_cols_array(&posed.unwrap_or_else(|| place.matrix())) * Mat4::from_rotation_z(spin));
    for (e, root, mut t, mut vis) in &mut roots {
        let key = (root.0, root.1);
        match want.get(&key) {
            Some(&(look, place, hidden, mask, spin, posed)) if built.get(&key) == Some(&(look, mask)) => {
                let m = placed(&place, spin, posed);
                if *t != m {
                    *t = m;
                }
                let v = if hidden { Visibility::Hidden } else { Visibility::Visible };
                if *vis != v {
                    *vis = v;
                }
            }
            _ => {
                commands.entity(e).despawn();
                built.remove(&key);
            }
        }
    }
    let Some(mut archive) = archive else { return };
    for (key, (look, place, hidden, mask, spin, posed)) in want {
        if built.contains_key(&key) {
            continue;
        }
        // Marked built even when there's nothing to draw, so the disc is read once.
        built.insert(key, (look, mask));
        let source = match look {
            Look::Model(pack, object) => {
                let s = store.load_masked(&mut archive, pack, object, mask);
                if s.is_none() {
                    warn!("level editor: world {pack} has no placed object {object} to draw");
                }
                s
            }
            Look::Scenery(..) | Look::Near(..) => store.load_scenery(&mut archive, look),
        };
        let Some(source) = source else { continue };
        let t = placed(&place, spin, posed);
        let vis = if hidden { Visibility::Hidden } else { Visibility::Visible };
        spawn_model(&mut commands, (t, vis, AddedRoot(key.0, key.1)), &source.model, &mut meshes, &mut materials, &mut pass1_materials, &mut images);
    }
}

/// World `pack`'s character light sets and whole-world haze (`play::quests::WorldLook`).
fn read_world_look(archive: &mut crate::Archive, pack: u32) -> Option<crate::play::quests::WorldLook> {
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let lights = neopets_data::light::light_sets(&bytes, &chain.chunks).iter().map(crate::play::light_record).collect();
    let haze = neopets_data::atmosphere::zones(&bytes, &chain.chunks)
        .into_iter()
        .find(|z| z.points.is_empty() && z.key == 0)
        .map(|z| neopets_sim::atmosphere::Zone { a: z.a, b: z.b, depth: z.depth, key: 0, centre: z.centre, radius: z.radius, points: Vec::new(), closed: z.closed });
    Some(crate::play::quests::WorldLook { lights, haze })
}

/// Disc world `pack`'s water look (`play::quests::WaterLook`): its water part's picture, its vertex colours' mean
/// (128 as 1), its scroll, how many picture repeats a unit (its UVs' length over its edges' length), and its blend.
fn read_water_look(archive: &mut crate::Archive, pack: u32) -> Option<crate::play::quests::WaterLook> {
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let m = neopets_data::model::build_world_parts(&bytes, &chain.chunks, u32::MAX, false).ok()?;
    let p = &m.parts[crate::level_add::water_part(&m)?];
    let texture = m.textures.get(p.texture?)?.clone();
    let n = p.raw_colors.len().max(1) as f32;
    let sum = p.raw_colors.iter().fold([0.0f32; 4], |a, c| std::array::from_fn(|k| a[k] + c[k] as f32));
    let colour: [f32; 4] = std::array::from_fn(|k| (sum[k] / n / 128.0).clamp(0.0, 1.0));
    let (mut uv, mut len) = (0.0f32, 0.0f32);
    for t in p.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2])] {
            let (a, b) = (a as usize, b as usize);
            if let (Some(pa), Some(pb), Some(ua), Some(ub)) = (p.positions.get(a), p.positions.get(b), p.uvs.get(a), p.uvs.get(b)) {
                len += ((pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2) + (pa[2] - pb[2]).powi(2)).sqrt();
                uv += ((ua[0] - ub[0]).powi(2) + (ua[1] - ub[1]).powi(2)).sqrt();
            }
        }
    }
    let per_unit = if len > 0.0 && uv > 0.0 { (uv / len).clamp(0.002, 4.0) } else { 0.125 };
    let additive = p.alpha.is_some() && crate::pass1::blend_of(p.alpha).0 < 2;
    if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
        println!("      WATER LOOK {pack}: colour {colour:?}, scroll {:?}, {per_unit:.3} repeats a unit, additive {additive}", p.scroll);
    }
    Some(crate::play::quests::WaterLook { texture, colour, scroll: p.scroll, per_unit, additive })
}

/// The solid parts of placed object `object` of world `pack` (`play::quests::ModelSolid`): its header and its floors.
fn read_model_solid(archive: &mut crate::Archive, pack: u32, object: u32) -> Option<crate::play::quests::ModelSolid> {
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let objects = neopets_data::world::objects(&bytes, &chain.chunks);
    let obj = objects.get(object as usize)?.as_ref()?;
    let header = obj.header.clone().and_then(|r| bytes.get(r)).map(neopets_data::trigger::object_header);
    let floor = obj.model_set.clone().and_then(|r| bytes.get(r)).and_then(neopets_data::ground::ObjectFloor::new);
    let size = neopets_sim::level_edit::Place::from_matrix(&obj.rest).size;
    let mut rest = obj.rest;
    for (k, s) in size.iter().enumerate() {
        if s.abs() > 1e-6 {
            for j in 0..3 {
                rest[4 * k + j] /= s;
            }
        }
    }
    let any = crate::level_add::object_solid(&bytes, obj);
    // Part 45: its own clip, for `animate` (one that holds it still is none).
    let motion = obj.stream.clone().and_then(|r| neopets_sim::object::Motion::parse(bytes.get(r)?, obj.keys as usize)).filter(|m| m.moves());
    Some(crate::play::quests::ModelSolid { rest, size, any, header, floor, motion })
}

/// One placed object of a user's chest: the world it is in, the chest's id and the object's place in the chest's list.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChestPart(pub u32, pub u32, pub usize);

/// Chest `group` (a script group) of world `pack` as the user's chests use it (`play::quests::ChestSource`).
fn read_chest(archive: &mut crate::Archive, pack: u32, group: u32) -> Option<crate::play::quests::ChestSource> {
    read_chest_from(&mut archive.disc, &archive.index, pack, group)
}

/// `read_chest` from the disc and its index (part 80: the headless player bot's run reads its world's chests so that
/// it can open them, as the window's drawing reads them for play).
pub(crate) fn read_chest_from(disc: &mut neopets_data::Disc, index: &neopets_data::archive::ArchiveIndex, pack: u32, group: u32) -> Option<crate::play::quests::ChestSource> {
    let bytes = index.read(disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let groups = neopets_data::trigger::script_groups(&bytes, &chain.chunks);
    let g = groups.get(group as usize)?;
    let objects = neopets_data::world::objects(&bytes, &chain.chunks);
    let listed: Vec<(u32, [f32; 16])> = g
        .objects
        .iter()
        .filter_map(|&o| {
            let i = usize::try_from(o).ok()?;
            Some((i as u32, objects.get(i)?.as_ref()?.rest))
        })
        .collect();
    let first = objects.get(listed.first()?.0 as usize)?.as_ref()?;
    let motion = first.stream.clone().and_then(|r| neopets_sim::object::Motion::parse(bytes.get(r)?, first.keys as usize)).unwrap_or_default();
    let breakables = neopets_data::world::breakables(&bytes, &chain.chunks);
    let cylinder = g.breakables.first().and_then(|&b| breakables.get(usize::try_from(b).ok()?)).and_then(|b| b.volume).filter(|v| v.kind == 3).map(|v| {
        let low = if v.axis[1] * v.height < 0.0 { v.centre[1] - v.height.abs() } else { v.centre[1] };
        ([v.centre[0], low, v.centre[2]], v.height.abs(), v.radius)
    });
    let locator = g.locators.first().and_then(|&k| neopets_data::ground::entry_record(&bytes, &chain.chunks, usize::try_from(k).ok()?));
    let (_, volumes) = neopets_data::trigger::volumes(&bytes, &chain.chunks);
    let sphere = g.triggers.first().and_then(|&t| {
        volumes.iter().find_map(|v| match v.shape {
            neopets_data::trigger::Shape::Sphere { centre, radius } if i32::from(v.index) == t => Some((centre, radius)),
            _ => None,
        })
    });
    // An element-sealed chest (kind 2) keeps its seal, breakable 1 of its group.
    let seal = if g.kind == 2 {
        g.breakables.get(1).and_then(|&b| {
            let k = usize::try_from(b).ok()?;
            let x = breakables.get(k)?;
            Some((k as u32, x.element, x.matrix))
        })
    } else {
        None
    };
    // Its cameras 0 and 1 (SPEC-0048 Lock chests, steps 5 and 7; Element gate, Open, steps 3 and 7): the group's camera
    // list names its world's camera tracks.
    let tracks = neopets_data::track::camera_tracks(&bytes, &chain.chunks);
    let key = |k: neopets_data::track::Key| neopets_sim::scene::Key { q: k.q, p: k.p, focal: k.focal };
    let cameras = (0..2)
        .map(|k| {
            let t = tracks.get(usize::try_from(*g.cameras.get(k)?).ok()?)?;
            Some(neopets_sim::scene::Track { head: key(t.head), dt: t.dt, per_key_focal: t.per_key_focal, keys: t.keys.iter().copied().map(key).collect() })
        })
        .collect();
    Some(crate::play::quests::ChestSource { objects: listed, motion, cylinder, locator, sphere, seal, cameras, ground: None })
}

/// Each frame: the drawn worlds' user chests, read from their disc chests' worlds when first wanted (the play gets
/// them too, for the press and the body), drawn with object 0 at its open clip's time.
#[allow(clippy::too_many_arguments)]
pub fn sync_chests(
    mut commands: Commands,
    play: Option<ResMut<crate::PlayState>>,
    archive: Option<ResMut<crate::Archive>>,
    mut store: ResMut<AddedModels>,
    mut parts: Query<(Entity, &ChestPart, &mut Transform, &mut Visibility)>,
    mut built: Local<HashMap<(u32, u32), (u32, u32)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut play) = play else {
        for (e, ..) in &parts {
            commands.entity(e).despawn();
        }
        built.clear();
        return;
    };
    // What is wanted: (world, id) to the chest.
    let mut want = HashMap::new();
    {
        let p = &play.play;
        let worlds = [Some(&p.world), p.other.as_ref().filter(|_| p.other_drawn())];
        for w in worlds.into_iter().flatten() {
            for (&id, c) in &w.user_chests {
                want.insert((w.pack, id), *c);
            }
        }
    }
    // Read the disc chests not read yet.
    if let Some(mut archive) = archive {
        read_added_solids(&mut archive, &mut play.bypass_change_detection().play, &mut store);
        for pack in play.play.wanted_looks() {
            if !play.play.world_looks.contains_key(&pack) {
                let look = read_world_look(&mut archive, pack);
                if look.is_none() {
                    warn!("level editor: world {pack} has no lights or haze to take");
                }
                play.bypass_change_detection().play.world_looks.insert(pack, look.map(Arc::new));
            }
        }
        for pack in play.play.wanted_water_looks() {
            let look = read_water_look(&mut archive, pack);
            if look.is_none() {
                warn!("level editor: world {pack} has no water to look like");
            }
            play.bypass_change_detection().play.water_looks.insert(pack, look.map(Arc::new));
        }
        for c in want.values() {
            if !play.play.chest_sources.contains_key(&(c.pack, c.group)) {
                let src = read_chest(&mut archive, c.pack, c.group).map(Arc::new);
                if src.is_none() {
                    warn!("level editor: world {} has no chest {} to draw", c.pack, c.group);
                }
                play.bypass_change_detection().play.chest_sources.insert((c.pack, c.group), src);
            }
        }
        for (key, c) in &want {
            if built.get(key) == Some(&(c.pack, c.group)) {
                continue;
            }
            for (e, part, ..) in &parts {
                if (part.0, part.1) == *key {
                    commands.entity(e).despawn();
                }
            }
            built.insert(*key, (c.pack, c.group));
            let Some(Some(src)) = play.play.chest_sources.get(&(c.pack, c.group)).cloned() else { continue };
            for (k, (object, _)) in src.objects.iter().enumerate() {
                if let Some(source) = store.load(&mut archive, c.pack, *object) {
                    spawn_model(&mut commands, (Transform::IDENTITY, Visibility::Visible, ChestPart(key.0, key.1, k)), &source.model, &mut meshes, &mut materials, &mut pass1_materials, &mut images);
                }
            }
        }
    }
    let p = &play.play;
    for (e, part, mut t, mut vis) in &mut parts {
        let key = (part.0, part.1);
        let Some(c) = want.get(&key).filter(|c| built.get(&key) == Some(&(c.pack, c.group))) else {
            commands.entity(e).despawn();
            continue;
        };
        let Some(Some(src)) = p.chest_sources.get(&(c.pack, c.group)) else { continue };
        let time = p.chest_lid_time(part.0, part.1, src.motion.duration());
        let Some(m) = src.object_matrix(part.2, time) else { continue };
        let m = Transform::from_matrix(src.frame(&c.place) * Mat4::from_cols_array(&m));
        if *t != m {
            *t = m;
        }
        // A sealed chest: object 1 stands until the seal breaks, then goes; object 2 shows once it is open (SPEC-0048
        // Element gate, Set-up and Open step 6).
        let open = p.chest_opened(part.0, part.1);
        let v = if src.seal.is_some() && ((part.2 == 1 && open) || (part.2 == 2 && !open)) { Visibility::Hidden } else { Visibility::Visible };
        if *vis != v {
            *vis = v;
        }
    }
    built.retain(|k, _| want.contains_key(k));
}

/// One placed object of a user's dig site (part 48): the world it is in, the dig's id and the object's place in the
/// site's list.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct DigPart(pub u32, pub u32, pub usize);

/// Dig site `group` (a script group of kind 6, SPEC-0051 section 10) of world `pack` as the user's dig sites use it
/// (`play::treasure::DigSource`): its chest-like parts, each object's own clip, and its marker (the group's placed
/// effect 0). None for a group that isn't a dig site.
fn read_dig(archive: &mut crate::Archive, pack: u32, group: u32) -> Option<crate::play::treasure::DigSource> {
    let mut site = read_chest(archive, pack, group)?;
    // The hero digs from the locator, on the ground (SPEC-0051 section 10); object 0's origin lies below it.
    site.ground = site.locator.map(|(p, _)| p[1]);
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let groups = neopets_data::trigger::script_groups(&bytes, &chain.chunks);
    let g = groups.get(group as usize).filter(|g| g.kind == 6)?;
    let objects = neopets_data::world::objects(&bytes, &chain.chunks);
    let motions = site
        .objects
        .iter()
        .map(|&(i, _)| {
            let o = objects.get(i as usize).and_then(|o| o.as_ref());
            o.and_then(|o| o.stream.clone().and_then(|r| neopets_sim::object::Motion::parse(bytes.get(r)?, o.keys as usize))).unwrap_or_default()
        })
        .collect();
    let placed = neopets_data::effect::placed(&bytes, &chain.chunks);
    let marker = g.effects.first().and_then(|&e| placed.get(usize::try_from(e).ok()?)).map(|p| (p.id, p.frame, p.position));
    Some(crate::play::treasure::DigSource { site, motions, marker })
}

/// The disc's dig sites the resident worlds' user digs look like that aren't read yet (part 48).
fn digs_unread(play: &crate::play::Play) -> Vec<(u32, u32)> {
    let mut v: Vec<(u32, u32)> = [Some(&play.world), play.other.as_ref()]
        .into_iter()
        .flatten()
        .flat_map(|w| w.user_digs.values().map(|d| (d.pack, d.group)))
        .filter(|k| !play.treasure.sources.contains_key(k))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The current world's added disc models' solid parts, and the drawn boxes of its added things made solid by a box
/// (`solid box`), each read from the disc once (`sync_chests` each frame; part 56: the play trace's ticks too, so a kit
/// piece stops the hero there as it does in a window).
pub fn read_added_solids(archive: &mut crate::Archive, play: &mut crate::play::Play, store: &mut AddedModels) {
    let models: Vec<(u32, u32)> = play.world.added.values().filter_map(|a| if let Thing::Model { pack, object } = a.thing { Some((pack, object)) } else { None }).collect();
    let boxed: Vec<Look> = play.world.added.values().filter(|a| a.solid == neopets_sim::level_edit::Collide::Box).filter_map(|a| Look::of(&a.thing)).filter(|l| !play.drawn_boxes.contains_key(l)).collect();
    for key in models {
        if !play.model_solids.contains_key(&key) {
            let s = read_model_solid(archive, key.0, key.1);
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                let (boxes, cyls, floor, size) = s.as_ref().map_or((0, 0, false, [0.0; 3]), |s| {
                    let v = s.header.as_ref().map_or(&[][..], |h| &h.volumes[..]);
                    (v.iter().filter(|v| matches!(v.kind, 1 | 4 | 7)).count(), v.iter().filter(|v| v.kind == 3).count(), s.floor.is_some(), s.size)
                });
                // (part 45: and its size on the disc, the size an added copy keeps its walls and floors at).
                println!("      MODEL {} {}: {boxes} boxes and spheres, {cyls} cylinders, floors {floor}, size {:.3} {:.3} {:.3}", key.0, key.1, size[0], size[1], size[2]);
            }
            play.model_solids.insert(key, s.map(Arc::new));
        }
    }
    for look in boxed {
        let source = match look {
            Look::Model(pack, object) => store.load(archive, pack, object),
            Look::Scenery(..) | Look::Near(..) => store.load_scenery(archive, look),
        };
        play.drawn_boxes.insert(look, source.map(|s| (s.lo.to_array(), s.hi.to_array())));
    }
}

/// The disc's dig sites the resident worlds' user digs look like, each read from its world once (`sync_digs` each frame;
/// the play trace's ticks too, which draw nothing).
pub fn read_dig_sources(archive: &mut crate::Archive, play: &mut crate::play::Play) {
    for (pack, group) in digs_unread(play) {
        let src = read_dig(archive, pack, group).map(Arc::new);
        if src.is_none() {
            warn!("level editor: world {pack} has no dig site {group} to draw");
        }
        play.treasure.sources.insert((pack, group), src);
    }
}

/// Each frame: the drawn worlds' user dig sites (part 48), read from their disc sites' worlds when first wanted (the
/// play gets them too, for the dig and the marker), each object drawn as the dig stands (`Play::dig_object_time`).
#[allow(clippy::too_many_arguments)]
pub fn sync_digs(
    mut commands: Commands,
    play: Option<ResMut<crate::PlayState>>,
    archive: Option<ResMut<crate::Archive>>,
    mut store: ResMut<AddedModels>,
    mut parts: Query<(Entity, &DigPart, &mut Transform, &mut Visibility)>,
    mut built: Local<HashMap<(u32, u32), (u32, u32)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut play) = play else {
        for (e, ..) in &parts {
            commands.entity(e).despawn();
        }
        built.clear();
        return;
    };
    let mut want = HashMap::new();
    {
        let p = &play.play;
        let worlds = [Some(&p.world), p.other.as_ref().filter(|_| p.other_drawn())];
        for w in worlds.into_iter().flatten() {
            for (&id, d) in &w.user_digs {
                want.insert((w.pack, id), *d);
            }
        }
    }
    if let Some(mut archive) = archive {
        if !digs_unread(&play.play).is_empty() {
            read_dig_sources(&mut archive, &mut play.bypass_change_detection().play);
        }
        for (key, d) in &want {
            if built.get(key) == Some(&(d.pack, d.group)) {
                continue;
            }
            for (e, part, ..) in &parts {
                if (part.0, part.1) == *key {
                    commands.entity(e).despawn();
                }
            }
            built.insert(*key, (d.pack, d.group));
            let Some(Some(src)) = play.play.treasure.sources.get(&(d.pack, d.group)).cloned() else { continue };
            for (k, (object, _)) in src.site.objects.iter().enumerate() {
                if let Some(source) = store.load(&mut archive, d.pack, *object) {
                    spawn_model(&mut commands, (Transform::IDENTITY, Visibility::Hidden, DigPart(key.0, key.1, k)), &source.model, &mut meshes, &mut materials, &mut pass1_materials, &mut images);
                }
            }
        }
    }
    let p = &play.play;
    for (e, part, mut t, mut vis) in &mut parts {
        let key = (part.0, part.1);
        let Some(d) = want.get(&key).filter(|d| built.get(&key) == Some(&(d.pack, d.group))) else {
            commands.entity(e).despawn();
            continue;
        };
        let Some(Some(src)) = p.treasure.sources.get(&(d.pack, d.group)) else { continue };
        let time = p.dig_object_time(part.0, part.1, part.2, src);
        let v = if time.is_some() { Visibility::Visible } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
        let Some(m) = time.and_then(|time| src.object_matrix(part.2, time)) else { continue };
        let m = Transform::from_matrix(src.site.frame(&d.place) * Mat4::from_cols_array(&m));
        if *t != m {
            *t = m;
        }
    }
    built.retain(|k, _| want.contains_key(k));
}

/// A drawn breakable of the level editor's, by (world, id).
#[derive(Component)]
pub struct BreakPart(pub u32, pub u32);

/// Breakable `index` of world `pack` on the disc, and its model (built as the world's objects are first drawn).
fn read_breakable(archive: &mut crate::Archive, pack: u32, index: u32) -> Option<(neopets_data::world::Breakable, Option<ModelData>)> {
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let b = neopets_data::world::breakables(&bytes, &chain.chunks).into_iter().nth(index as usize)?;
    let model = b.mesh.clone().and_then(|r| neopets_data::model::build_tree(&bytes, &chain.chunks, r, 0).ok()).filter(|m| !m.parts.is_empty());
    Some((b, model))
}

/// Each frame: the current world's breakables of the level editor's, read from their disc breakables when first wanted
/// (the play gets them too, to join them to the world's), drawn at their places while whole (always in the editor).
#[allow(clippy::too_many_arguments)]
pub fn sync_user_breakables(
    mut commands: Commands,
    play: Option<ResMut<crate::PlayState>>,
    archive: Option<ResMut<crate::Archive>>,
    ed: Option<Res<crate::level_editor::Editor>>,
    mut parts: Query<(Entity, &BreakPart, &mut Transform, &mut Visibility)>,
    mut built: Local<HashMap<(u32, u32), (u32, u32)>>,
    mut models: Local<HashMap<(u32, u32), Option<Arc<ModelData>>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut play) = play else {
        for (e, ..) in &parts {
            commands.entity(e).despawn();
        }
        built.clear();
        return;
    };
    let pack = play.play.world.pack;
    let want: HashMap<(u32, u32), neopets_sim::level_edit::Breakable> = play.play.world.user_breaks.iter().map(|(&id, b)| ((pack, id), *b)).chain(play.play.user_seals().into_iter().map(|(id, b)| ((pack, id), b))).collect();
    if let Some(mut archive) = archive {
        for b in want.values() {
            let key = (b.pack, b.index);
            if !play.play.break_sources.contains_key(&key) {
                let read = read_breakable(&mut archive, b.pack, b.index);
                if read.is_none() {
                    warn!("level editor: world {} has no breakable {} to draw", b.pack, b.index);
                }
                models.insert(key, read.as_ref().and_then(|r| r.1.clone()).map(Arc::new));
                play.bypass_change_detection().play.break_sources.insert(key, read.map(|r| Arc::new(r.0)));
            }
        }
    }
    for (key, b) in &want {
        if built.get(key) == Some(&(b.pack, b.index)) {
            continue;
        }
        for (e, part, ..) in &parts {
            if (part.0, part.1) == *key {
                commands.entity(e).despawn();
            }
        }
        built.insert(*key, (b.pack, b.index));
        let Some(Some(model)) = models.get(&(b.pack, b.index)).cloned() else { continue };
        spawn_model(&mut commands, (Transform::IDENTITY, Visibility::Hidden, BreakPart(key.0, key.1)), &model, &mut meshes, &mut materials, &mut pass1_materials, &mut images);
    }
    let editing = ed.is_some_and(|e| e.open);
    let w = &play.play.world;
    let own = w.breakables.len().saturating_sub(w.user_break_built.len());
    for (e, part, mut t, mut vis) in &mut parts {
        let key = (part.0, part.1);
        let Some(b) = want.get(&key).filter(|b| built.get(&key) == Some(&(b.pack, b.index))) else {
            commands.entity(e).despawn();
            continue;
        };
        let Some(Some(src)) = play.play.break_sources.get(&(b.pack, b.index)) else { continue };
        let m = Transform::from_matrix(crate::play::quests::break_matrix(src, &b.place));
        if *t != m {
            *t = m;
        }
        // Whole (states 1 and 3, as the game draws them), or not joined yet unless it is a chain's later stage; always
        // while editing.
        let whole = w.user_break_built.iter().position(|(id, _)| *id == part.1).and_then(|k| w.breakables.get(own + k)).map_or(b.after.is_none(), |x| matches!(x.state, 1 | 3));
        let v = if editing || whole { Visibility::Visible } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
    built.retain(|k, _| want.contains_key(k));
}

/// Each frame: the text of the worlds whose lines the current world's events show (`World::line_packs`), read into
/// `Play::line_sources` when first wanted (None for a world with no line table).
pub fn sync_line_sources(play: Option<ResMut<crate::PlayState>>, archive: Option<ResMut<crate::Archive>>) {
    let (Some(mut play), Some(mut archive)) = (play, archive) else { return };
    let wanted: Vec<u32> = play.play.world.line_packs.iter().copied().filter(|p| !play.play.line_sources.contains_key(p)).collect();
    let crate::Archive { disc, index } = &mut *archive;
    for pack in wanted {
        let table = line_table(disc, index, pack);
        if table.is_none() {
            warn!("level editor: world {pack} has no lines to show");
        }
        play.bypass_change_detection().play.line_sources.insert(pack, table.map(Arc::new));
    }
}

/// World `pack`'s line table, read from the disc (None for a world with no lines); the trace reads the worlds a level
/// wants with it too (part 39).
pub fn line_table(disc: &mut neopets_data::Disc, index: &neopets_data::archive::ArchiveIndex, pack: u32) -> Option<neopets_data::dialogue::LineTable> {
    index
        .read(disc, pack)
        .ok()
        .and_then(|b| {
            let chain = neopets_data::resource::walk_chunks(&b, None).ok()?;
            Some(neopets_data::dialogue::LineTable::of(&b, &chain.chunks))
        })
        .filter(|t| t.len() > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(yaw: f32) -> Clip {
        Clip { foot: neopets_sim::level_layout::Rect { at: [0.0, 0.0], half: [4.0, 1.0], yaw }, low: 0.0, high: 5.0 }
    }

    #[test]
    fn what_a_copy_takes_of_a_bigger_piece_is_cut_to_the_buildings_box() {
        // A wall triangle from the foot far past the box's side and far down under it: what is left is in the box
        // grown by WALL_PAST, from CLIP_BELOW under its foot, and what each corner carries goes along in between.
        let cut = clip(0.0).polygon(vec![vec![0.0, 0.0, 0.0, 0.0], vec![20.0, 0.0, 0.0, 1.0], vec![0.0, -10.0, 0.0, 2.0]]);
        assert!(cut.len() >= 3, "{cut:?}");
        for q in &cut {
            assert!(q[0] <= 4.0 + WALL_PAST + 1e-4 && q[1] >= -CLIP_BELOW - 1e-4, "{q:?}");
        }
        let edge = (4.0 + WALL_PAST) / 20.0;
        assert!(cut.iter().any(|q| (q[0] - (4.0 + WALL_PAST)).abs() < 1e-4 && q[1].abs() < 1e-4 && (q[3] - edge).abs() < 1e-4), "{cut:?}");
        // Over its top and wholly beside it: nothing.
        assert!(clip(0.0).polygon(vec![vec![0.0, 6.0, 0.0], vec![1.0, 7.0, 0.0], vec![0.0, 8.0, 0.0]]).is_empty());
        assert!(clip(0.0).polygon(vec![vec![0.0, 1.0, 3.0], vec![1.0, 1.0, 3.0], vec![0.0, 2.0, 3.0]]).is_empty());
        // Turned a quarter, its long side runs along z.
        let turned = clip(90.0);
        assert!(turned.inside([0.0, 1.0, 3.5]).iter().all(|&d| d >= 0.0));
        assert!(turned.inside([3.5, 1.0, 0.0]).iter().any(|&d| d < 0.0));
    }
}
