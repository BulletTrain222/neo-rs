//! Ground textures (docs/EDITOR-ROADMAP.md part 40; this build's own tool, as Unity's Paint Texture): the textures of
//! the disc worlds' ground that a user's terrain layers and ground paint take, and the terrain drawn with its layers.
//!
//! A texture is a disc world's material group (`GroundTexture`: SPEC-0004's group of a scene leaf, its texture
//! resolved and decoded as the leaves' are, SPEC-0003). They are read from the disc as they are asked for, on a thread
//! of their own (a world's pack read once for the textures asked of it), and kept as images for the rest of the run;
//! nothing is written to a file.
//!
//! The terrain's pieces (`quest_view::sync_terrain`) with paint on them are drawn with `SplatMaterial`: the floor's
//! own material with the layers mixed into its colour before it is lit, each layer's picture over what is under it by
//! its weight there (the weights a picture of the piece's points, filtered between them, so an edge is as soft as the
//! brush made it). Bevy's standard fragment shader (as fast_lit.rs has it, MIT/Apache Bevy code, not game data) does
//! the rest, so a painted piece is lit and shadowed as the plain floor is.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use bevy::asset::RenderAssetUsages;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use neopets_sim::terrain::{GroundTexture, Layer, BLOCK, LAYERS, PAINT_CELL};

use crate::quest_view::{FloorMesh, TerrainChunk};

/// A texture read from the disc: its width, height and colours (made opaque: the ground has no holes).
type Arrived = (GroundTexture, Option<(u32, u32, Vec<u8>)>);

/// The disc worlds' ground textures read so far, and the floor looks' pictures.
#[derive(Resource, Default)]
pub struct GroundTextures {
    /// Each texture asked for: its image and its width over its height, or None when the disc has no such texture;
    /// and the sizes of those read.
    done: HashMap<GroundTexture, Option<(Handle<Image>, f32)>>,
    sizes: HashMap<GroundTexture, (u32, u32)>,
    /// Asked of the reader and not yet back; and asked since the last frame, to be sent.
    asked: HashSet<GroundTexture>,
    want: Vec<GroundTexture>,
    jobs: Option<Mutex<Sender<GroundTexture>>>,
    results: Option<Mutex<Receiver<Arrived>>>,
    /// The floor looks' pictures (`quest_view::ground_image`), and a white picture for a layer not yet read.
    looks: HashMap<u32, Handle<Image>>,
    white: Option<Handle<Image>>,
    /// A new number each time textures arrive: what was drawn without them is drawn again.
    pub version: u64,
}

impl GroundTextures {
    /// A texture's image and its width over its height; None while it is read (it is asked for) or when the disc has
    /// none such (`missing`).
    pub fn get(&mut self, t: GroundTexture) -> Option<(Handle<Image>, f32)> {
        match self.done.get(&t) {
            Some(got) => got.clone(),
            None => {
                if self.asked.insert(t) {
                    self.want.push(t);
                }
                None
            }
        }
    }

    /// Whether the disc was read for a texture and has none such.
    pub fn missing(&self, t: GroundTexture) -> bool {
        matches!(self.done.get(&t), Some(None))
    }

    /// The textures asked for so far: each read (its size), not on the disc, or still being read (the level scripts'
    /// `texture read`).
    pub fn report(&self) -> String {
        let mut all: Vec<GroundTexture> = self.done.keys().chain(self.asked.iter()).copied().collect();
        all.sort();
        all.dedup();
        if all.is_empty() {
            return "none asked for".to_string();
        }
        let what = |t: &GroundTexture| match (self.done.get(t), self.sizes.get(t)) {
            (Some(Some(_)), Some((w, h))) => format!("world {} texture {} read, {w}x{h}", t.pack, t.group),
            (Some(None), _) => format!("world {} texture {} not on the disc", t.pack, t.group),
            _ => format!("world {} texture {} being read", t.pack, t.group),
        };
        all.iter().map(what).collect::<Vec<_>>().join("; ")
    }

    /// A floor look's picture.
    pub fn look(&mut self, look: u32, images: &mut Assets<Image>) -> Handle<Image> {
        self.looks.entry(look).or_insert_with(|| images.add(crate::quest_view::ground_image(look))).clone()
    }

