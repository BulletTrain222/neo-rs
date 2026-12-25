//! Character shadow volumes on screen (SPEC-0046 Character shadow volumes, steps 7 and 8). The
//! original counts each volume polygon in front of a surface as +8 (its outward side toward the
//! camera) or -8 in a buffer and darkens the frame by 8 where the count is positive. Here the
//! two signs are drawn straight onto the frame after the opaque scene, depth-tested and without
//! depth writes, as multiplies on the float (HDR) picture: a +8 polygon multiplies by f and a -8
//! polygon by 1/f, so a surface behind both walls of a volume is unchanged and one inside it is
//! darkened by f (for a camera outside the volumes, the usual case; overlapping volumes darken
//! more where the original's count would stay 1). The multiply keeps hues where the original's
//! fixed drop does not; f is the Display page's choice: Original matches the drop of 8 of 255
//! at mid grey, Strong is this build's.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;
use std::sync::OnceLock;

static SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The shadow factor of the volumes (linear colour): Original is a drop of 8 of 255 at mid grey
/// (128 to 120 in display values; SPEC-0046 step 8). Detailed (2) draws no volumes: the sun's
/// shadow map gives the characters' own shapes instead.
const FACTORS: [f32; 3] = [1.0, 0.87, 1.0];

pub struct ShadowPlugin;

impl Plugin for ShadowPlugin {
    fn build(&self, app: &mut App) {
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(WGSL, "neopets/shadow_volume.wgsl"));
        let _ = SHADER.set(handle);
        app.add_plugins((MaterialPlugin::<ShadowSubtract>::default(), MaterialPlugin::<ShadowAdd>::default()));
        // The sun's shadow map: 4096 texels a cascade (Bevy's default 2048 left the characters'
        // shadows soft and faint).
        app.insert_resource(bevy::light::DirectionalLightShadowMap { size: 4096 });
        app.add_systems(Update, apply_quality);
        app.add_systems(PostUpdate, extend_cascades.after(bevy::light::SimulationLightSystems::UpdateDirectionalLightCascades).before(bevy::light::SimulationLightSystems::UpdateLightFrusta));
    }
}

/// The frame times the fragment's colour.
fn blend() -> BlendState {
    BlendState {
        color: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::Src, operation: BlendOperation::Add },
        alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
    }
}

macro_rules! volume_material {
    ($name:ident) => {
        #[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
        pub struct $name {
            #[uniform(0)]
            pub amount: Vec4,
        }

        impl Material for $name {
            fn fragment_shader() -> ShaderRef {
                SHADER.get().map_or(ShaderRef::Default, |h| ShaderRef::Handle(h.clone()))
            }

            fn alpha_mode(&self) -> AlphaMode {
                AlphaMode::Blend
            }

            fn enable_prepass() -> bool {
                false
            }

            fn enable_shadows() -> bool {
                false
            }

            fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
                descriptor.primitive.cull_mode = None;
                if let Some(depth) = descriptor.depth_stencil.as_mut() {
                    depth.depth_write_enabled = Some(false);
                }
                if let Some(target) = descriptor.fragment.as_mut().and_then(|f| f.targets.get_mut(0)).and_then(|t| t.as_mut()) {
                    target.blend = Some(blend());
                }
                Ok(())
            }
        }
    };
}

volume_material!(ShadowSubtract);
volume_material!(ShadowAdd);

/// The two volume meshes (the +8 and the -8 polygons).
#[derive(Component)]
pub struct VolumeMesh(bool);

/// One degenerate triangle: Bevy's mesh allocator skips a mesh of no vertices but still copies its
/// data, and logs "Use-after-free" for it.
fn empty_mesh() -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3])
}

