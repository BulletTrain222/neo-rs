//! Graphics options (a feature of this build; the original draws none of this): anti-aliasing,
//! sharper textures at a distance (mipmaps with anisotropic filtering), soft bloom, colour
//! grading and ambient occlusion, chosen on the Options menu's Display page.
//!
//! The game's surfaces are unlit (their lighting is baked into vertex colours). Ambient
//! occlusion needs lit surfaces, so while it is on the solid surfaces turn lit under an even
//! ambient light set so the lit colour equals the unlit one: with roughness 1, no reflectance
//! and no metal, Bevy's ambient term is base colour x 0.4524 - 0.0024 (its F_AB at roughness 1 is
//! independent of the view angle), times the light and the camera exposure. The occlusion
//! then darkens creases and corners only.
//!
//! Colour grading runs where the 3D picture is drawn into the window (`SceneGrade`), so the
//! original colours are untouched when it is off.

use bevy::anti_alias::fxaa::Fxaa;
use bevy::anti_alias::smaa::Smaa;
use bevy::asset::AssetEvent;
use bevy::camera::Hdr;
use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::AmbientLight;
use bevy::pbr::ScreenSpaceAmbientOcclusion;
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::render::view::Msaa;
use bevy::shader::ShaderRef;
use bevy::ui_render::prelude::{UiMaterial, UiMaterialPlugin};
use std::collections::HashSet;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::display::DisplaySettings;

pub const AA: [&str; 4] = ["Off", "MSAA 4x", "SMAA", "FXAA"];
pub const BLOOM: [&str; 3] = ["Off", "Soft", "Strong"];
pub const COLOUR: [&str; 3] = ["Original", "Vivid", "Rich"];

/// Whether new world textures sample their mipmaps with anisotropic filtering (else only the
/// full-size level, as the original).
static SHARP: AtomicBool = AtomicBool::new(true);
static GRADE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The camera exposure Bevy gives a 3D camera (EV100 9.7) and the ambient term's scale at
/// roughness 1: the ambient brightness that makes a lit surface match its unlit colour.
fn matched_ambient() -> f32 {
    1.0 / (0.4524 * exposure())
}

fn exposure() -> f32 {
    1.0 / (1.2 * 2f32.powf(9.7))
}

/// World shadows (this build's option): the share of a lit surface's brightness that comes from
/// the sun, and so the most a shadow takes away; the ambient light keeps the rest.
pub const SUN_SHARE: f32 = 0.45;

/// The sun's illuminance that adds SUN_SHARE of a surface's matched colour where it faces the
/// sun straight on (a rough diffuse surface: albedo / pi x illuminance x exposure).
pub fn sun_illuminance() -> f32 {
    SUN_SHARE * std::f32::consts::PI / exposure()
}

/// The ambient brightness while lit: the full matched one, less the sun's share with world
/// shadows on.
fn ambient(settings: &DisplaySettings, indoors: bool) -> f32 {
    matched_ambient() * if sun_on(settings) && !indoors { 1.0 - SUN_SHARE } else { 1.0 }
}

/// Whether the shadow sun shines: World shadows, or Character shadows Detailed.
pub fn sun_on(settings: &DisplaySettings) -> bool {
    settings.world_shadows || settings.char_shadows == 2
}

pub struct GraphicsPlugin;

impl Plugin for GraphicsPlugin {
    fn build(&self, app: &mut App) {
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(GRADE_WGSL, "neopets/scene_grade.wgsl"));
        let _ = GRADE_SHADER.set(handle);
        app.add_plugins(UiMaterialPlugin::<SceneGrade>::default()).add_systems(Update, (apply_camera, apply_materials, apply_textures, apply_grade, apply_clear));
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct GradeUniform {
    /// Saturation, contrast, warmth, vibrance.
    pub a: Vec4,
    /// Vignette, the render scale (source texels per window pixel), the world's brightness lift
    /// (0 or 1: none), grade on (above 0.5).
    pub b: Vec4,
    /// An ungated atmosphere zone's tint (SPEC-0046 step 10, draw 2): vector B's RGB (0 to 1,
    /// display space) and its weight alpha_B / 128 (0: none).
    pub tint: Vec4,
}

/// The 3D picture drawn into the window, with the colour grade.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SceneGrade {
    #[uniform(0)]
    pub grade: GradeUniform,
    #[texture(1)]
    #[sampler(2)]
    pub image: Handle<Image>,
}

