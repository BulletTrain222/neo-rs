//! Render pass 1 of two-pass materials (SPEC-0003 How a pass is drawn, UV modes; SPEC-0004
//! Two-pass batches): the same positions, colours and normals drawn a second time with the
//! pass's own texture and UVs, blended by its ALPHA register. An environment-map pass (UV mode
//! 1) takes its UVs from the reflected view direction in world space (level geometry: M the
//! identity, E the camera position): D = P - E, R = D - 2 (D . N) N, u = 0.5 (1 - R^z),
//! v = 0.5 (1 + R^y), worked out per pixel here. A scroll pass (mode 2) adds frac(s x N) to its
//! UVs each frame. The blend follows the GS rule (A - B) x C + D: with B zero and D the
//! destination it adds the source times its alpha (C = As), the FIX value (C = FIX) or the
//! alpha already stored at the pixel (C = Ad, 0x58; SPEC-0046 Frame alpha plane: the pass then
//! writes its own fragment alpha, which a later 0x58 pass reads); any other setting blends by
//! alpha.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;
use std::sync::OnceLock;

static SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

pub struct Pass1Plugin;

impl Plugin for Pass1Plugin {
    fn build(&self, app: &mut App) {
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(WGSL.replace("#{SUN_SHARE}", &format!("{:?}", crate::graphics::SUN_SHARE)), "neopets/pass1.wgsl"));
        let _ = SHADER.set(handle);
        app.add_plugins(MaterialPlugin::<Pass1Material>::default()).add_systems(Update, scroll_pass1);
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct Pass1Params {
    /// x: 1 for an environment map; y: 0 add by source alpha, 1 add by FIX, 2 alpha blend, 3
    /// opaque (mask), 4 program 6's highlight, 5 add in display space (`gamma_add`), 6 an effect
    /// model particle's add in display space (`effect_add`); z: FIX / 128 (mode y 2: the opacity, which scales the
    /// alpha); w: 1 for the destination-alpha add (0x58, `dst_alpha`), and in mode y 2, 1 + the floor of a layer
    /// blended as the GS blends display bytes (`layer`), 0 for a blend in linear light.
    pub mode: Vec4,
    /// xy: a fixed UV offset; zw: the scroll speeds (u, v) of a scroll pass (UV mode 2), whose
    /// offset the shader works out from the frame clock (`scroll_pass1`).
    pub offset: Vec4,
    /// Mode y 6 only: the particle's draw colour scale (`colour_scale`), rgb in display space and
    /// the scale alpha in w.
    pub tint: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(Pass1Key)]
pub struct Pass1Material {
    #[uniform(0)]
    pub params: Pass1Params,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
    /// Alpha blend instead of the additive blend.
    pub blend: bool,
    /// Drawn as an opaque pass 0 with the alpha mask at 0.5 (an environment-mapped pass 0).
    pub mask: bool,
    /// ALPHA 0x58 (Cs x Ad + Cd; SPEC-0046 Frame alpha plane): the colour added is the source
    /// times the alpha already stored at the pixel, and the alpha written is the fragment's own
    /// (the GS writes the incoming alpha whatever the blend). Set with mode w 1.
    pub dst_alpha: bool,
}

/// The pipeline key of a pass-1 material: whether it blends by the destination alpha.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pass1Key {
    dst_alpha: bool,
}

impl From<&Pass1Material> for Pass1Key {
    fn from(m: &Pass1Material) -> Self {
        Self { dst_alpha: m.dst_alpha }
    }
}

impl Material for Pass1Material {
    fn fragment_shader() -> ShaderRef {
        SHADER.get().map_or(ShaderRef::Default, |h| ShaderRef::Handle(h.clone()))
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.mask {
            AlphaMode::Mask(0.5)
        } else if self.blend {
            AlphaMode::Blend
        } else {
            AlphaMode::Add
        }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, key: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        // The disc's materials draw both faces.
        descriptor.primitive.cull_mode = None;
        // 0x58: colour = Cs x Ad + Cd, alpha = the fragment's own (SPEC-0046 Frame alpha plane).
        if key.bind_group_data.dst_alpha {
            if let Some(target) = descriptor.fragment.as_mut().and_then(|f| f.targets.first_mut()).and_then(|t| t.as_mut()) {
                target.blend = Some(BlendState {
                    color: BlendComponent { src_factor: BlendFactor::DstAlpha, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
                    alpha: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::Zero, operation: BlendOperation::Add },
                });
            }
        }
        Ok(())
    }
}