/// Each frame: the hero's shadow volume rebuilt into the two meshes, at the Display page's
/// strength (hidden when Off or outside play).
#[allow(clippy::too_many_arguments)]
pub fn sync_shadows(
    mut commands: Commands,
    state: Option<Res<crate::PlayState>>,
    settings: Res<crate::display::DisplaySettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut subtract: ResMut<Assets<ShadowSubtract>>,
    mut add: ResMut<Assets<ShadowAdd>>,
    mut parts: Query<(&VolumeMesh, &Mesh3d, &mut Visibility)>,
    mut made: Local<Option<(Handle<ShadowSubtract>, Handle<ShadowAdd>)>>,
    mut stamp: Local<Option<(u64, usize)>>,
    mut anchor: Local<Option<Handle<Mesh>>>,
) {
    let _span = crate::perf::span("sync_shadows");
    // A position-only mesh that never changes, so the volumes' GPU buffers are not destroyed
    // and made anew each time both volumes are rebuilt (see effect_view's anchor).
    if anchor.is_none() {
        *anchor = Some(meshes.add(empty_mesh()));
    }
    let f = FACTORS[settings.char_shadows.min(FACTORS.len() - 1)];
    let (down, up) = (Vec4::splat(f), Vec4::splat(1.0 / f));
    let Some(state) = state else { return };
    if made.is_none() {
        let s = subtract.add(ShadowSubtract { amount: down });
        let a = add.add(ShadowAdd { amount: up });
        commands.spawn((Mesh3d(meshes.add(empty_mesh())), MeshMaterial3d(s.clone()), Transform::IDENTITY, Visibility::Hidden, VolumeMesh(true)));
        commands.spawn((Mesh3d(meshes.add(empty_mesh())), MeshMaterial3d(a.clone()), Transform::IDENTITY, Visibility::Hidden, VolumeMesh(false)));
        *made = Some((s, a));
        return;
    }
    if let Some((s, a)) = made.as_ref() {
        if subtract.get(s).is_some_and(|m| m.amount != down) {
            if let Some(mut m) = subtract.get_mut(s) {
                m.amount = down;
            }
        }
        if add.get(a).is_some_and(|m| m.amount != up) {
            if let Some(mut m) = add.get_mut(a) {
                m.amount = up;
            }
        }
    }
    // Performance: the volumes are built again only when a game tick has run or the setting
    // changed (the hero and the light move only on ticks).
    let now = (state.play.ticks, settings.char_shadows);
    if std::mem::replace(&mut *stamp, Some(now)) == Some(now) {
        return;
    }
    let on = f < 1.0;
    let v = if on { state.play.shadow_volume() } else { Default::default() };
    for (part, mesh, mut vis) in &mut parts {
        let tris = if part.0 { &v.toward } else { &v.away };
        let show = on && !tris.is_empty();
        let want = if show { Visibility::Visible } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        if !show {
            continue;
        }
        if let Some(mut m) = meshes.get_mut(&mesh.0) {
            let mut positions: Vec<[f32; 3]> = tris.iter().flatten().copied().collect();
            if positions.is_empty() {
                positions = vec![[0.0; 3]; 3];
            }
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        }
    }
}

/// The sun (this build's option): a directional light with shadow maps, on while World shadows
/// is on or Character shadows is Detailed, from the world's brightest directional light
/// (`Play::sun_direction`). It exists only while it shines: indoors or with both settings off it
/// is despawned, and a fresh one is spawned when it shines again. Before, it was hidden and shown
/// again, and after that the world's still meshes cast no more shadows (only moving ones, such as
/// the hero, were drawn into its shadow maps again): every shadow of the farm was gone after a
/// visit to the house (the user's report of 2026-11-27).
#[derive(Component)]
pub struct Sun;

pub fn sync_sun(mut commands: Commands, state: Option<Res<crate::PlayState>>, settings: Res<crate::display::DisplaySettings>, mut suns: Query<(Entity, &mut Transform), With<Sun>>) {
    let _span = crate::perf::span("sync_sun");
    // Indoors there is no sun (user's reports 7, 17 and 19).
    let on = (settings.world_shadows || settings.char_shadows == 2) && state.as_ref().is_some_and(|s| !s.play.indoors());
    if !on {
        for (e, _) in &suns {
            commands.entity(e).despawn();
        }
        return;
    }
    // NEOPETS_SUN_DIR="x,y,z": the sun's direction instead of the world's (diagnostic).
    let forced = crate::envs::var("NEOPETS_SUN_DIR").ok().and_then(|v| {
        let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (n.len() == 3).then(|| [n[0], n[1], n[2]])
    });
    let dir = forced.unwrap_or_else(|| state.as_ref().map_or([0.35, -1.0, 0.25], |s| s.play.sun_direction()));
    let d = tilted(Vec3::from(dir).normalize_or(Vec3::NEG_Y), forced.is_some());
    let target = Transform::default().looking_to(d, if d.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y });
    if suns.is_empty() {
        commands.spawn((
            // Smaller biases than Bevy's (0.02 depth, 1.8 normal texels) keep a character's
            // shadow at its feet with the finer map.
            DirectionalLight { illuminance: crate::graphics::sun_illuminance(), shadow_maps_enabled: crate::envs::var_os("NEOPETS_SUN_NOSHADOW").is_none(), shadow_depth_bias: 0.01, shadow_normal_bias: 0.9, ..default() },
            bevy::light::CascadeShadowConfigBuilder { num_cascades: 3, maximum_distance: 200.0, first_cascade_far_bound: 20.0, ..default() }.build(),
            target,
            Visibility::Visible,
            Sun,
        ));
        return;
    }
    for (_, mut t) in &mut suns {
        if t.rotation.dot(target.rotation).abs() < 0.99999 {
            t.rotation = target.rotation;
        }
    }
}