impl UiMaterial for SceneGrade {
    fn fragment_shader() -> ShaderRef {
        GRADE_SHADER.get().map_or(ShaderRef::Default, |h| ShaderRef::Handle(h.clone()))
    }
}

pub fn grade_uniform(colour: usize, scale: f32) -> GradeUniform {
    let mut g = match colour {
        1 => GradeUniform { a: Vec4::new(1.10, 1.06, 0.0, 0.25), b: Vec4::new(0.10, 0.0, 0.0, 1.0), tint: Vec4::ZERO },
        2 => GradeUniform { a: Vec4::new(1.18, 1.10, 0.015, 0.30), b: Vec4::new(0.18, 0.0, 0.0, 1.0), tint: Vec4::ZERO },
        _ => GradeUniform::default(),
    };
    g.b.y = scale;
    g
}

const GRADE_WGSL: &str = r#"
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Grade {
    a: vec4<f32>,
    b: vec4<f32>,
    tint: vec4<f32>,
}

@group(1) @binding(0) var<uniform> grade: Grade;
@group(1) @binding(1) var scene: texture_2d<f32>;
@group(1) @binding(2) var scene_sampler: sampler;

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

// Above a render scale of 1 each window pixel covers several scene texels: average a grid of
// samples over that footprint (a box filter), so the drawn detail is kept rather than one texel
// picked per pixel, which shimmers and flickers as the camera moves.
fn scene_at(uv: vec2<f32>) -> vec4<f32> {
    let r = grade.b.y;
    if r <= 1.01 {
        return textureSample(scene, scene_sampler, uv);
    }
    let texel = 1.0 / vec2<f32>(textureDimensions(scene));
    let n = i32(clamp(ceil(r), 2.0, 3.0));
    var sum = vec4<f32>(0.0);
    for (var j = 0; j < n; j++) {
        for (var i = 0; i < n; i++) {
            let o = (vec2<f32>(f32(i), f32(j)) + 0.5) / f32(n) - 0.5;
            sum += textureSampleLevel(scene, scene_sampler, uv + o * r * texel, 0.0);
        }
    }
    return sum / f32(n * n);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    var s = scene_at(in.uv);
    // The world's brightness lift (`world_lift`): a soft curve in display space that raises the
    // dark and middle tones and keeps white white.
    let lift = grade.b.z;
    if lift > 1.001 {
        let d = to_srgb(s.rgb);
        s = vec4<f32>(to_linear(d * lift / (vec3<f32>(1.0) + (lift - 1.0) * d)), s.a);
    }
    // SPEC-0046 step 10, draw 2, for an ungated atmosphere zone: vector B's RGB over the 3D
    // picture with the weight alpha_B / 128, blended in the display's gamma space as the GS
    // blends its frame bytes (user report 216: the same weight blended in linear light, as the
    // UI overlay did, lifted a dark room's shadows into a grey haze).
    if grade.tint.w > 0.0 {
        let d = to_srgb(s.rgb);
        s = vec4<f32>(to_linear(d + (grade.tint.rgb - d) * grade.tint.w), s.a);
    }
    if grade.b.w < 0.5 {
        return vec4<f32>(s.rgb, 1.0);
    }
    var c = to_srgb(s.rgb);
    let luma = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    // Saturation, lifted more for dull colours (vibrance).
    let sat = max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b));
    c = mix(vec3<f32>(luma), c, grade.a.x * (1.0 + grade.a.w * (1.0 - sat)) - grade.a.w * (1.0 - sat) * 0.5);
    // Contrast about mid grey, then warmth.
    c = (c - vec3<f32>(0.5)) * grade.a.y + vec3<f32>(0.5);
    c = c + vec3<f32>(grade.a.z, 0.0, -grade.a.z);
    // A soft vignette.
    let d = distance(in.uv, vec2<f32>(0.5));
    c = c * (1.0 - grade.b.x * smoothstep(0.4, 0.85, d));
    return vec4<f32>(to_linear(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}
"#;

/// The camera's anti-aliasing, bloom and ambient occlusion from the settings.
/// The ambient occlusion quality: Medium (8 samples a pixel), about 1.4 ms cheaper than Bevy's
/// default High at 1920 x 1080 and alike to the eye; NEOPETS_SSAO=low|medium|high|ultra
/// chooses another (diagnostic).
fn ssao_quality() -> bevy::pbr::ScreenSpaceAmbientOcclusionQualityLevel {
    use bevy::pbr::ScreenSpaceAmbientOcclusionQualityLevel as Q;
    match std::env::var("NEOPETS_SSAO").ok().as_deref() {
        Some("low") => Q::Low,
        Some("medium") => Q::Medium,
        Some("ultra") => Q::Ultra,
        Some("high") => Q::High,
        _ => Q::Medium,
    }
}

fn apply_camera(mut commands: Commands, settings: Res<DisplaySettings>, state: Option<Res<crate::PlayState>>, cameras: Query<Entity, (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>, mut last: Local<Option<(usize, usize, bool, usize, bool, bool, bool, bool, bool)>>) {
    let indoors = state.as_ref().is_some_and(|s| s.play.indoors());
    // Split screen (coop.rs): player 1's camera draws into part of the picture (a viewport), and
    // Bevy's ambient occlusion then lays a faded copy of the whole view over its top-left (the
    // user's report). While split, the occlusion pass pauses for every player's view (the views
    // match, and two to four views cost less); the lighting is otherwise as with it on.
    let split = state.as_ref().is_some_and(|s| crate::coop::on_screen(&s.play) > 1);
    let key = (settings.aa, settings.bloom, settings.ao, cameras.iter().count(), settings.char_shadows == 1, sun_on(&settings), indoors, settings.world_shadows, split);
    if *last == Some(key) {
        return;
    }
    *last = Some(key);
    for e in &cameras {
        let mut c = commands.entity(e);
        // Ambient occlusion reads a single-sampled depth and normal prepass, so MSAA gives way
        // to SMAA while it is on.
        let aa = if settings.ao && settings.aa == 1 { 2 } else { settings.aa };
        c.insert(if aa == 1 { Msaa::Sample4 } else { Msaa::Off });
        c.remove::<(Smaa, Fxaa)>();
        match aa {
            2 => {
                c.insert(Smaa::default());
            }
            3 => {
                c.insert(Fxaa::default());
            }
            _ => {}
        }
        if settings.bloom > 0 {
            let (intensity, threshold) = if settings.bloom == 2 { (0.22, 0.55) } else { (0.10, 0.7) };
            c.insert((Hdr, Bloom { intensity, prefilter: BloomPrefilter { threshold, threshold_softness: 0.4 }, composite_mode: BloomCompositeMode::Additive, ..Bloom::NATURAL }));
        } else if settings.char_shadows == 1 {
            // The shadow volumes multiply the picture up and down again (shadow_view.rs), which
            // needs the float picture.
            c.remove::<Bloom>();
            c.insert(Hdr);
        } else {
            c.remove::<(Bloom, Hdr)>();
        }
        // NEOPETS_GFX_LIT_ONLY: the lit surfaces without the occlusion pass (diagnostic, to
        // check the matched colours against the unlit ones).
        if settings.ao && (split || std::env::var_os("NEOPETS_GFX_LIT_ONLY").is_some()) {
            c.remove::<(ScreenSpaceAmbientOcclusion, DepthPrepass, NormalPrepass)>();
            c.insert(AmbientLight { color: Color::WHITE, brightness: ambient(&settings, indoors), affects_lightmapped_meshes: true });
        } else if settings.ao {
            c.insert((ScreenSpaceAmbientOcclusion { quality_level: ssao_quality(), ..default() }, AmbientLight { color: Color::WHITE, brightness: ambient(&settings, indoors), affects_lightmapped_meshes: true }));
        } else if sun_on(&settings) {
            c.remove::<(ScreenSpaceAmbientOcclusion, NormalPrepass)>();
            c.insert(AmbientLight { color: Color::WHITE, brightness: ambient(&settings, indoors), affects_lightmapped_meshes: true });
            // A depth prepass only with World shadows: then every surface is lit and shadowed, and
            // drawing the depth first lets each pixel be shaded once (0.2 to 1.2 ms a frame faster at
            // 1920 x 1080 on Vulkan, performance pass of 2026-11-12). With only the characters
            // casting it cost more than it saved (about 1 ms under MSAA at 2560 x 1600, and 1 to 6 ms
            // on DX12, where every extra draw is dear). NEOPETS_SUN_PREPASS: always, for comparison.
            if (settings.world_shadows && std::env::var_os("NEOPETS_NO_SUN_PREPASS").is_none()) || std::env::var_os("NEOPETS_SUN_PREPASS").is_some() {
                c.insert(DepthPrepass);
            } else {
                c.remove::<DepthPrepass>();
            }
        } else {
            c.remove::<(ScreenSpaceAmbientOcclusion, DepthPrepass, NormalPrepass, AmbientLight)>();
            // NEOPETS_PREPASS_ALWAYS: a depth prepass without the sun too (diagnostic).
            if std::env::var_os("NEOPETS_PREPASS_ALWAYS").is_some() {
                c.insert(DepthPrepass);
            }
        }
        // NEOPETS_OCCLUSION: GPU occlusion culling, with the depth prepass it needs (diagnostic).
        if std::env::var_os("NEOPETS_OCCLUSION").is_some() {
            c.insert((DepthPrepass, bevy::render::occlusion_culling::OcclusionCulling));
        }
    }
}

/// The blended world surfaces (the vertex-faded parts' twins, `blend_twin`): lit with the solid
/// ones, so the faded edges of paths and ground take the same shadows.
pub static SCENE_BLENDS: std::sync::Mutex<Option<HashSet<AssetId<StandardMaterial>>>> = std::sync::Mutex::new(None);

/// While ambient occlusion or world shadows are on, the solid unlit surfaces and the blended world
/// surfaces turn lit under the matched ambient light (and back when both go off); new ones as
/// they load.
fn apply_materials(settings: Res<DisplaySettings>, mut materials: ResMut<Assets<StandardMaterial>>, mut events: MessageReader<AssetEvent<StandardMaterial>>, mut lit: Local<HashSet<AssetId<StandardMaterial>>>, mut last: Local<Option<bool>>) {
    let blends = SCENE_BLENDS.lock().ok().and_then(|s| s.clone()).unwrap_or_default();
    let eligible = |id: AssetId<StandardMaterial>, m: &StandardMaterial| m.unlit && (matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) || blends.contains(&id));
    let light = |m: &mut StandardMaterial| {
        m.unlit = false;
        m.perceptual_roughness = 1.0;
        m.reflectance = 0.0;
        m.metallic = 0.0;
        // The disc's normals already face out; the strips' winding varies, so a two-sided
        // material's back-face flip would turn half the ground's normals down.
        m.double_sided = false;
    };
    let added: Vec<AssetId<StandardMaterial>> = events.read().filter_map(|e| if let AssetEvent::Added { id } = e { Some(*id) } else { None }).collect();
    let on = settings.ao || sun_on(&settings);
    if *last != Some(on) {
        *last = Some(on);
        if on {
            let ids: Vec<_> = materials.iter().filter(|&(id, m)| eligible(id, m)).map(|(id, _)| id).collect();
            for id in ids {
                if let Some(mut m) = materials.get_mut(id) {
                    light(&mut m);
                    lit.insert(id);
                }
            }
        } else {
            for id in lit.drain() {
                if let Some(mut m) = materials.get_mut(id) {
                    m.unlit = true;
                }
            }
        }
        return;
    }
    if on {
        for id in added {
            if materials.get(id).is_some_and(|m| eligible(id, m)) {
                if let Some(mut m) = materials.get_mut(id) {
                    light(&mut m);
                    lit.insert(id);
                }
            }
        }
    }
}

/// The sampler of a mipmapped world texture: anisotropic over the mipmaps, or the full-size
/// level only.
pub fn world_sampler(base: ImageSamplerDescriptor) -> ImageSampler {
    let sharp = SHARP.load(Ordering::Relaxed);
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        mipmap_filter: if sharp { ImageFilterMode::Linear } else { ImageFilterMode::Nearest },
        anisotropy_clamp: if sharp { 16 } else { 1 },
        lod_max_clamp: if sharp { 32.0 } else { 0.0 },
        ..base
    })
}