    /// A look's picture and the scale from the ground's units to its picture's (one copy every `repeat` units, its
    /// texels square): a floor look's, or a disc texture's once it is read.
    pub fn picture(&mut self, look: u32, texture: Option<GroundTexture>, repeat: f32, images: &mut Assets<Image>) -> Option<(Handle<Image>, Vec2)> {
        let (image, aspect) = match texture {
            Some(t) => self.get(t)?,
            None => (self.look(look, images), 1.0),
        };
        let r = repeat.max(0.01);
        Some((image, Vec2::new(1.0 / r, aspect / r)))
    }

    fn white(&mut self, images: &mut Assets<Image>) -> Handle<Image> {
        self.white.get_or_insert_with(|| images.add(repeating(crate::rgba_image(1, 1, vec![255; 4])))).clone()
    }
}

/// An image that repeats both ways, filtered, with mipmaps (as the world's textures are sampled).
fn repeating(image: Image) -> Image {
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    let mut image = crate::graphics::with_mipmaps(image);
    image.sampler = crate::graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// The reader: each texture asked for, from its world's pack (the last few packs kept for the next).
fn read_textures(mut disc: neopets_data::Disc, index: neopets_data::archive::ArchiveIndex, jobs: Receiver<GroundTexture>, done: Sender<Arrived>) {
    let mut packs: VecDeque<(u32, Vec<u8>, Vec<neopets_data::resource::Chunk>)> = VecDeque::new();
    while let Ok(t) = jobs.recv() {
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if !packs.iter().any(|p| p.0 == t.pack) {
                let bytes = index.read(&mut disc, t.pack).ok()?;
                let chunks = neopets_data::resource::walk_chunks(&bytes, None).ok()?.chunks;
                packs.push_back((t.pack, bytes, chunks));
                if packs.len() > 3 {
                    packs.pop_front();
                }
            }
            let (_, bytes, chunks) = packs.iter().find(|p| p.0 == t.pack)?;
            let tex = neopets_data::model::group_texture(bytes, chunks, u16::try_from(t.group).ok()?).ok()??;
            let mut rgba = tex.image.rgba;
            for px in rgba.chunks_exact_mut(4) {
                px[3] = 255;
            }
            Some((tex.image.width, tex.image.height, rgba))
        }))
        .ok()
        .flatten();
        if done.send((t, got)).is_err() {
            return;
        }
    }
}

/// Each frame: the textures asked for sent to the reader (started on the first ask), and those read kept as images.
pub fn receive_textures(mut tex: ResMut<GroundTextures>, archive: Option<Res<crate::Archive>>, mut images: ResMut<Assets<Image>>) {
    if tex.jobs.is_none() && !tex.want.is_empty() {
        let Some(a) = archive.as_ref() else { return };
        let Ok(disc) = a.disc.reopen() else { return };
        let (send, jobs) = std::sync::mpsc::channel();
        let (done, results) = std::sync::mpsc::channel();
        let index = a.index.clone();
        std::thread::spawn(move || read_textures(disc, index, jobs, done));
        tex.jobs = Some(Mutex::new(send));
        tex.results = Some(Mutex::new(results));
    }
    let want = std::mem::take(&mut tex.want);
    if let Some(jobs) = tex.jobs.as_ref().and_then(|j| j.lock().ok()) {
        for t in want {
            let _ = jobs.send(t);
        }
    }
    let arrived: Vec<Arrived> = match tex.results.as_ref().and_then(|r| r.lock().ok()) {
        Some(r) => r.try_iter().collect(),
        None => Vec::new(),
    };
    if arrived.is_empty() {
        return;
    }
    for (t, got) in arrived {
        tex.asked.remove(&t);
        let image = got.filter(|(w, h, _)| *w > 0 && *h > 0).map(|(w, h, rgba)| {
            tex.sizes.insert(t, (w, h));
            (images.add(repeating(crate::rgba_image(w, h, rgba))), w as f32 / h as f32)
        });
        if image.is_none() {
            warn!("world {}'s ground texture {} isn't on the disc (--level-catalog texture lists them)", t.pack, t.group);
        }
        tex.done.insert(t, image);
    }
    tex.version += 1;
}

/// The layers' settings in the splat shader: the piece's corner and the scale from the ground to its weights'
/// picture (x, z, scale, half a texel), and each layer's scale to its picture (x, z) and whether it is drawn (z).
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct SplatParams {
    pub origin: Vec4,
    pub scale: [Vec4; 8],
}

