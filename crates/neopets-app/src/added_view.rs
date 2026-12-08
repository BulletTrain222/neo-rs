//! The level editor's added models (docs/LEVEL-EDITOR.md, part 3; this build's own feature, not the original's): a
//! placed object of any world, drawn where the user put it (its look only: no motion, floors or walls). Each is read
//! from the player's disc the first time it is wanted and kept for the run; nothing is stored.

use bevy::prelude::*;
use neopets_data::model::ModelData;
use neopets_sim::level_edit::Thing;
use std::collections::HashMap;
use std::sync::Arc;

/// An added model's root entity: the world it is in and the added thing's id.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct AddedRoot(pub u32, pub u32);

/// A placed object read for drawing elsewhere: its model, the box of its points in its own frame, and its size on the
/// disc (its rest matrix's scale: a new copy starts at it).
pub struct Source {
    pub model: Arc<ModelData>,
    pub lo: Vec3,
    pub hi: Vec3,
    pub size: [f32; 3],
}

/// The placed objects read so far by (pack, object); None for one with nothing to draw.
#[derive(Resource, Default)]
pub struct AddedModels {
    sources: HashMap<(u32, u32), Option<Arc<Source>>>,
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
        self.sources.entry((pack, object)).or_insert_with(|| read_source(archive, pack, object).map(Arc::new)).clone()
    }
}

/// Placed object `object` of world pack `pack`, built with the display word 0 (as a world first draws its objects).
fn read_source(archive: &mut crate::Archive, pack: u32, object: u32) -> Option<Source> {
    let bytes = archive.index.read(&mut archive.disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let objects = neopets_data::world::objects(&bytes, &chain.chunks);
    let obj = objects.get(object as usize)?.as_ref()?;
    let model = neopets_data::model::build_tree(&bytes, &chain.chunks, obj.tree.clone()?, 0).ok()?;
    if model.parts.is_empty() {
        return None;
    }
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in model.parts.iter().flat_map(|p| p.positions.iter()) {
        lo = lo.min(Vec3::from(*p));
        hi = hi.max(Vec3::from(*p));
    }
    let size = neopets_sim::level_edit::Place::from_matrix(&obj.rest).size;
    Some(Source { model: Arc::new(model), lo, hi, size })
}

/// A model's parts as children of a new root entity, drawn as the worlds draw their blocks (main.rs `sync_worlds`).
fn spawn_model(commands: &mut Commands, root: impl Bundle, m: &ModelData, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, pass1_materials: &mut Assets<crate::pass1::Pass1Material>, images: &mut Assets<Image>) {
    let parts = crate::flip_parts(m, crate::part_assets(m, meshes, materials, images), materials);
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
    mut built: Local<HashMap<(u32, u32), (u32, u32)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
) {
    let _span = crate::perf::span("sync_added_models");
    // What is wanted: (world, id) to (pack, object, place, hidden).
    let mut want = HashMap::new();
    if let Some(p) = play.as_deref().map(|s| &s.play) {
        let worlds = [Some(&p.world), p.other.as_ref().filter(|_| p.other_drawn())];
        for w in worlds.into_iter().flatten() {
            for (&id, a) in &w.added {
                if let Thing::Model { pack, object } = a.thing {
                    want.insert((w.pack, id), (pack, object, a.place, a.hidden));
                }
            }
        }
    }
    for (e, root, mut t, mut vis) in &mut roots {
        let key = (root.0, root.1);
        match want.get(&key) {
            Some(&(pack, object, place, hidden)) if built.get(&key) == Some(&(pack, object)) => {
                let m = Transform::from_matrix(Mat4::from_cols_array(&place.matrix()));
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
    for (key, (pack, object, place, hidden)) in want {
        if built.contains_key(&key) {
            continue;
        }
        // Marked built even when there's nothing to draw, so the disc is read once.
        built.insert(key, (pack, object));
        let Some(source) = store.load(&mut archive, pack, object) else {
            warn!("level editor: world {pack} has no placed object {object} to draw");
            continue;
        };
        let t = Transform::from_matrix(Mat4::from_cols_array(&place.matrix()));
        let vis = if hidden { Visibility::Hidden } else { Visibility::Visible };
        spawn_model(&mut commands, (t, vis, AddedRoot(key.0, key.1)), &source.model, &mut meshes, &mut materials, &mut pass1_materials, &mut images);
    }
}
