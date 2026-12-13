//! The atmosphere's depth haze (SPEC-0046 Frame order step 10, draw 1, and Fog; SPEC-0028 section
//! 11; R-0311 and R-0314). In the original the end-of-frame composite replaces every pixel's frame
//! alpha with bits 8 to 15 of its stored depth, then draws the frame copy tinted toward the zone's
//! vector A back over every pixel whose stored depth is 32766 or less, so each pixel is mixed
//! toward the copy by 1 - floor(Z / 256) / 128: nothing nearer than a start distance, more with
//! distance, all of it on the sky and the empty background (no depth). Here it is one full-screen
//! pass after each world view's main pass (before bloom and the colour grade, which draws step
//! 10's draw 2): the picture is copied aside and drawn back inside the view's viewport, each pixel
//! moved toward A by alpha_A / 128 times its copy weight, in the display's gamma space as the GS
//! blends its frame bytes. The weight comes from the pixel's depth: its view depth d, then the
//! original's stored depth Z = trunc(16 x (k / d + c)) with k and c from the zone's depth range
//! maximum. A pixel no depth-writing surface covers (the empty background, the blended sky dome)
//! takes weight 1, as the original's clear depth 0 does. This build's depth buffer is per pixel
//! (and per sample with MSAA: sample 0 is read), so glows that write no depth take the weight of
//! what lies behind them, as in the original.

use std::collections::HashMap;
use std::num::NonZeroU64;
use std::sync::OnceLock;

use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::core_pipeline::FullscreenShader;
use bevy::prelude::*;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_resource::binding_types::{texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer_sized};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BufferInitDescriptor, BufferUsages, CachedRenderPipelineId, ColorTargetState, ColorWrites, FragmentState, PipelineCache, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages, SpecializedRenderPipeline, SpecializedRenderPipelines, Texture, TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor,
};
use bevy::render::renderer::{RenderContext, ViewQuery};
use bevy::render::view::{ExtractedView, Msaa, ViewDepthTexture, ViewTarget};
use bevy::render::{GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems};

/// The depth range maximum where no zone lowers it (SPEC-0046 Camera projection).
pub const DEFAULT_DEPTH: f64 = 1_048_576.0;
/// The far plane of the original's projection (SPEC-0046 Camera projection).
const FAR: f64 = 10_560.0;

static SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// A world view's haze this frame: vector A's RGB (0 to 1, display space), its weight
/// alpha_A / 128 (0: no haze), and k and c of the stored depth. `sky` is the colour and weight
/// laid over the pixels with no depth (the sky and the background): the haze's own, but a
/// user's world that takes a disc world's sky (docs/EDITOR-ROADMAP.md part 52) takes that world's.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, ExtractComponent)]
pub struct DepthHaze {
    pub colour: Vec3,
    pub weight: f32,
    pub k: f32,
    pub c: f32,
    pub sky: Vec4,
}

/// The haze of the selected atmosphere (SPEC-0028 section 11: vector A and the depth range
/// maximum B): k = 10560 (B - 1) / 10559 and c = (10560 - B) / 10559 (SPEC-0046 step 10).
pub fn haze_of(o: &neopets_sim::atmosphere::Output) -> DepthHaze {
    let weight = if crate::envs::var_os("NEOPETS_NO_ATMOS").is_some() { 0.0 } else { (o.a[3].round() / 128.0).clamp(0.0, 1.0) };
    let b = if o.depth > 0.0 { o.depth as f64 } else { DEFAULT_DEPTH };
    let k = FAR * (b - 1.0) / (FAR - 1.0);
    let c = (FAR - b) / (FAR - 1.0);
    let colour = Vec3::new(o.a[0], o.a[1], o.a[2]).clamp(Vec3::ZERO, Vec3::splat(255.0)) / 255.0;
    DepthHaze { colour, weight, k: k as f32, c: c as f32, sky: colour.extend(weight) }
}

/// A haze with the sky's colour and weight from another world's vector A (`sky PACK`, part 52).
pub fn with_sky(mut h: DepthHaze, a: [f32; 4]) -> DepthHaze {
    let weight = if crate::envs::var_os("NEOPETS_NO_ATMOS").is_some() { 0.0 } else { (a[3].round() / 128.0).clamp(0.0, 1.0) };
    h.sky = (Vec3::new(a[0], a[1], a[2]).clamp(Vec3::ZERO, Vec3::splat(255.0)) / 255.0).extend(weight);
    h
}