/// The material of an environment-mapped pass 0 (SPEC-0003 UV mode 1 on pass 0): the part's
/// own texture with view-generated UVs, drawn opaque with the alpha mask at 0.5 like the other
/// pass-0 materials.
pub fn env_base(texture: Handle<Image>) -> Pass1Material {
    Pass1Material { params: Pass1Params { mode: Vec4::new(1.0, 3.0, 1.0, 0.0), offset: Vec4::ZERO, tint: Vec4::ONE }, texture, blend: false, mask: true, dst_alpha: false }
}

/// The material of a part with the ordinary blend none of whose pixels passes the alpha test (`crate::fails_alpha_test`;
/// SPEC-0003 TEST): a layer, blended and writing no depth, unlit (its colour the texel times the vertex colour, the
/// modulate of SPEC-0046 Colour pipeline), with view-generated UVs when `env`. The GS blends display bytes (Colour
/// pipeline, step 7) and Bevy blends linear light, so with a `floor` (a display value, 0 to 1) the shader gives each
/// pixel the alpha 1 - (1 - a)^2.2, which makes a channel the layer does not add to exact over anything, and the
/// colour that makes the GS's result exact over that floor (mode w is 1 + the floor); without one it blends in linear
/// light. Mode z scales the alpha (the object's draw opacity, `LayerFade`). Bug reports 408 and 409: 1299's misty
/// clouds and wisps, cut by the 0.5 mask; 415: 1411's evening-sky card outside the tower windows (its colour a dark
/// purple, vertex alpha 96 of 128), drawn solid with the mask of `env_base`, then a pale tan in linear light.
pub fn layer(texture: Handle<Image>, env: bool, floor: Option<f32>) -> Pass1Material {
    let mode = Vec4::new(if env { 1.0 } else { 0.0 }, 2.0, 1.0, floor.map_or(0.0, |f| 1.0 + f.clamp(0.0, 1.0)));
    Pass1Material { params: Pass1Params { mode, offset: Vec4::ZERO, tint: Vec4::ONE }, texture, blend: true, mask: false, dst_alpha: false }
}

/// The floor an environment-mapped layer is matched over (`layer`; a display value). This build's choice: such a
/// layer is a card laid over the sky dome (1411's evening-sky card, bug report 415), so the floor is about a sky's
/// brightness; over 1411's dome every channel then lands within about a dozen levels of the GS's blend of display
/// bytes. Placed objects' layers use the far sprites' dark floor (`crate::foliage_view::sprite_floor`).
pub const ENV_LAYER_FLOOR: f32 = 0.6;

/// The material of an environment-mapped pass 0 by its ALPHA register: an additive one (0x48,
/// 0x58, 0x68 with FIX; SPEC-0003 ALPHA) adds over what is below, as a pass 1 does, instead of
/// the opaque `env_base`. 1023's moat part 1335 (ALPHA 0x58, dark vertex colours) drew as a
/// dark grey sheet over the blue water (user reports 137 and 138). A 0x58 one adds by the
/// destination alpha (`additive`). NEOPETS_ENV_BASE_OPAQUE keeps every one opaque (diagnostic).
pub fn env_base_for(texture: Handle<Image>, alpha: Option<u64>) -> Pass1Material {
    let (kind, _) = blend_of(alpha);
    if alpha.is_none() || kind >= 2 || crate::envs::var_os("NEOPETS_ENV_BASE_OPAQUE").is_some() {
        return env_base(texture);
    }
    additive(texture, true, alpha)
}