/// The sun at most SUN_HIGH degrees above the horizon, keeping the world light's compass
/// direction (or a default one when it points straight down). A world light nearly overhead (696:
/// y -0.99) laid every upright thing's shadow at its own foot, so flag poles and trunks cast
/// none to see (user report 133; the user chose a lower sun). NEOPETS_SUN_DIR is taken as given.
fn tilted(d: Vec3, as_given: bool) -> Vec3 {
    if as_given || crate::envs::var_os("NEOPETS_SUN_OVERHEAD").is_some() {
        return d;
    }
    let flat = Vec2::new(d.x, d.z);
    let across = if flat.length() > 1e-3 { flat.normalize() } else { Vec2::new(0.35, 0.25).normalize() };
    let high = (-d.y).clamp(-1.0, 1.0).asin().min(SUN_HIGH.to_radians());
    let (s, c) = high.sin_cos();
    Vec3::new(across.x * c, -s, across.y * c)
}

/// The sun's highest elevation, in degrees.
const SUN_HIGH: f32 = 55.0;

/// A mesh this module took out of the shadow casters (so the dome's own setting is left alone).
#[derive(Component)]
pub struct CasterOff;

/// How far each cascade's culling box reaches back toward the sun, in world units.
const CASTER_REACH: f32 = 500.0;

/// NEOPETS_SUN="size,cascades,distance,reach": the sun's shadow map size, cascade count,
/// shadow distance and caster reach, over the Shadow quality setting (diagnostic).
fn sun_override() -> Option<(f32, f32, f32, f32)> {
    static T: std::sync::OnceLock<Option<(f32, f32, f32, f32)>> = std::sync::OnceLock::new();
    *T.get_or_init(|| {
        let v = crate::envs::var("NEOPETS_SUN").ok()?;
        let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        match n[..] {
            [a, b, c, d] => Some((a, b, c, d)),
            _ => None,
        }
    })
}

/// The Shadow quality levels set the sharpness: each cascade's map size and the most cascades.
/// High is the 4096 map that keeps the characters' shadows crisp; Medium halves the map; Low quarters it; Very Low halves that again with one cascade.
fn quality(level: usize) -> (f32, usize) {
    match level {
        0 => (512.0, 1),
        1 => (1024.0, 2),
        2 => (2048.0, 3),
        _ => (4096.0, 3),
    }
}

/// The cascades the Shadow distance setting needs: one layer to 50 units, two to 150, three past
/// that, each capped by the quality level.
fn cascades_for(distance: f32, most: usize) -> usize {
    (if distance <= 50.0 { 1 } else if distance <= 150.0 { 2 } else { 3 }).min(most)
}