/// A world texture with its mipmaps: each level the 2 x 2 average of the one above, colours
/// weighted by alpha so cut-out edges do not darken.
pub fn with_mipmaps(mut image: Image) -> Image {
    let (mut w, mut h) = (image.width(), image.height());
    let Some(base) = image.data.clone() else { return image };
    let mut data = base.clone();
    let mut level = base;
    let mut levels = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh {
            for x in 0..nw {
                let mut sum = [0f32; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (sx, sy) = ((x * 2 + dx).min(w - 1), (y * 2 + dy).min(h - 1));
                    let i = ((sy * w + sx) * 4) as usize;
                    let a = level[i + 3] as f32;
                    for c in 0..3 {
                        sum[c] += level[i + c] as f32 * a;
                    }
                    sum[3] += a;
                }
                let o = ((y * nw + x) * 4) as usize;
                for c in 0..3 {
                    next[o + c] = if sum[3] > 0.0 { (sum[c] / sum[3]).round() as u8 } else { 0 };
                }
                next[o + 3] = (sum[3] / 4.0).round() as u8;
            }
        }
        data.extend_from_slice(&next);
        level = next;
        (w, h) = (nw, nh);
        levels += 1;
    }
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image
}

/// The texture setting: new textures take it, and the loaded mipmapped ones change sampler.
fn apply_textures(settings: Res<DisplaySettings>, mut images: ResMut<Assets<Image>>, mut last: Local<Option<bool>>) {
    if *last == Some(settings.sharp_textures) {
        return;
    }
    let first = last.is_none();
    *last = Some(settings.sharp_textures);
    SHARP.store(settings.sharp_textures, Ordering::Relaxed);
    if first {
        return;
    }
    let ids: Vec<_> = images.iter().filter(|(_, i)| i.texture_descriptor.mip_level_count > 1).map(|(id, _)| id).collect();
    for id in ids {
        if let Some(mut i) = images.get_mut(id) {
            if let ImageSampler::Descriptor(d) = i.sampler.clone() {
                i.sampler = world_sampler(d);
            }
        }
    }
}