/// The splat extension: the weights of layers 1 to 4 and 5 to 8 (a picture of the piece's points each, red to alpha)
/// and the layers' pictures.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Splat {
    #[uniform(100)]
    pub params: SplatParams,
    #[texture(101)]
    #[sampler(102)]
    pub weights_a: Handle<Image>,
    #[texture(103)]
    pub weights_b: Handle<Image>,
    #[texture(104)]
    #[sampler(105)]
    pub layer1: Handle<Image>,
    #[texture(106)]
    pub layer2: Handle<Image>,
    #[texture(107)]
    pub layer3: Handle<Image>,
    #[texture(108)]
    pub layer4: Handle<Image>,
    #[texture(109)]
    pub layer5: Handle<Image>,
    #[texture(110)]
    pub layer6: Handle<Image>,
    #[texture(111)]
    pub layer7: Handle<Image>,
    #[texture(112)]
    pub layer8: Handle<Image>,
}

impl Splat {
    fn set_layers(&mut self, l: [Handle<Image>; 8]) {
        let [a, b, c, d, e, f, g, h] = l;
        (self.layer1, self.layer2, self.layer3, self.layer4, self.layer5, self.layer6, self.layer7, self.layer8) = (a, b, c, d, e, f, g, h);
    }
}

pub type SplatMaterial = ExtendedMaterial<StandardMaterial, Splat>;

static SHADER: std::sync::OnceLock<Handle<Shader>> = std::sync::OnceLock::new();

impl MaterialExtension for Splat {
    fn fragment_shader() -> ShaderRef {
        SHADER.get().map_or(ShaderRef::Default, |h| ShaderRef::Handle(h.clone()))
    }
}

/// The splat shader's bindings and its mixing, put into the standard fragment shader.
const SPLAT_WGSL: &str = r#"
struct Splat {
    origin: vec4<f32>,
    scale: array<vec4<f32>, 8>,
}
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> splat: Splat;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var splat_a: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var splat_ws: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var splat_b: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var layer1: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(105) var layer_s: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var layer2: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(107) var layer3: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(108) var layer4: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(109) var layer5: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(110) var layer6: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(111) var layer7: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(112) var layer8: texture_2d<f32>;

// Each layer over what is under it by its weight here, under the same vertex colours (neopets ground textures).
fn splat_colour(p: vec2<f32>, base: vec4<f32>, tint: vec3<f32>) -> vec4<f32> {
    let wuv = (p - splat.origin.xy) * splat.origin.z + vec2<f32>(splat.origin.w);
    let a = textureSample(splat_a, splat_ws, wuv);
    let b = textureSample(splat_b, splat_ws, wuv);
    let t1 = textureSample(layer1, layer_s, p * splat.scale[0].xy).rgb;
    let t2 = textureSample(layer2, layer_s, p * splat.scale[1].xy).rgb;
    let t3 = textureSample(layer3, layer_s, p * splat.scale[2].xy).rgb;
    let t4 = textureSample(layer4, layer_s, p * splat.scale[3].xy).rgb;
    let t5 = textureSample(layer5, layer_s, p * splat.scale[4].xy).rgb;
    let t6 = textureSample(layer6, layer_s, p * splat.scale[5].xy).rgb;
    let t7 = textureSample(layer7, layer_s, p * splat.scale[6].xy).rgb;
    let t8 = textureSample(layer8, layer_s, p * splat.scale[7].xy).rgb;
    var c = base.rgb;
    c = mix(c, tint * t1, a.r * splat.scale[0].z);
    c = mix(c, tint * t2, a.g * splat.scale[1].z);
    c = mix(c, tint * t3, a.b * splat.scale[2].z);
    c = mix(c, tint * t4, a.a * splat.scale[3].z);
    c = mix(c, tint * t5, b.r * splat.scale[4].z);
    c = mix(c, tint * t6, b.g * splat.scale[5].z);
    c = mix(c, tint * t7, b.b * splat.scale[6].z);
    c = mix(c, tint * t8, b.a * splat.scale[7].z);
    return vec4<f32>(c, base.a);
}
"#;

/// The splat shader: the standard fragment shader (fast_lit.rs's) with the layers mixed into the colour (the floor's
/// material colour is white, so the vertex colours, the lamps' light, are the whole tint).
fn splat_shader() -> String {
    let s = crate::fast_lit::source();
    let s = s.replacen("#ifdef VISIBILITY_RANGE_DITHER\n#import", &format!("{SPLAT_WGSL}\n#ifdef VISIBILITY_RANGE_DITHER\n#import"), 1);
    s.replacen(
        "    var pbr_input = pbr_input_from_standard_material(in, is_front);\n",
        "    var pbr_input = pbr_input_from_standard_material(in, is_front);\n    var splat_tint = vec3<f32>(1.0);\n#ifdef VERTEX_COLORS\n    splat_tint = in.color.rgb;\n#endif\n    pbr_input.material.base_color = splat_colour(in.world_position.xz, pbr_input.material.base_color, splat_tint);\n",
        1,
    )
}