/// An additive pass by its ALPHA register (kind 0 or 1 of `blend_of`), with view-generated UVs
/// when `env`: a 0x58 pass adds by the destination alpha (`dest_alpha`), the others by the
/// source alpha or FIX.
pub fn additive(texture: Handle<Image>, env: bool, alpha: Option<u64>) -> Pass1Material {
    let (kind, fix) = blend_of(alpha);
    let dst_alpha = dest_alpha(alpha);
    // NEOPETS_DEBUG_DST_ALPHA: such a pass adds pure red times the stored alpha, so the red
    // channel shows what it reads (diagnostic).
    let w = match (dst_alpha, crate::envs::var_os("NEOPETS_DEBUG_DST_ALPHA").is_some()) {
        (true, true) => 2.0,
        (true, false) => 1.0,
        _ => 0.0,
    };
    Pass1Material { params: Pass1Params { mode: Vec4::new(if env { 1.0 } else { 0.0 }, kind as f32, fix, w), offset: Vec4::ZERO, tint: Vec4::ONE }, texture, blend: false, mask: false, dst_alpha }
}

/// The material of a highlighted program-6 part (SPEC-0046 Specular alpha term of program 6;
/// `gpu_skin::highlighted`): texture function highlight 2, so the colour is texel x vertex
/// colour plus the vertex alpha (the additive highlight, in the GS's gamma space, clamped at
/// full), the alpha is the texel's alone, and the surface is solid where the texel alpha
/// passes the mask (128 in every hero texel).
pub fn highlight(texture: Handle<Image>) -> Pass1Material {
    Pass1Material { params: Pass1Params { mode: Vec4::new(0.0, 4.0, 1.0, 0.0), offset: Vec4::ZERO, tint: Vec4::ONE }, texture, blend: false, mask: true, dst_alpha: false }
}

/// The material of a scrolling world part with an additive ALPHA (Cs x As + Cd, 0x48; 986's
/// window rays, parts 74 and 75): the GS adds on the frame's display-space bytes, so a vertex
/// alpha of 12 / 128 over a dark wall adds about 18 of 255. Added in linear light the same term
/// lit the dark room's walls red (about 70 of 255; user reports 340 and 341: the original's
/// rays are faint shafts). The add here is (r + g)^2.2 - r^2.2 with g the display-space source
/// term (texel x vertex colour x As) and r a dark reference of 0.05 (this build's stand-in for
/// the destination, which a fixed blend cannot read): exact on black, a little under the GS on
/// brighter pixels.
pub fn gamma_add(texture: Handle<Image>) -> Pass1Material {
    Pass1Material { params: Pass1Params { mode: Vec4::new(0.0, 5.0, 0.0, 0.0), offset: Vec4::ZERO, tint: Vec4::ONE }, texture, blend: false, mask: false, dst_alpha: false }
}

/// The material of an effect model particle's additive part (Cs x As + Cd, 0x48; SPEC-0034 4.7,
/// SPEC-0003 Effect model particles), its UVs scrolled at `scroll` per pass: the texel times the
/// vertex colour times the particle's colour scale (`tint`, set each frame from
/// `colour_scale`), clamped at full as the GS clamps the modulated colour, then added in display
/// space as `gamma_add` adds, with As = texel alpha x vertex alpha x the scale alpha, against the
/// dark reference `effect_add_ref` (mode z). Added in linear light with the scale unclamped,
/// Fyora's Tower's switch columns (1701 to 1703: a glow column and sparkles at a low scale alpha,
/// the glow's colour above neutral) drew as solid bright columns with big white sparkles (user
/// reports 413 and 414; the original's are faint tints).
pub fn effect_add(texture: Handle<Image>, scroll: Option<[f32; 2]>) -> Pass1Material {
    Pass1Material { params: Pass1Params { mode: Vec4::new(0.0, 6.0, effect_add_ref(), 0.0), offset: scroll_speeds(scroll), tint: Vec4::ONE }, texture, blend: false, mask: false, dst_alpha: false }
}

/// The dark reference r of `effect_add`: this build's stand-in for the destination, which a fixed
/// blend cannot read (the add is (r + g)^2.2 - r^2.2, exact over a destination of r). Effects
/// mostly draw over the mid-dark rooms and fields of the game rather than black, so this is
/// higher than `gamma_add`'s 0.05; chosen by eye on the switch columns of report 414, in the
/// Original colour grade.
const EFFECT_ADD_REF: f32 = 0.30;

/// `EFFECT_ADD_REF`, or NEOPETS_FX_ADD_REF (diagnostic, to compare by eye).
pub fn effect_add_ref() -> f32 {
    crate::envs::var("NEOPETS_FX_ADD_REF").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| (0.0..=1.0).contains(v)).unwrap_or(EFFECT_ADD_REF)
}