/// A world's brightness lift (this build's presentation, not in any spec): none now. The night
/// swamp 722 had 1.8 by the user's choice (reports 140 and 141) until the user took it back
/// (report 232). NEOPETS_WORLD_LIFT="pack:lift" adds one (diagnostic; lift 1 is none).
fn world_lift(pack: u32) -> f32 {
    if let Some((p, l)) = std::env::var("NEOPETS_WORLD_LIFT").ok().and_then(|v| v.split_once(':').and_then(|(a, b)| Some((a.trim().parse::<u32>().ok()?, b.trim().parse::<f32>().ok()?)))) {
        if p == pack {
            return l;
        }
    }
    1.0
}

/// The tint of an ungated atmosphere zone for the scene pass (SPEC-0046 step 10, draw 2): B's RGB
/// and alpha_B / 128, when B's alpha byte is above 0 and the zone's blend factor is 0. A gated zone
/// (blend above 0, the story hazes) stays with the UI overlay and its user-tuned weight
/// (main.rs `sync_atmos_overlay`); Meridell's warm golds stay undrawn by the user's choice.
pub fn atmosphere_tint(o: &neopets_sim::atmosphere::Output) -> Vec4 {
    let byte = o.b[3].round().clamp(0.0, 128.0);
    if o.blend > 0.0 || byte <= 0.0 || crate::warm_gold(o) || std::env::var_os("NEOPETS_NO_ATMOS").is_some() {
        return Vec4::ZERO;
    }
    let c = |v: f32| v.clamp(0.0, 255.0) / 255.0;
    Vec4::new(c(o.b[0]), c(o.b[1]), c(o.b[2]), byte / 128.0)
}