pub struct GroundTexPlugin;

impl Plugin for GroundTexPlugin {
    fn build(&self, app: &mut App) {
        let source = splat_shader();
        if !source.contains("fn splat_colour") || !source.contains("splat_colour(in.world_position") {
            warn!("ground textures: the splat shader couldn't be made; painted layers aren't drawn");
        }
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(source, "neopets/ground_splat.wgsl"));
        let _ = SHADER.set(handle);
        app.add_plugins(MaterialPlugin::<SplatMaterial>::default())
            .init_resource::<GroundTextures>()
            .add_systems(Update, (receive_textures, sync_layers.after(crate::quest_view::sync_terrain)).after(crate::step_sim));
    }
}

/// A terrain piece drawn with its layers (`SplatMaterial`).
#[derive(Component)]
pub struct Splatted;

/// How many weight points a piece's picture has each way (a piece's points and the first of the next piece's).
const WEIGHTS: u32 = (BLOCK / PAINT_CELL) as u32 + 1;

/// What the layers were last drawn from.
#[derive(Default)]
pub struct LayersBuilt {
    floor: Option<Entity>,
    /// The terrain's painted blocks (by their sharing), the layers, the textures' number and how many pieces there
    /// were: when none of these changes, nothing is done.
    key: Vec<(u32, i32, i32, usize)>,
    layers: BTreeMap<u32, Layer>,
    version: u64,
    pieces: usize,
    /// Each painted piece's material and weight pictures, and the blocks they were made from.
    mats: HashMap<(i32, i32), (Handle<SplatMaterial>, Handle<Image>, Handle<Image>, Vec<usize>)>,
}

/// The blocks a piece's weights come from (its own and the ones past its far sides, each layer), by their sharing.
fn piece_blocks(t: &neopets_sim::terrain::Terrain, cx: i32, cz: i32) -> Vec<usize> {
    let mut v = Vec::new();
    for k in t.layers.keys() {
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            v.push(t.paint_block(*k, cx + dx, cz + dz).map_or(0, |b| Arc::as_ptr(b) as usize));
        }
    }
    v
}