/// Whether an effect model part draws with `effect_add`: textured, with the add by source alpha
/// (A source, B zero, C source alpha, D destination: 0x48). The add by FIX or by the destination
/// alpha keeps its own material.
pub fn effect_part_adds(textured: bool, alpha: Option<u64>) -> bool {
    textured && alpha.is_some_and(|a| (a & 3, (a >> 2) & 3, (a >> 4) & 3, (a >> 6) & 3) == (0, 2, 0, 1))
}

/// A model particle's draw colour scale (SPEC-0034 4.7; SPEC-0046 draw colour scale) from its
/// channel-1 colour (r, g, b, a, each 0 to 2): with r, g and b all within 0.49 to 0.51 no
/// colour command is sent and the scale is (1, 1, 1, a'), a' = 0.008 + 0.992 x round(256 x
/// clamp(a, 0.008, 1)) / 256; otherwise (2r, 2g, 2b, a), so 0.5 is neutral. The rgb are in the
/// GS's display space.
pub fn colour_scale(c: [f32; 4]) -> [f32; 4] {
    if c[..3].iter().all(|v| (0.49..=0.51).contains(v)) {
        [1.0, 1.0, 1.0, 0.008 + 0.992 * (256.0 * c[3].clamp(0.008, 1.0)).round() / 256.0]
    } else {
        let s = |v: f32| 2.0 * v.clamp(0.0, 2.0);
        [s(c[0]), s(c[1]), s(c[2]), c[3]]
    }
}

/// The blend kind and FIX scale of an ALPHA register value (fields A, B, C, D in bits 0 to 7,
/// FIX in bits 32 to 39): (kind, fix) with kind 0 add by source alpha, 1 add by FIX, 2 blend.
pub fn blend_of(alpha: Option<u64>) -> (u32, f32) {
    let Some(a) = alpha else { return (2, 1.0) };
    let (fa, fb, fc, fd) = (a & 3, (a >> 2) & 3, (a >> 4) & 3, (a >> 6) & 3);
    let fix = ((a >> 32) & 0xFF) as f32 / 128.0;
    if fa == 0 && fb == 2 && fd == 1 {
        match fc {
            2 => (1, fix),
            _ => (0, 1.0),
        }
    } else {
        (2, 1.0)
    }
}

/// ALPHA 0x58, Cs x Ad + Cd (A source, B zero, C destination alpha, D destination): the pass
/// adds by the alpha already stored at the pixel (SPEC-0046 Frame alpha plane; R-0316).
/// NEOPETS_NO_DST_ALPHA adds by the source alpha instead, as before (diagnostic).
pub fn dest_alpha(alpha: Option<u64>) -> bool {
    let Some(a) = alpha else { return false };
    (a & 3, (a >> 2) & 3, (a >> 4) & 3, (a >> 6) & 3) == (0, 2, 1, 1) && crate::envs::var_os("NEOPETS_NO_DST_ALPHA").is_none()
}

/// SPEC-0003 Effect model particles: an effect model part that is textured and carries the
/// ordinary blend (Cs - Cd) x As + Cd draws alpha-blended, its opacity the texel alpha times the
/// particle's draw alpha, never cut by a mask (user report 251: the flame ring at alpha 0.38).
pub fn effect_part_blends(textured: bool, alpha: Option<u64>) -> bool {
    textured && alpha.is_some() && blend_of(alpha).0 == 2
}

/// The `offset` parameter of a scroll pass: its speeds in zw, set when the material is made.
pub fn scroll_speeds(speed: Option<[f32; 2]>) -> Vec4 {
    speed.map_or(Vec4::ZERO, |s| Vec4::new(0.0, 0.0, s[0], s[1]))
}

/// A pass-1 part's scroll speeds per pass (UV mode 2).
#[derive(Component, Clone, Copy)]
pub struct Pass1Scroll(pub [f32; 2]);