/// The Shadow quality setting, applied to the shadow map and the sun's cascades when it
/// changes (and once the sun exists).
fn apply_quality(
    settings: Res<crate::display::DisplaySettings>,
    state: Option<Res<crate::PlayState>>,
    mut map: ResMut<bevy::light::DirectionalLightShadowMap>,
    mut suns: Query<(Entity, &mut bevy::light::CascadeShadowConfig), With<Sun>>,
    mut filters: Query<&mut bevy::light::ShadowFilteringMethod, With<Camera3d>>,
    mut last: Local<Option<(usize, usize, bool, Entity)>>,
) {
    let chars = characters_only(&settings, state.as_deref());
    // (The sun is spawned afresh each time it shines again, so a new one takes the settings too.)
    let Some(sun) = suns.iter().next().map(|s| s.0) else { return };
    let key = (settings.shadow_quality, settings.shadow_distance, chars, sun);
    if *last == Some(key) {
        return;
    }
    *last = Some(key);
    let (size, most) = quality(key.0);
    let distance = crate::display::SHADOW_DISTANCES[key.1];
    // Only the characters cast (Detailed character shadows without World shadows, or a roofed
    // world): one cascade to at most CHARACTER_REACH holds every shadow worth seeing, where
    // three cascades to the full distance cost about 1 ms a frame more at 1920 x 1080
    // (performance pass of 2026-11-12).
    let (cascades, distance) = if chars { (1, distance.min(CHARACTER_REACH)) } else { (cascades_for(distance, most), distance) };
    let (size, cascades, distance) = sun_override().map_or((size, cascades, distance), |t| (t.0, t.1 as usize, t.2));
    if map.size != size as usize {
        map.size = size as usize;
    }
    for (_, mut c) in &mut suns {
        // A smaller overlap samples two cascades on fewer pixels.
        *c = bevy::light::CascadeShadowConfigBuilder { num_cascades: cascades, maximum_distance: distance, first_cascade_far_bound: (0.15 * distance).max(10.0), overlap_proportion: 0.1, ..default() }.build();
    }
    // The soft filter at every level: the 2x2 filter below High drew stripes and blocks on steep
    // surfaces such as cliffs, whatever the bias (user's F8 views 8 and 9 in pack 934).
    // With only the characters casting, no surface shadows itself, so the stripes cannot form
    // and the cheaper hardware 2x2 filter is used.
    if crate::envs::var_os("NEOPETS_SHADOW_FILTER").is_none() {
        let method = if chars { bevy::light::ShadowFilteringMethod::Hardware2x2 } else { bevy::light::ShadowFilteringMethod::Gaussian };
        for mut f in &mut filters {
            if *f != method {
                *f = method;
            }
        }
    }
}

/// Bevy fits each cascade's depth range to its slice of the camera's view, so a caster between
/// the sun and that range (a tall tree beside the path) was cut from the near cascade: the
/// ground close to the camera came out lit inside the tree's shadow, a wedge with straight edges
/// at the cascade's bounds. Each cascade's depth range is extended CASTER_REACH toward the sun:
/// the orthographic depth row is remade so the near side sits CASTER_REACH further out, and the
/// view-projection follows it (the culling box is built from it afterwards).
fn extend_cascades(mut lights: Query<&mut bevy::light::Cascades>) {
    for mut c in &mut lights {
        for cascades in c.cascades.values_mut() {
            for k in cascades.iter_mut() {
                let p = k.clip_from_cascade;
                let r = p.z_axis.z;
                if r <= 0.0 || p.w_axis.z != 1.0 {
                    continue;
                }
                let cascade_from_world = p.inverse() * k.clip_from_world;
                let reach = sun_override().map_or(CASTER_REACH, |t| t.3);
                let r2 = 1.0 / (1.0 / r + reach);
                let mut q = p;
                q.z_axis.z = r2;
                q.w_axis.z = 1.0 - r2 * reach;
                k.clip_from_cascade = q;
                k.clip_from_world = q * cascade_from_world;
            }
        }
    }
}

/// A blended mesh that its vertex colours make mostly see-through (every vertex alpha below
/// 0.5: fades, glows and dark decal quads) never casts: Bevy's shadow pass cuts out by the
/// texture's alpha only, so such a quad would cast a solid rectangle.
#[derive(Component)]
pub struct FaintCaster;

