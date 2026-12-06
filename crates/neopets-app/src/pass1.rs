//! Render pass 1 of two-pass materials (SPEC-0003 How a pass is drawn, UV modes; SPEC-0004
//! Two-pass batches): the same positions, colours and normals drawn a second time with the
//! pass's own texture and UVs, blended by its ALPHA register. An environment-map pass (UV mode
//! 1) takes its UVs from the reflected view direction in world space (level geometry: M the
//! identity, E the camera position): D = P - E, R = D - 2 (D . N) N, u = 0.5 (1 - R^z),
//! v = 0.5 (1 + R^y), worked out per pixel here. A scroll pass (mode 2) adds frac(s x N) to its
//! UVs each frame. The blend follows the GS rule (A - B) x C + D: with B zero and D the
//! destination it adds the source times its alpha (C = As), the FIX value (C = FIX) or, in this
//! build, the source alpha again for C = Ad (the destination alpha is not kept); any other
//! setting blends by alpha.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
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
    /// opaque (mask), 4 program 6's highlight, 5 add in display space (`gamma_add`); z: FIX /
    /// 128.
    pub mode: Vec4,
    /// The scroll offset (u, v).
    pub offset: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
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

    fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        // The disc's materials draw both faces.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The material of an environment-mapped pass 0 (SPEC-0003 UV mode 1 on pass 0): the part's
/// own texture with view-generated UVs, drawn opaque with the alpha mask at 0.5 like the other
/// pass-0 materials.
pub fn env_base(texture: Handle<Image>) -> Pass1Material {
    Pass1Material { params: Pass1Params { mode: Vec4::new(1.0, 3.0, 1.0, 0.0), offset: Vec4::ZERO }, texture, blend: false, mask: true }
}

/// The material of an environment-mapped pass 0 by its ALPHA register: an additive one (0x48,
/// 0x58, 0x68 with FIX; SPEC-0003 ALPHA) adds over what is below, as a pass 1 does, instead of
/// the opaque `env_base`. 1023's moat part 1335 (ALPHA 0x58, dark vertex colours) drew as a
/// dark grey sheet over the blue water (user reports 137 and 138). NEOPETS_ENV_BASE_OPAQUE
/// keeps every one opaque (diagnostic).
pub fn env_base_for(texture: Handle<Image>, alpha: Option<u64>) -> Pass1Material {
    let (kind, fix) = blend_of(alpha);
    if alpha.is_none() || kind >= 2 || std::env::var_os("NEOPETS_ENV_BASE_OPAQUE").is_some() {
        return env_base(texture);
    }
    Pass1Material { params: Pass1Params { mode: Vec4::new(1.0, kind as f32, fix, 0.0), offset: Vec4::ZERO }, texture, blend: false, mask: false }
}

/// The material of a highlighted program-6 part (SPEC-0046 Specular alpha term of program 6;
/// `gpu_skin::highlighted`): texture function highlight 2, so the colour is texel x vertex
/// colour plus the vertex alpha (the additive highlight, in the GS's gamma space, clamped at
/// full), the alpha is the texel's alone, and the surface is solid where the texel alpha
/// passes the mask (128 in every hero texel).
pub fn highlight(texture: Handle<Image>) -> Pass1Material {
    Pass1Material { params: Pass1Params { mode: Vec4::new(0.0, 4.0, 1.0, 0.0), offset: Vec4::ZERO }, texture, blend: false, mask: true }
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
    Pass1Material { params: Pass1Params { mode: Vec4::new(0.0, 5.0, 0.0, 0.0), offset: Vec4::ZERO }, texture, blend: false, mask: false }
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

/// SPEC-0003 Effect model particles: an effect model part that is textured and carries the
/// ordinary blend (Cs - Cd) x As + Cd draws alpha-blended, its opacity the texel alpha times the
/// particle's draw alpha, never cut by a mask (user report 251: the flame ring at alpha 0.38).
pub fn effect_part_blends(textured: bool, alpha: Option<u64>) -> bool {
    textured && alpha.is_some() && blend_of(alpha).0 == 2
}

/// A pass-1 part's scroll speeds per pass (UV mode 2).
#[derive(Component, Clone, Copy)]
pub struct Pass1Scroll(pub [f32; 2]);

/// Each frame: a scrolling pass-1 part's offset is frac(s x N) per axis, N the 16-bit pass
/// counter at 60 passes a second of real time (SPEC-0003 Speed per second: the scroll never
/// reads game time, so the water runs on during a pause or a cutscene).
fn scroll_pass1(time: Res<Time<bevy::time::Real>>, parts: Query<(&Pass1Scroll, &MeshMaterial3d<Pass1Material>)>, mut materials: ResMut<Assets<Pass1Material>>) {
    let n = (time.elapsed_secs_f64() * 60.0) as u64 as u16;
    // Performance: only a changed offset is written (a get_mut marks the material changed).
    for (s, m) in &parts {
        let want = Vec4::new(neopets_data::material::scroll_offset(s.0[0], n), neopets_data::material::scroll_offset(s.0[1], n), 0.0, 0.0);
        if materials.get(&m.0).is_some_and(|mat| mat.params.offset != want) {
            if let Some(mut mat) = materials.get_mut(&m.0) {
                mat.params.offset = want;
            }
        }
    }
}

const WGSL: &str = r#"
#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::{view, lights}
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
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> pass1: Pass1;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var pass1_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var pass1_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
#ifdef VERTEX_UVS_A
    var uv = in.uv + pass1.offset.xy;
#else
    var uv = pass1.offset.xy;
#endif
    if pass1.mode.x > 0.5 {
        let d = in.world_position.xyz - view.world_position;
        let n = normalize(in.world_normal);
        let r = normalize(d - 2.0 * dot(d, n) * n);
        uv = vec2<f32>(0.5 * (1.0 - r.z), 0.5 * (1.0 + r.y));
    }
    let t = textureSample(pass1_texture, pass1_sampler, uv);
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
    return vec4<f32>(c, a);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_register_kinds() {
        // 0x48: Cs x As + Cd; 0x68 with FIX 64: Cs x 0.5 + Cd; 0x58: Cs x Ad + Cd (As here);
        // 0x44: (Cs - Cd) x As + Cd, the alpha blend.
        assert_eq!(blend_of(Some(0x48)), (0, 1.0));
        assert_eq!(blend_of(Some(0x68 | (64 << 32))), (1, 0.5));
        assert_eq!(blend_of(Some(0x58)), (0, 1.0));
        assert_eq!(blend_of(Some(0x44)), (2, 1.0));
        assert_eq!(blend_of(None), (2, 1.0));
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
}