/// The shader's arithmetic, for the tests.
#[cfg(test)]
impl DepthHaze {
    /// The stored depth Z at view depth d: trunc(16 x (k / d + c)), at least 0 (the shader's
    /// arithmetic).
    pub fn stored(&self, d: f32) -> f32 {
        (16.0 * (self.k / d + self.c)).trunc().max(0.0)
    }

    /// The copy weight at view depth d (None: no depth, the background): 0 for a stored depth
    /// above 32766, else 1 - floor(Z / 256) / 128 (the shader's arithmetic).
    pub fn copy_weight(&self, d: Option<f32>) -> f32 {
        let Some(d) = d else { return 1.0 };
        let z = self.stored(d);
        if z > 32766.0 {
            0.0
        } else {
            1.0 - (z / 256.0).floor() / 128.0
        }
    }
}

pub struct HazePlugin;

impl Plugin for HazePlugin {
    fn build(&self, app: &mut App) {
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(WGSL, "neopets/depth_haze.wgsl"));
        let _ = SHADER.set(handle);
        app.add_plugins(ExtractComponentPlugin::<DepthHaze>::default()).add_systems(Update, sync);
        let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
        r.init_gpu_resource::<SpecializedRenderPipelines<HazePipeline>>()
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(Render, prepare.in_set(RenderSystems::Prepare))
            .add_systems(Core3d, depth_haze.in_set(Core3dSystems::EarlyPostProcess));
    }
}

/// Each world view (the play cameras and the water mirror's, not the book's) gets the haze of the
/// selected atmosphere while there is one, and a depth buffer the pass can read.
/// None while a picture for AIs is taken (part 69, ai_pics.rs): its views are from high above, where the haze would
/// cover everything.
fn sync(
    mut commands: Commands,
    state: Option<Res<crate::PlayState>>,
    ai: Option<Res<crate::ai_pics::AiShot>>,
    mut cameras: Query<(Entity, &mut Camera3d, Option<&DepthHaze>), Without<crate::book_view::BookCamera>>,
) {
    let want = state
        .filter(|_| !ai.is_some_and(|a| a.clear_air()))
        .map(|s| {
            let h = haze_of(&s.play.atmos_out);
            // A disc world's sky over a user's world (part 52): its colour once that world is read.
            match s.play.user_sky() {
                Some((_, _, Some(a))) => with_sky(h, a),
                _ => h,
            }
        })
        .filter(|h| h.weight > 0.0 || h.sky.w > 0.0);
    for (e, mut camera, have) in &mut cameras {
        let usage = TextureUsages::from(camera.depth_texture_usages);
        if want.is_some() && !usage.contains(TextureUsages::TEXTURE_BINDING) {
            camera.depth_texture_usages = (usage | TextureUsages::TEXTURE_BINDING).into();
        }
        match want {
            Some(h) if have != Some(&h) => {
                commands.entity(e).insert(h);
            }
            None if have.is_some() => {
                commands.entity(e).remove::<DepthHaze>();
            }
            _ => {}
        }
    }
}

#[derive(Resource)]
struct HazePipeline {
    /// Single-sampled and multisampled depth.
    layouts: [BindGroupLayoutDescriptor; 2],
    fullscreen: FullscreenShader,
    shader: Handle<Shader>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct HazeKey {
    format: TextureFormat,
    multisampled: bool,
}

/// The uniform: view_from_clip (16 floats), A and its weight, k, c, the diagnostic and a spare,
/// the sky's colour and weight.
const UNIFORM_BYTES: u64 = 112;

fn init_pipeline(mut commands: Commands, fullscreen: Res<FullscreenShader>) {
    let layout = |multisampled: bool| {
        let depth = if multisampled { texture_depth_2d_multisampled() } else { texture_depth_2d() };
        BindGroupLayoutDescriptor::new("depth_haze", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (texture_2d(TextureSampleType::Float { filterable: false }), depth, uniform_buffer_sized(false, NonZeroU64::new(UNIFORM_BYTES)))))
    };
    commands.insert_resource(HazePipeline { layouts: [layout(false), layout(true)], fullscreen: fullscreen.clone(), shader: SHADER.get().cloned().unwrap_or_default() });
}

impl SpecializedRenderPipeline for HazePipeline {
    type Key = HazeKey;