/// The 3D views' clear colour where no atmosphere colours it (this build's own; the frame's clear
/// colour is not in the specs).
pub const CLEAR: [f32; 3] = [0.025, 0.035, 0.06];

/// SPEC-0046 frame order step 10, draw 1, on the empty background (SPEC-0028 section 11, vector
/// A): the frame copy, tinted by A at weight alpha_A / 128, is drawn back with the blend
/// (Cd - Cs) x Ad + Cs, so where nothing was drawn (no frame alpha) the background shows the
/// tinted copy, and the dome's horizon band, whose vertex alpha ramps to 0, fades into it. This
/// build has no frame alpha; it tints the clear colour instead, in the encoded byte space as the
/// GS blends (reports 311 and 313: 986's sea band showed this build's dark clear colour where the
/// original shows the zone's grey-green A). Not built: draw 1 on drawn pixels whose alpha is below
/// 128 (translucent fringes), and its depth test.
pub fn atmosphere_clear(o: &neopets_sim::atmosphere::Output) -> [f32; 3] {
    if std::env::var_os("NEOPETS_NO_ATMOS").is_some() {
        return CLEAR;
    }
    let k = (o.a[3].round() / 128.0).clamp(0.0, 1.0);
    std::array::from_fn(|i| CLEAR[i] + (o.a[i].clamp(0.0, 255.0) / 255.0 - CLEAR[i]) * k)
}