/// A scrolling pass-1 part's offset is frac(s x N) per axis (`neopets_data::material::
/// scroll_offset`), N the 16-bit pass counter at 60 passes a second of the frame clock (SPEC-0003
/// Speed per second: the scroll never reads game time, so the water runs on during a pause or a
/// cutscene). The shader works it out from the view's clock; this writes the speeds into the
/// material once. Before, the offset was written into the material every frame, and a material
/// changed every frame was never drawn (1129's pool: the middle pass of its two-pass leaves,
/// which the destination-alpha pass after it depends on; found 2026-12-06).
fn scroll_pass1(parts: Query<(&Pass1Scroll, &MeshMaterial3d<Pass1Material>)>, mut materials: ResMut<Assets<Pass1Material>>) {
    for (s, m) in &parts {
        if materials.get(&m.0).is_some_and(|mat| mat.params.offset.z != s.0[0] || mat.params.offset.w != s.0[1]) {
            if let Some(mut mat) = materials.get_mut(&m.0) {
                mat.params.offset.z = s.0[0];
                mat.params.offset.w = s.0[1];
            }
        }
    }
}

const WGSL: &str = r#"
#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::{view, lights, globals}
#import bevy_pbr::mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT
#import bevy_pbr::shadows::fetch_directional_shadow

// The sun's share of a lit surface (graphics.rs SUN_SHARE): while the shadow sun shines the
// lit pass-0 surfaces take (1 - share) from the ambient light and share x N.L x shadow from the
// sun, and these layers follow them, so a shadow is not painted over by an unlit layer.
const SUN_SHARE: f32 = #{SUN_SHARE};