    fn specialize(&self, key: HazeKey) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("depth_haze".into()),
            layout: vec![self.layouts[usize::from(key.multisampled)].clone()],
            vertex: self.fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs: if key.multisampled { vec!["MULTISAMPLED".into()] } else { Vec::new() },
                targets: vec![Some(ColorTargetState { format: key.format, blend: None, write_mask: ColorWrites::ALL })],
                ..default()
            }),
            ..default()
        }
    }
}

#[derive(Component)]
struct HazePipelineId(CachedRenderPipelineId, bool);

fn prepare(mut commands: Commands, cache: Res<PipelineCache>, mut pipelines: ResMut<SpecializedRenderPipelines<HazePipeline>>, pipeline: Res<HazePipeline>, views: Query<(Entity, &ExtractedView, &Msaa), With<DepthHaze>>) {
    for (e, view, msaa) in &views {
        let multisampled = msaa.samples() > 1;
        let id = pipelines.specialize(&cache, &pipeline, HazeKey { format: view.target_format, multisampled });
        commands.entity(e).insert(HazePipelineId(id, multisampled));
    }
}

/// The pass: the picture copied aside, then drawn back hazed inside the view's viewport.
fn depth_haze(view: ViewQuery<(&ViewTarget, &ViewDepthTexture, &ExtractedView, &DepthHaze, &HazePipelineId)>, pipeline: Res<HazePipeline>, cache: Res<PipelineCache>, mut ctx: RenderContext, mut copies: Local<HashMap<(u32, u32, TextureFormat), (Texture, TextureView)>>) {
    let (target, depth, extracted, haze, id) = view.into_inner();
    if haze.weight <= 0.0 && haze.sky.w <= 0.0 {
        return;
    }
    let Some(pipe) = cache.get_render_pipeline(id.0) else { return };
    let device = ctx.render_device().clone();
    let main = target.main_texture();
    let size = main.size();
    let format = main.format();
    let key = (size.width, size.height, format);
    if !copies.contains_key(&key) && copies.len() >= 4 {
        copies.clear();
    }
    let (copy, copy_view) = copies
        .entry(key)
        .or_insert_with(|| {
            let t = device.create_texture(&TextureDescriptor { label: Some("depth_haze_copy"), size, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, view_formats: &[] });
            let v = t.create_view(&TextureViewDescriptor::default());
            (t, v)
        })
        .clone();
    ctx.command_encoder().copy_texture_to_texture(main.as_image_copy(), copy.as_image_copy(), size);
    let mut words: Vec<f32> = extracted.clip_from_view.inverse().to_cols_array().to_vec();
    // NEOPETS_HAZE_WEIGHTS: the copy weight drawn as grey (white 1) instead of the haze (diagnostic).
    let show = if crate::envs::var_os("NEOPETS_HAZE_WEIGHTS").is_some() { 1.0 } else { 0.0 };
    words.extend([haze.colour.x, haze.colour.y, haze.colour.z, haze.weight, haze.k, haze.c, show, 0.0, haze.sky.x, haze.sky.y, haze.sky.z, haze.sky.w]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let buffer = device.create_buffer_with_data(&BufferInitDescriptor { label: Some("depth_haze"), contents: &bytes, usage: BufferUsages::UNIFORM });
    let bind_group = device.create_bind_group(Some("depth_haze"), &cache.get_bind_group_layout(&pipeline.layouts[usize::from(id.1)]), &BindGroupEntries::sequential((&copy_view, depth.view(), buffer.as_entire_binding())));
    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor { label: Some("depth_haze"), color_attachments: &[Some(target.get_unsampled_color_attachment())], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
    let v = extracted.viewport;
    pass.set_viewport(v.x as f32, v.y as f32, v.z as f32, v.w as f32, 0.0, 1.0);
    pass.set_pipeline(pipe);
    pass.set_bind_group(0, &bind_group, &[]);
    pass.draw(0..3, 0..1);
}

const WGSL: &str = r#"
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Haze {
    view_from_clip: mat4x4<f32>,
    // Vector A's RGB (display space) and alpha_A / 128.
    colour: vec4<f32>,
    // k, c, the weights diagnostic.
    depth: vec4<f32>,
    // The colour and weight over the pixels with no depth (the haze's own, or another world's sky).
    sky: vec4<f32>,
}

@group(0) @binding(0) var scene: texture_2d<f32>;
#ifdef MULTISAMPLED
@group(0) @binding(1) var depth_buffer: texture_depth_multisampled_2d;
#else
@group(0) @binding(1) var depth_buffer: texture_depth_2d;
#endif
@group(0) @binding(2) var<uniform> haze: Haze;

fn encode(c: vec3<f32>) -> vec3<f32> {
    let l = max(c, vec3<f32>(0.0));
    return select(1.055 * pow(l, vec3<f32>(1.0 / 2.4)) - 0.055, l * 12.92, l <= vec3<f32>(0.0031308));
}

fn decode(c: vec3<f32>) -> vec3<f32> {
    let e = max(c, vec3<f32>(0.0));
    return select(pow((e + 0.055) / 1.055, vec3<f32>(2.4)), e / 12.92, e <= vec3<f32>(0.04045));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(floor(in.position.xy));
    let s = textureLoad(scene, p, 0);
    let z = textureLoad(depth_buffer, p, 0);
    // No depth (the background, the blended sky dome): the original's clear depth 0, weight 1.
    var w = 1.0;
    var colour = haze.sky;
    if z > 0.0 {
        colour = haze.colour;
        let v = haze.view_from_clip * vec4<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, z, 1.0);
        let d = -v.z / v.w;
        let stored = max(trunc(16.0 * (haze.depth.x / d + haze.depth.y)), 0.0);
        if stored > 32766.0 {
            w = 0.0;
        } else {
            w = 1.0 - floor(stored / 256.0) / 128.0;
        }
    }
    if haze.depth.z > 0.5 {
        return vec4<f32>(decode(vec3<f32>(w)), 1.0);
    }
    let k = colour.w * w;
    if k <= 0.0 {
        return s;
    }
    let c = encode(s.rgb);
    return vec4<f32>(decode(c + (colour.rgb - c) * k), s.a);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(depth: f32) -> DepthHaze {
        haze_of(&neopets_sim::atmosphere::Output { a: [73.0, 0.0, 113.0, 128.0], b: [37.0, 0.0, 60.0, 28.0], depth, blend: 0.0 })
    }

    /// SPEC-0046 step 10's test vectors (R-0311, R-0314), to one stored-depth step.
    #[test]
    fn stored_depth_and_copy_weight() {
        let h = zone(60_000.0);
        for (d, z) in [(20.0, 47_928.0), (30.0, 31_927.0), (55.0, 17_380.0), (100.0, 9_525.0), (222.0, 4_249.0), (3000.0, 245.0)] {
            assert!((h.stored(d) - z).abs() <= 1.0, "d {d}: {} against {z}", h.stored(d));
        }
        let w = |d: f32| (h.copy_weight(Some(d)) * 1000.0).round() / 1000.0;
        assert_eq!([w(20.0), w(30.0), w(55.0), w(100.0), w(222.0), w(3000.0)], [0.0, 0.031, 0.477, 0.711, 0.875, 1.0]);
        assert_eq!(h.copy_weight(None), 1.0);
        let h = zone(100_000.0);
        assert!((h.stored(100.0) - 15_865.0).abs() <= 1.0 && (h.stored(50.0) - 31_867.0).abs() <= 1.0);
        assert_eq!((h.copy_weight(Some(100.0)) * 1000.0).round() / 1000.0, 0.523);
        // The first affected view depth: 29.2 for 60,000, 48.6 for 100,000, 488.6 for 2^20 (no
        // zone's depth word).
        for (b, d0) in [(60_000.0, 29.2), (100_000.0, 48.6), (0.0, 488.6)] {
            let h = zone(b);
            assert!(h.copy_weight(Some(d0 - 0.2)) == 0.0 && h.copy_weight(Some(d0 + 0.2)) > 0.0, "{b}");
        }
        // Vector A and its weight; none where alpha_A is 0.
        assert_eq!((zone(60_000.0).colour * 255.0).round(), Vec3::new(73.0, 0.0, 113.0));
        assert_eq!(zone(60_000.0).weight, 1.0);
        assert_eq!(haze_of(&neopets_sim::atmosphere::Output::default()).weight, 0.0);
        // The sky takes the haze's own colour and weight, unless another world's sky is laid on it.
        let h = zone(60_000.0);
        assert_eq!(h.sky, h.colour.extend(h.weight));
        let s = with_sky(h, [255.0, 0.0, 0.0, 64.0]);
        assert_eq!((s.sky, s.colour, s.weight), (Vec4::new(1.0, 0.0, 0.0, 0.5), h.colour, h.weight));
    }
}
