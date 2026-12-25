//! Figures drawn see-through as one picture (SPEC-0046 Translucency, Fading objects): the hero and what he holds while
//! the camera is close behind him (SPEC-0027 Fade ramp), a Gelert Assassin's mirror copy as it comes in, and ghosts.
//! The original draws such a figure off-screen and blends the whole picture at level / 128, so only its nearest
//! surface shows. Here each part is first drawn into the depth buffer alone (`DepthVeil`), then blended at the level:
//! the face doesn't show through the back of the head.

use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ColorWrites, RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::pass1::Pass1Material;

static SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// How much nearer the blended parts are sorted than the figure's centre, and the depth draws farther (world units):
/// every part's depth is in before the first part is blended. (On the blended parts it is also a depth bias of so many
/// of the smallest steps, far below anything seen.)
const APART: f32 = 2.0;

pub struct FadePlugin;

impl Plugin for FadePlugin {
    fn build(&self, app: &mut App) {
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(WGSL, "neopets/depth_veil.wgsl"));
        let _ = SHADER.set(handle);
        app.add_plugins(MaterialPlugin::<DepthVeil>::default());
        app.add_systems(Update, fade_figures.after(crate::sync_attachments).after(crate::sync_hero_glows));
    }
}

/// A part's depth alone: no colour, its texture's holes left open.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct DepthVeil {
    #[texture(0)]
    #[sampler(1)]
    pub texture: Option<Handle<Image>>,
}

impl Material for DepthVeil {
    fn fragment_shader() -> ShaderRef {
        SHADER.get().map_or(ShaderRef::Default, |h| ShaderRef::Handle(h.clone()))
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        -APART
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
            depth.depth_write_enabled = Some(true);
        }
        if let Some(target) = descriptor.fragment.as_mut().and_then(|f| f.targets.get_mut(0)).and_then(|t| t.as_mut()) {
            target.blend = None;
            target.write_mask = ColorWrites::empty();
        }
        Ok(())
    }
}

/// A part's depth draw, a child of the part.
#[derive(Component)]
pub(crate) struct Veil;

/// A part being faded: what it is drawn with otherwise.
#[derive(Component)]
pub(crate) struct Faded(Option<Handle<StandardMaterial>>, Option<Handle<Pass1Material>>);

/// The part's own standard material, where it is drawn with another: the highlight material (its fade), a ghost's
/// blended one (its depth draw).
#[derive(Component)]
pub(crate) struct PlainLook(pub Handle<StandardMaterial>);

type PartLook<'a> = (Option<&'a MeshMaterial3d<StandardMaterial>>, Option<&'a MeshMaterial3d<Pass1Material>>, Option<&'a PlainLook>, Option<&'a Faded>);

/// The depth draws' materials, by the texture whose holes they keep.
#[derive(Default)]
struct Veils(HashMap<Option<AssetId<Image>>, Handle<DepthVeil>>);

impl Veils {
    /// The depth draw's material of a part with this material; none for a part that is see-through by itself.
    fn of(&mut self, own: &StandardMaterial, veils: &mut Assets<DepthVeil>) -> Option<Handle<DepthVeil>> {
        let texture = match own.alpha_mode {
            AlphaMode::Opaque => None,
            AlphaMode::Mask(_) | AlphaMode::AlphaToCoverage => own.base_color_texture.clone(),
            _ => return None,
        };
        Some(self.0.entry(texture.as_ref().map(|t| t.id())).or_insert_with(|| veils.add(DepthVeil { texture })).clone())
    }
}