/// Marks the new faint blended meshes (`FaintCaster`, NotShadowCaster).
#[allow(clippy::type_complexity)]
pub fn mark_faint(
    mut commands: Commands,
    meshes: Res<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    added: Query<(Entity, &Mesh3d, &MeshMaterial3d<StandardMaterial>), (Or<(Added<Mesh3d>, Changed<MeshMaterial3d<StandardMaterial>>)>, Without<FaintCaster>)>,
) {
    let _span = crate::perf::span("mark_faint");
    for (e, mesh, material) in &added {
        let Some(m) = materials.get(&material.0) else { continue };
        if matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) {
            continue;
        }
        let Some(mesh) = meshes.get(&mesh.0) else { continue };
        let faint = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(bevy::mesh::VertexAttributeValues::Float32x4(c)) => !c.is_empty() && c.iter().all(|v| v[3] * m.base_color.alpha() < 0.5),
            _ => m.base_color.alpha() < 0.5,
        };
        if faint {
            commands.entity(e).try_insert((FaintCaster, bevy::light::NotShadowCaster));
        }
    }
}

/// How far the sun's one cascade reaches while only the characters cast.
const CHARACTER_REACH: f32 = 100.0;

/// Whether only the characters cast: World shadows off, or a roofed world. The night swamp 722 is
/// treated the same way by the user's choice: its canopy's shadows left it too dark (user report
/// 141). Pack 1184 and its
/// neighbour are roofed by their canopy like an interior (user's report 16). Other worlds under
/// a canopy are not listed: none has been reported or measured.
fn characters_only(settings: &crate::display::DisplaySettings, state: Option<&crate::PlayState>) -> bool {
    let indoors = state.is_some_and(|s| s.play.indoors() || matches!(s.play.world.pack, 1184 | 1225 | 722));
    !settings.world_shadows || indoors
}

/// The heroes take no sun shadows on their bodies (the user's reports 180 and 191: the world's
/// shadows on the townsfolk and the player looked off): each new mesh under player 1's hero,
/// another player's hero (co-op) or a held weapon or shield is marked NotShadowReceiver. They
/// still cast their own (Character shadows). The townsfolk are marked as they spawn.
#[allow(clippy::type_complexity)]
pub fn heroes_unshadowed(
    mut commands: Commands,
    added: Query<Entity, (Added<Mesh3d>, Without<bevy::light::NotShadowReceiver>)>,
    parents: Query<&ChildOf>,
    roots: Query<(), Or<(With<crate::HeroRoot>, With<crate::coop::OtherHero>, With<crate::HeroItemRoot>)>>,
) {
    for e in &added {
        if std::iter::successors(Some(e), |&x| parents.get(x).ok().map(|p| p.parent())).any(|x| roots.contains(x)) {
            commands.entity(e).try_insert(bevy::light::NotShadowReceiver);
        }
    }
}

/// With Character shadows Detailed and World shadows off, only the characters (the hero, the
/// world's characters, their items and attachments) cast: every other mesh is marked
/// NotShadowCaster; with World shadows on the marks come off again. In an interior only the characters cast whatever the
/// setting: the sun comes from above the roof, which would put the whole room in shadow (user's report 7).
#[allow(clippy::type_complexity)]
pub fn sync_casters(
    mut commands: Commands,
    settings: Res<crate::display::DisplaySettings>,
    state: Option<Res<crate::PlayState>>,
    meshes: Query<(Entity, Has<CasterOff>, Has<bevy::light::NotShadowCaster>), With<Mesh3d>>,
    added: Query<(), Added<Mesh3d>>,
    parents: Query<&ChildOf>,
    roots: Query<(), Or<(With<crate::HeroRoot>, With<crate::CharacterRoot>, With<crate::AttachmentRoot>, With<crate::HeroItemRoot>)>>,
    mut last: Local<Option<bool>>,
    faint: Query<(), With<FaintCaster>>,
) {
    let _span = crate::perf::span("sync_casters");
    let characters_only = characters_only(&settings, state.as_deref());
    if *last == Some(characters_only) && added.is_empty() {
        return;
    }
    *last = Some(characters_only);
    for (e, managed, off) in &meshes {
        let character = std::iter::successors(Some(e), |&x| parents.get(x).ok().map(|p| p.parent())).any(|x| roots.contains(x));
        let want_off = characters_only && !character;
        if want_off && !off {
            commands.entity(e).try_insert((bevy::light::NotShadowCaster, CasterOff));
        } else if !want_off && managed && !faint.contains(e) {
            commands.entity(e).try_remove::<(bevy::light::NotShadowCaster, CasterOff)>();
        }
    }
}

const WGSL: &str = r#"
#import bevy_pbr::forward_io::VertexOutput

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> amount: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(amount.rgb, 1.0);
}
"#;