fn sun_factor(in: VertexOutput) -> f32 {
    if lights.n_directional_lights == 0u {
        return 1.0;
    }
    let light = &lights.directional_lights[0];
    let n = normalize(in.world_normal);
    let ndl = abs(dot(n, (*light).direction_to_light));
    let flat_n = normalize(cross(dpdx(in.world_position.xyz), dpdy(in.world_position.xyz)));
    var shadow = 1.0;
    if ((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        let view_z = dot(vec4<f32>(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), in.world_position);
        let toward = select(-n, n, dot(n, (*light).direction_to_light) >= 0.0);
        shadow = fetch_directional_shadow(0u, in.world_position, toward, view_z, in.position.xy);
    }
    return (1.0 - SUN_SHARE) + SUN_SHARE * ndl * mix(1.0, shadow, smoothstep(0.05, 0.5, abs(dot(flat_n, (*light).direction_to_light))) * smoothstep(0.35, 0.7, abs(flat_n.y)));
}

struct Pass1 {
    mode: vec4<f32>,
    offset: vec4<f32>,
    tint: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> pass1: Pass1;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var pass1_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var pass1_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The scroll: frac(s x N), N the 16-bit pass counter at 60 a second (`scroll_pass1`).
    let n = f32(u32(floor(globals.time * 60.0)) % 65536u);
    let s = pass1.offset.zw * n;
#ifdef VERTEX_UVS_A
    var uv = in.uv + pass1.offset.xy + (s - trunc(s));
#else
    var uv = pass1.offset.xy + (s - trunc(s));
#endif
    if pass1.mode.x > 0.5 {
        let d = in.world_position.xyz - view.world_position;
        let n = normalize(in.world_normal);
        let r = normalize(d - 2.0 * dot(d, n) * n);
        uv = vec2<f32>(0.5 * (1.0 - r.z), 0.5 * (1.0 + r.y));
    }
    let t = textureSample(pass1_texture, pass1_sampler, uv);
    // Mode y 6 (`effect_add`): an effect model particle's additive part: texel x colour x the
    // colour scale (tint rgb, display space) clamped at full, added in display space against the
    // dark reference r with As = texel alpha x vertex alpha x the scale alpha (tint w).
    if pass1.mode.y > 5.5 {
        var lin = t.rgb;
        var a = t.a * pass1.tint.w;
#ifdef VERTEX_COLORS
        lin = lin * in.color.rgb;
        a = a * in.color.a;
#endif
        let c = min(pow(max(lin, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)) * pass1.tint.rgb, vec3<f32>(1.0));
        let r = vec3<f32>(pass1.mode.z);
        return vec4<f32>(pow(r + c * a, vec3<f32>(2.2)) - pow(r, vec3<f32>(2.2)), 0.0);
    }
    // Mode y 5 (`gamma_add`): an additive world part added in the GS's display space against a
    // dark reference r: (r + g)^2.2 - r^2.2, g = gamma(texel x colour) x As.
    if pass1.mode.y > 4.5 {
        var lin = t.rgb;
        var a = t.a;
#ifdef VERTEX_COLORS
        lin = lin * in.color.rgb;
        a = a * in.color.a;
#endif
        let r = vec3<f32>(0.05);
        let g = pow(max(lin, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)) * a;
        return vec4<f32>(pow(r + g, vec3<f32>(2.2)) - pow(r, vec3<f32>(2.2)), 0.0);
    }
    // Program 6's highlight 2 (mode y 4): texel x colour + the vertex alpha per channel, in the
    // GS's gamma space and clamped at full; solid where the texel alpha passes the mask.
    if pass1.mode.y > 3.5 {
        if t.a < 0.5 {
            discard;
        }
        var lit = t.rgb;
        var add = 0.0;
#ifdef VERTEX_COLORS
        lit = lit * in.color.rgb;
        add = in.color.a;
#endif
        let g = min(pow(max(lit, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)) + vec3<f32>(add), vec3<f32>(1.0));
        return vec4<f32>(pow(g, vec3<f32>(2.2)), 1.0);
    }
    var c = t.rgb * sun_factor(in);
    var a = t.a;
#ifdef VERTEX_COLORS
    c = c * in.color.rgb;
    a = a * in.color.a;
#endif
    if pass1.mode.y < 0.5 {
        // 0x58: the blend multiplies by the destination alpha and writes this fragment's alpha.
        if pass1.mode.w > 1.5 {
            return vec4<f32>(1.0, 0.0, 0.0, a);
        }
        if pass1.mode.w > 0.5 {
            return vec4<f32>(c, a);
        }
        return vec4<f32>(c * a, 0.0);
    }
    if pass1.mode.y < 1.5 {
        return vec4<f32>(c * pass1.mode.z, 0.0);
    }
    if pass1.mode.y > 2.5 {
        if a < 0.5 {
            discard;
        }
        return vec4<f32>(c, 1.0);
    }
    // Mode w above 0.5 (`layer`): blended as the GS blends display bytes, matched over the floor mode w - 1; unlit.
    if pass1.mode.w > 0.5 {
        var lc = t.rgb;
        var la = t.a;
#ifdef VERTEX_COLORS
        lc = lc * in.color.rgb;
        la = la * in.color.a;
#endif
        let la1 = clamp(la * pass1.mode.z, 0.0, 1.0);
        let a2 = 1.0 - pow(max(1.0 - la1, 0.000001), 2.2);
        let f = clamp(pass1.mode.w - 1.0, 0.000001, 1.0);
        let g = pow(max(lc, vec3<f32>(0.000001)), vec3<f32>(1.0 / 2.2));
        let want = pow(max(la1 * g + vec3<f32>((1.0 - la1) * f), vec3<f32>(0.000001)), vec3<f32>(2.2));
        let lc2 = clamp((want - vec3<f32>((1.0 - a2) * pow(f, 2.2))) / max(a2, 0.0001), vec3<f32>(0.0), vec3<f32>(1.0));
        return vec4<f32>(lc2, a2);
    }
    return vec4<f32>(c, a * pass1.mode.z);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_register_kinds() {
        // 0x48: Cs x As + Cd; 0x68 with FIX 64: Cs x 0.5 + Cd; 0x58: Cs x Ad + Cd (kind 0, with
        // the destination-alpha blend); 0x44: (Cs - Cd) x As + Cd, the alpha blend.
        assert_eq!(blend_of(Some(0x48)), (0, 1.0));
        assert_eq!(blend_of(Some(0x68 | (64 << 32))), (1, 0.5));
        assert_eq!(blend_of(Some(0x58)), (0, 1.0));
        assert_eq!(blend_of(Some(0x44)), (2, 1.0));
        assert_eq!(blend_of(None), (2, 1.0));
        assert!(dest_alpha(Some(0x58)));
        assert!(!dest_alpha(Some(0x48)) && !dest_alpha(Some(0x68)) && !dest_alpha(Some(0x44)) && !dest_alpha(None));
    }

    #[test]
    fn an_environment_mapped_layer_blends_and_writes_no_depth() {
        // Reports 408, 409 and 415: a part no pixel of which passes the alpha test is blended (the ordinary blend's mode
        // y 2, at full opacity, mode z 1), with view-generated UVs when environment-mapped (mode x 1), matched over its
        // floor (mode w 1 + the floor) or in linear light (mode w 0); `env_base` is solid with the 0.5 mask.
        let l = layer(Handle::default(), true, Some(0.6));
        assert!(matches!(l.alpha_mode(), AlphaMode::Blend) && l.params.mode.x == 1.0 && l.params.mode.y == 2.0 && l.params.mode.z == 1.0 && !l.dst_alpha);
        assert!((l.params.mode.w - 1.6).abs() < 1e-6);
        let o = layer(Handle::default(), false, None);
        assert!(matches!(o.alpha_mode(), AlphaMode::Blend) && o.params.mode.x == 0.0 && o.params.mode.w == 0.0);
        assert!(matches!(env_base(Handle::default()).alpha_mode(), AlphaMode::Mask(_)));
    }

    #[test]
    fn a_destination_alpha_pass_writes_its_own_alpha() {
        // R-0316: the 1129 pool's 0x58 passes add by the stored alpha (mode w 1, the pipeline key
        // set); a 0x48 pass keeps the source-alpha add.
        let m = additive(Handle::default(), false, Some(0x58));
        assert!(m.dst_alpha && m.params.mode.w == 1.0 && m.params.mode.y == 0.0 && m.params.mode.x == 0.0);
        assert!(Pass1Key::from(&m).dst_alpha);
        let e = env_base_for(Handle::default(), Some(0x58));
        assert!(e.dst_alpha && e.params.mode.x == 1.0);
        let a = additive(Handle::default(), false, Some(0x48));
        assert!(!a.dst_alpha && a.params.mode.w == 0.0);
    }

    #[test]
    fn a_textured_effect_part_with_the_ordinary_blend_draws_blended() {
        // Report 251: the flame ring's part, textured with 0x44, is blended; the additive kinds,
        // a part with no ALPHA register and an untextured part keep the material they had.
        assert!(effect_part_blends(true, Some(0x44)));
        assert!(!effect_part_blends(true, Some(0x48)));
        assert!(!effect_part_blends(true, Some(0x68 | (64 << 32))));
        assert!(!effect_part_blends(true, None));
        assert!(!effect_part_blends(false, Some(0x44)));
    }

    #[test]
    fn the_gamma_add_material_adds_without_depth() {
        // Reports 340 and 341: the 986 window rays add in display space and write no depth.
        let m = gamma_add(Handle::default());
        assert_eq!(m.params.mode.y, 5.0);
        assert!(!m.blend && !m.mask);
    }

    #[test]
    fn an_effect_model_part_adds_in_display_space_by_its_colour_scale() {
        // Reports 413 and 414: a textured 0x48 effect part takes the display-space add with its
        // scroll; FIX, destination-alpha, blended and untextured parts do not.
        assert!(effect_part_adds(true, Some(0x48)));
        assert!(!effect_part_adds(true, Some(0x68 | (64 << 32))) && !effect_part_adds(true, Some(0x58)));
        assert!(!effect_part_adds(true, Some(0x44)) && !effect_part_adds(true, None) && !effect_part_adds(false, Some(0x48)));
        let m = effect_add(Handle::default(), Some([0.0, 0.05]));
        assert!(m.params.mode.y == 6.0 && !m.blend && !m.mask && !m.dst_alpha && m.params.offset.w == 0.05 && m.params.mode.z == effect_add_ref());
        // The scale (synthetic colours): 0.75 doubles to 1.5 with the alpha kept; near 0.5 is
        // neutral with the alpha quantised; channels clamp at 2.
        let s = colour_scale([0.75, 0.25, 0.125, 0.3]);
        assert!((s[0] - 1.5).abs() < 1e-6 && (s[1] - 0.5).abs() < 1e-6 && (s[2] - 0.25).abs() < 1e-6 && s[3] == 0.3);
        assert_eq!(colour_scale([0.5, 0.495, 0.505, 0.5]), [1.0, 1.0, 1.0, 0.008 + 0.992 * 0.5]);
        assert_eq!(colour_scale([3.0, -1.0, 0.0, 1.0]), [4.0, 0.0, 0.0, 1.0]);
    }
}