/// Each frame: a figure whose level is below 128 has each part drawn with a see-through twin of its material and its
/// depth draw, and its second layer is hidden; whole again, the parts take their own materials back. In split screen,
/// in a scene and with any other camera the hero is whole. Ghosts blend by themselves (their level travels with the
/// skin), so they only get the depth draws.
///
/// Another system may take a part away in the same frame (the hero's outfit as it loads, a character that leaves), before
/// what is asked here is done: every change is one that lets a missing part be.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn fade_figures(
    mut commands: Commands,
    state: Option<Res<crate::PlayState>>,
    cameras: Query<&GlobalTransform, (With<crate::Orbit>, With<Camera3d>)>,
    heroes: Query<Entity, Or<(With<crate::HeroRoot>, With<crate::HeroItemRoot>)>>,
    characters: Query<(Entity, &crate::CharacterRoot)>,
    children: Query<&Children>,
    parts: Query<PartLook, Without<Veil>>,
    shapes: Query<(&Mesh3d, Option<&SkinnedMesh>)>,
    mut shown: Query<&mut Visibility, With<Veil>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut veil_materials: ResMut<Assets<DepthVeil>>,
    mut twins: Local<HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>>,
    mut veils: Local<Veils>,
    mut was: Local<Vec<Entity>>,
) {
    let Some(state) = state else { return };
    // The depth draw of one part, made once.
    let mut veil = |commands: &mut Commands, part: Entity, own: &StandardMaterial| {
        if children.get(part).is_ok_and(|c| c.iter().any(|k| shown.contains(k))) {
            return;
        }
        let Some(material) = veils.of(own, &mut veil_materials) else { return };
        let Ok((mesh, skin)) = shapes.get(part) else { return };
        let (mesh, skin) = (mesh.0.clone(), skin.cloned());
        commands.queue(move |world: &mut World| {
            if world.get_entity(part).is_err() {
                return;
            }
            let mut e = world.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, Visibility::Inherited, Veil, bevy::light::NotShadowCaster, ChildOf(part)));
            if let Some(s) = skin {
                e.insert((s, bevy::camera::visibility::NoFrustumCulling));
            }
        });
    };
    let mut figures: Vec<(Entity, i32)> = Vec::new();
    let camera = &state.play.player.camera;
    let hero = camera.fade as i32;
    if hero < 128 && crate::coop::on_screen(&state.play) == 1 && cameras.iter().next().is_some_and(|t| t.translation().distance(Vec3::from(camera.eye)) < 1.5) {
        figures.extend(heroes.iter().map(|e| (e, hero)));
    }
    let copies: Vec<(u64, i32)> = state.play.characters.iter().filter_map(|c| c.gelert.as_ref().filter(|g| g.fade < 128).map(|g| (c.id, g.fade))).collect();
    if !copies.is_empty() {
        figures.extend(characters.iter().filter_map(|(e, r)| copies.iter().find(|c| c.0 == r.0).map(|c| (e, c.1))));
    }
    let ghosts: Vec<(u64, bool)> = state.play.characters.iter().filter_map(|c| c.ghost.as_ref().map(|g| (c.id, g.opacity * 128.0 >= 1.0))).collect();
    let mut veiled: Vec<(Entity, bool)> = Vec::new();
    if !ghosts.is_empty() {
        for (root, r) in &characters {
            let Some(&(_, seen)) = ghosts.iter().find(|g| g.0 == r.0) else { continue };
            for d in children.iter_descendants(root) {
                if let Ok((_, _, Some(own), _)) = parts.get(d) {
                    if let Some(m) = materials.get(&own.0) {
                        veil(&mut commands, d, m);
                    }
                } else if parts.get(d).is_err() {
                    veiled.push((d, seen));
                }
            }
        }
    }
    if figures.is_empty() && was.is_empty() {
        // (A ghost at level 0 shows nothing, so it hides nothing either.)
        for (d, seen) in veiled {
            show(&mut shown, d, seen);
        }
        return;
    }
    // Whole again: the parts take their own materials back.
    was.retain(|e| {
        let on = figures.iter().any(|f| f.0 == *e);
        if !on {
            for d in children.iter_descendants(*e) {
                let Ok((_, _, _, faded)) = parts.get(d) else {
                    commands.entity(d).try_despawn();
                    continue;
                };
                let Some(f) = faded else { continue };
                let mut c = commands.entity(d);
                c.try_remove::<Faded>();
                match (&f.0, &f.1) {
                    (Some(m), _) => {
                        c.try_insert(MeshMaterial3d(m.clone()));
                    }
                    (None, Some(m)) => {
                        c.try_remove::<MeshMaterial3d<StandardMaterial>>().try_insert((MeshMaterial3d(m.clone()), Visibility::Inherited));
                    }
                    _ => {}
                }
            }
        }
        on
    });
    if figures.is_empty() {
        for (_, h) in twins.drain() {
            materials.remove(&h);
        }
    }
    for (root, level) in figures {
        if !was.contains(&root) {
            was.push(root);
        }
        for d in children.iter_descendants(root) {
            let Ok((standard, layer, plain, faded)) = parts.get(d) else {
                veiled.push((d, level > 0));
                continue;
            };
            let own = match faded {
                Some(f) => f.0.clone().or_else(|| plain.map(|p| p.0.clone())),
                None => standard.map(|m| m.0.clone()).or_else(|| plain.map(|p| p.0.clone())),
            };
            if faded.is_none() {
                let mut c = commands.entity(d);
                c.try_insert(Faded(standard.map(|m| m.0.clone()), layer.map(|m| m.0.clone())));
                if layer.is_some() {
                    c.try_remove::<MeshMaterial3d<Pass1Material>>();
                    if plain.is_none() {
                        c.try_insert(Visibility::Hidden);
                    }
                }
            }
            let Some(own) = own else { continue };
            let Some(m) = materials.get(&own) else { continue };
            veil(&mut commands, d, m);
            let alpha = m.base_color.alpha() * level as f32 / 128.0;
            let twin = match twins.get(&own.id()) {
                Some(h) => h.clone(),
                None => {
                    let mut m = m.clone();
                    m.alpha_mode = AlphaMode::Blend;
                    m.depth_bias = APART;
                    let h = materials.add(m);
                    twins.insert(own.id(), h.clone());
                    h
                }
            };
            if materials.get(&twin).is_some_and(|m| m.base_color.alpha() != alpha) {
                if let Some(mut m) = materials.get_mut(&twin) {
                    m.base_color.set_alpha(alpha);
                }
            }
            if standard.is_none_or(|m| m.0 != twin) {
                commands.entity(d).try_insert(MeshMaterial3d(twin));
            }
        }
    }
    for (d, seen) in veiled {
        show(&mut shown, d, seen);
    }
}

fn show(shown: &mut Query<&mut Visibility, With<Veil>>, d: Entity, seen: bool) {
    let want = if seen { Visibility::Inherited } else { Visibility::Hidden };
    if let Ok(mut v) = shown.get_mut(d) {
        if *v != want {
            *v = want;
        }
    }
}

const WGSL: &str = r#"
#import bevy_pbr::forward_io::VertexOutput

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var picture_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
#ifdef VERTEX_UVS_A
    if textureSample(picture, picture_sampler, in.uv).a < 0.5 {
        discard;
    }
#endif
    return vec4<f32>(0.0);
}
"#;