fn apply_clear(state: Option<Res<crate::PlayState>>, mut clear: ResMut<ClearColor>, mut last: Local<Option<[u32; 3]>>) {
    let c = state.as_ref().map_or(CLEAR, |s| atmosphere_clear(&s.play.atmos_out));
    let key = c.map(f32::to_bits);
    if *last != Some(key) {
        clear.0 = Color::srgb(c[0], c[1], c[2]);
        *last = Some(key);
    }
}

fn apply_grade(settings: Res<DisplaySettings>, state: Option<Res<crate::PlayState>>, mut grades: ResMut<Assets<SceneGrade>>, mut last: Local<Option<(usize, usize, u32, [u32; 4])>>) {
    let pack = state.as_ref().map_or(0, |s| s.play.world.pack);
    let tint = state.as_ref().map_or(Vec4::ZERO, |s| atmosphere_tint(&s.play.atmos_out));
    let key = (settings.colour, settings.scale, pack, tint.to_array().map(f32::to_bits));
    if *last == Some(key) && !grades.is_changed() {
        return;
    }
    let mut want = grade_uniform(settings.colour, crate::display::SCALES[settings.scale] as f32 / 100.0);
    want.b.z = world_lift(pack);
    want.tint = tint;
    let ids: Vec<_> = grades.iter().filter(|(_, g)| g.grade.a != want.a || g.grade.b != want.b || g.grade.tint != want.tint).map(|(id, _)| id).collect();
    for id in ids {
        if let Some(mut g) = grades.get_mut(id) {
            g.grade = want;
        }
    }
    *last = Some(key);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reports 311 and 313: 986's base zone A (106, 114, 107, 128) replaces the clear colour; the
    /// start-up default record's A (206, 233, 255, 16) moves it an eighth of the way.
    #[test]
    fn atmosphere_a_tints_the_background() {
        let mut o = neopets_sim::atmosphere::Output { a: [106.0, 114.0, 107.0, 128.0], ..Default::default() };
        let c = atmosphere_clear(&o);
        assert!((c[0] - 106.0 / 255.0).abs() < 1e-5 && (c[2] - 107.0 / 255.0).abs() < 1e-5);
        o.a = [206.0, 233.0, 255.0, 16.0];
        let c = atmosphere_clear(&o);
        assert!((c[2] - (CLEAR[2] + (1.0 - CLEAR[2]) * 0.125)).abs() < 1e-5);
        o.a[3] = 0.0;
        assert_eq!(atmosphere_clear(&o), CLEAR);
    }

    /// User report 232: the night swamp 722 is drawn as dark as the rest again.
    #[test]
    fn no_world_is_brightened() {
        assert!([722, 842, 909].iter().all(|&k| world_lift(k) == 1.0));
    }

    #[test]
    fn mipmaps_halve_down_to_one_texel() {
        let mut img = crate::rgba_image(4, 2, vec![255; 4 * 2 * 4]);
        img = with_mipmaps(img);
        assert_eq!(img.texture_descriptor.mip_level_count, 3);
        assert_eq!(img.data.as_ref().unwrap().len(), (8 + 2 + 1) * 4);
    }

    #[test]
    fn transparent_texels_do_not_darken_the_average() {
        // One opaque red texel beside three clear black ones.
        let mut px = vec![0u8; 16];
        px[0..4].copy_from_slice(&[200, 0, 0, 255]);
        let img = with_mipmaps(crate::rgba_image(2, 2, px));
        let d = img.data.unwrap();
        assert_eq!(&d[16..20], &[200, 0, 0, 64]);
    }
}