/// A piece's weight pictures: its points' weights of layers 1 to 4 and 5 to 8, red to alpha.
fn weight_images(t: &neopets_sim::terrain::Terrain, cx: i32, cz: i32) -> (Image, Image) {
    let per = (BLOCK / PAINT_CELL) as i32;
    let n = WEIGHTS as usize;
    let (mut a, mut b) = (vec![0u8; n * n * 4], vec![0u8; n * n * 4]);
    for &k in t.layers.keys().filter(|&&k| (1..=LAYERS).contains(&k)) {
        let (pic, slot) = if k <= 4 { (&mut a, k - 1) } else { (&mut b, k - 5) };
        for j in 0..n {
            for i in 0..n {
                let w = t.weight(k, cx * per + i as i32, cz * per + j as i32);
                pic[(j * n + i) * 4 + slot as usize] = (w * 255.0).round() as u8;
            }
        }
    }
    let make = |data: Vec<u8>| {
        let mut image = Image::new(Extent3d { width: WEIGHTS, height: WEIGHTS, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::default());
        image.sampler = bevy::image::ImageSampler::linear();
        image
    };
    (make(a), make(b))
}

/// Each frame: a user's sculpted world's terrain pieces with paint on them drawn with their layers (a piece whose
/// weights changed gets new weight pictures; one with none left, the floor's material again).
#[allow(clippy::too_many_arguments)]
pub fn sync_layers(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    floors: Query<(Entity, &MeshMaterial3d<StandardMaterial>), With<FloorMesh>>,
    chunks: Query<(Entity, &TerrainChunk, Has<Splatted>)>,
    materials: Res<Assets<StandardMaterial>>,
    mut splats: ResMut<Assets<SplatMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut tex: ResMut<GroundTextures>,
    mut built: Local<LayersBuilt>,
    mut changed: MessageReader<AssetEvent<StandardMaterial>>,
) {
    let terrain = play.as_ref().and_then(|p| p.play.world.flat_land()).and_then(|l| l.terrain);
    let floor = floors.iter().next();
    let (Some(t), Some((floor, floor_mat))) = (terrain, floor) else {
        if built.floor.is_some() {
            *built = LayersBuilt::default();
        }
        return;
    };
    if built.floor != Some(floor) {
        *built = LayersBuilt { floor: Some(floor), ..default() };
    }
    // The floor's material changed (graphics.rs sets the lighting in place): its copies follow.
    if changed.read().any(|e| matches!(e, AssetEvent::Modified { id } if *id == floor_mat.0.id())) {
        if let Some(base) = materials.get(&floor_mat.0) {
            for (m, ..) in built.mats.values() {
                if let Some(mut s) = splats.get_mut(m) {
                    s.base = base.clone();
                }
            }
        }
    }
    let key: Vec<(u32, i32, i32, usize)> = t.painted().map(|(k, x, z)| (k, x, z, t.paint_block(k, x, z).map_or(0, |b| Arc::as_ptr(b) as usize))).collect();
    let pieces = chunks.iter().count();
    if key == built.key && t.layers == built.layers && tex.version == built.version && pieces == built.pieces {
        return;
    }
    // The layers' pictures (those not read yet aren't drawn until they are).
    let white = tex.white(&mut images);
    let mut params = SplatParams { origin: Vec4::ZERO, scale: [Vec4::ZERO; 8] };
    let mut pictures: [Handle<Image>; 8] = std::array::from_fn(|_| white.clone());
    for (&k, l) in t.layers.iter().filter(|(k, _)| (1..=LAYERS).contains(*k)) {
        if let Some((image, scale)) = tex.picture(l.look, l.texture, l.repeat, &mut images) {
            pictures[k as usize - 1] = image;
            params.scale[k as usize - 1] = Vec4::new(scale.x, scale.y, 1.0, 0.0);
        }
    }
    let layers_changed = t.layers != built.layers || tex.version != built.version;
    let base = materials.get(&floor_mat.0).cloned().unwrap_or_default();
    let painted: HashSet<(i32, i32)> = t.painted().filter(|(k, _, _)| t.layers.contains_key(k)).flat_map(|(_, x, z)| [(x, z), (x - 1, z), (x, z - 1), (x - 1, z - 1)]).collect();
    for (e, c, splatted) in &chunks {
        let (cx, cz) = (c.0, c.1);
        if !painted.contains(&(cx, cz)) {
            if splatted {
                commands.entity(e).remove::<(MeshMaterial3d<SplatMaterial>, Splatted)>().insert(MeshMaterial3d(floor_mat.0.clone()));
            }
            built.mats.remove(&(cx, cz));
            continue;
        }
        let from = piece_blocks(t, cx, cz);
        let origin = Vec4::new(cx as f32 * BLOCK, cz as f32 * BLOCK, 1.0 / (PAINT_CELL * WEIGHTS as f32), 0.5 / WEIGHTS as f32);
        match built.mats.get_mut(&(cx, cz)) {
            Some((m, wa, wb, was)) => {
                let fresh = *was != from;
                if fresh {
                    let (a, b) = weight_images(t, cx, cz);
                    if let Some(mut i) = images.get_mut(&*wa) {
                        *i = a;
                    }
                    if let Some(mut i) = images.get_mut(&*wb) {
                        *i = b;
                    }
                    *was = from;
                }
                // Touched so its pictures are bound again.
                if fresh || layers_changed {
                    if let Some(mut s) = splats.get_mut(&*m) {
                        s.extension.params = SplatParams { origin, ..params };
                        s.extension.set_layers(pictures.clone());
                    }
                }
                if !splatted {
                    commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert((MeshMaterial3d(m.clone()), Splatted));
                }
            }
            None => {
                let (a, b) = weight_images(t, cx, cz);
                let (wa, wb) = (images.add(a), images.add(b));
                let mut ext = Splat { params: SplatParams { origin, ..params }, weights_a: wa.clone(), weights_b: wb.clone(), layer1: white.clone(), layer2: white.clone(), layer3: white.clone(), layer4: white.clone(), layer5: white.clone(), layer6: white.clone(), layer7: white.clone(), layer8: white.clone() };
                ext.set_layers(pictures.clone());
                let m = splats.add(SplatMaterial { base: base.clone(), extension: ext });
                commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert((MeshMaterial3d(m.clone()), Splatted));
                built.mats.insert((cx, cz), (m, wa, wb, from));
            }
        }
    }
    built.key = key;
    built.layers = t.layers.clone();
    built.version = tex.version;
    built.pieces = pieces;
}
