//! Water reflections (this build's option, the Display page's Water reflections; not in the
//! original game).
//! A planar mirror: a second 3D camera renders the scene from the main camera's position mirrored
//! in the plane of the nearest water surface below (fitted to the water ahead of the camera, so it
//! tilts down a sloping river) into a texture, with Bevy's oblique near plane clipping
//! everything below the water (so the river bed does not block the view). Each flat water
//! surface (a scrolling, blended scene part whose normals point up: SPEC-0046 level water) gets
//! a twin drawn over it in its own render layer, which blends that texture in by a Fresnel term
//! (stronger at grazing angles, as on real water), with a slight ripple. Bevy's screen-space
//! reflections need its deferred renderer, which the game's forward materials do not use.
//! NEOPETS_WATER_REFLECT="strength,divisor,every" turns it on whatever the setting, for tuning:
//! the strength (default 1.2; 9 or more paints the twins magenta), the mirror's size as the
//! scene's divided by `divisor` (default 2), and a new mirror picture every `every` frames
//! (default 1).
use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};

/// The render layer of the reflection twins: seen by the main camera, not by the mirror.
pub const LAYER: usize = 6;

#[derive(Clone, Copy)]
pub struct Tuning {
    pub strength: f32,
    pub divisor: u32,
    pub every: u32,
    /// How far the mirror sees, in world units: what lies farther is culled from it.
    pub far: f32,
}

/// The tuning: NEOPETS_WATER_REFLECT's values, else the defaults; and whether that variable is set.
pub fn tuning() -> (Tuning, bool) {
    static S: std::sync::OnceLock<(Tuning, bool)> = std::sync::OnceLock::new();
    *S.get_or_init(|| {
        let v = crate::envs::var("NEOPETS_WATER_REFLECT").ok();
        let n: Vec<f32> = v.as_deref().unwrap_or("").split(',').filter_map(|t| t.trim().parse().ok()).collect();
        let at = |i: usize, d: f32| n.get(i).copied().unwrap_or(d);
        (Tuning { strength: at(0, 1.2), divisor: (at(1, 2.0) as u32).max(1), every: (at(2, 1.0) as u32).max(1), far: at(3, 0.0) }, v.is_some())
    })
}

fn on(display: &crate::display::DisplaySettings) -> bool {
    display.water_reflections || tuning().1
}

/// The worlds whose water takes no reflection: the Meridell sewers (SPEC-0058 walkthrough step
/// 12: packs 1152 and 1171), whose murky water the mirror painted pale (user report 215), and
/// the Market Town square (pack 991), whose fountain basins it painted pale too (user report
/// 295), and the Undead Draik's lair (pack 1096), where it glitched on the murky floor water
/// (user report 390, "can you disable water reflections here"). This build's own choice for its
/// own option.
pub const NO_REFLECTIONS: [u32; 4] = [1152, 1171, 991, 1096];

/// How near the water's edge the camera must be for the mirror to draw, in world units.
const NEAR: f32 = 150.0;

/// A reflection twin.
#[derive(Component)]
struct Twin;

/// The mirror camera.
#[derive(Component)]
pub struct MirrorCam;

/// A scrolling part already looked at.
#[derive(Component)]
struct Checked;

/// A flat water surface: its height and its extent across (centre x, z and radius).
#[derive(Component, Clone)]
struct Surface {
    height: f32,
    centre: Vec2,
    radius: f32,
    /// Its vertices in world space: a long water part can climb along its length (1023's moat
    /// part 1457 runs 600 units and rises from 22.7 to 25.0), so the mirror takes the height of
    /// the vertex nearest the camera (user reports 137 and 138: the mirror 2 units under the
    /// water there saw the ground's underside, and the water drew black).
    points: Vec<Vec3>,
}

impl Surface {
    /// The water's height near a point across.
    fn height_near(&self, at: Vec2) -> f32 {
        self.points.iter().min_by(|a, b| Vec2::new(a.x, a.z).distance_squared(at).total_cmp(&Vec2::new(b.x, b.z).distance_squared(at))).map_or(self.height, |p| p.y)
    }

    /// The water's plane near a point across, as a point on it and its normal (up): a
    /// least-squares fit y = a x + b z + c of the vertices weighted by nearness to `at` (a
    /// Gaussian of 25 units), its slope at most 0.6. 880's river runs down a slope (113 to 123
    /// over 40 units at (1520, -712)), where a level mirror matched only a strip of it (user
    /// report 329). Where too few vertices lie that near, or they lie along a line, the Gaussian
    /// widens to 50, 100 and 200 units, and only then is the plane level at `height_near`: 1023's
    /// river is a long part with its vertices far apart, rising 2 units along its length, and a
    /// level plane between its vertices took the reflection off the far river while a fitted one
    /// kept it, so turning the camera over it switched the reflection off and on (user reports
    /// 391 and 392). Also the Gaussian used, if any.
    fn plane_fit(&self, at: Vec2) -> ((Vec3, Vec3), Option<f64>) {
        for sigma in [25.0, 50.0, 100.0, 200.0] {
            if let Some(p) = self.fit(at, sigma) {
                return (p, Some(sigma));
            }
        }
        ((Vec3::new(at.x, self.height_near(at), at.y), Vec3::Y), None)
    }

    fn plane_near(&self, at: Vec2) -> (Vec3, Vec3) {
        self.plane_fit(at).0
    }

    /// The fit with a Gaussian of `sigma` units, if enough vertices lie near and spread across.
    fn fit(&self, at: Vec2, sigma: f64) -> Option<(Vec3, Vec3)> {
        let h = self.height_near(at);
        // Sums of w, w x, w z, w y, w x x, w x z, w z z, w x y, w z y, in coordinates about (at, h).
        let mut m = [0f64; 9];
        for p in &self.points {
            let (x, z, y) = ((p.x - at.x) as f64, (p.z - at.y) as f64, (p.y - h) as f64);
            let w = (-(x * x + z * z) / (2.0 * sigma * sigma)).exp();
            for (k, v) in [1.0, x, z, y, x * x, x * z, z * z, x * y, z * y].into_iter().enumerate() {
                m[k] += w * v;
            }
        }
        if m[0] < 3.0 {
            return None;
        }
        // The normal equations [xx xz x; xz zz z; x z 1] (a, b, c) = (xy, zy, y), by Cramer's rule.
        let a = [[m[4], m[5], m[1]], [m[5], m[6], m[2]], [m[1], m[2], m[0]]];
        let r = [m[7], m[8], m[3]];
        let det3 = |a: [[f64; 3]; 3]| a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0]) + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        let d = det3(a);
        // The vertices must spread across in both directions (the smaller spread at least 1/500
        // of the larger): vertices along one line leave the slope across it open.
        let (cxx, czz, cxz) = (m[4] / m[0] - (m[1] / m[0]).powi(2), m[6] / m[0] - (m[2] / m[0]).powi(2), m[5] / m[0] - m[1] * m[2] / (m[0] * m[0]));
        if cxx * czz - cxz * cxz < 0.002 * (cxx + czz).powi(2) || d.abs() < 1e-9 {
            return None;
        }
        let with = |k: usize| {
            let mut b = a;
            for (row, v) in b.iter_mut().zip(r) {
                row[k] = v;
            }
            det3(b) / d
        };
        let (mut ga, mut gb, c) = (with(0), with(1), with(2));
        let g = (ga * ga + gb * gb).sqrt();
        if g > 0.6 {
            ga *= 0.6 / g;
            gb *= 0.6 / g;
        }
        Some((Vec3::new(at.x, h + c as f32, at.y), Vec3::new(-ga as f32, 1.0, -gb as f32).normalize()))
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct ReflectMaterial {
    /// x: strength.
    #[uniform(0)]
    params: Vec4,
    #[texture(1)]
    #[sampler(2)]
    image: Handle<Image>,
    /// The mirror's plane: its normal and minus the normal's dot with a point on it (the twins
    /// fade away from it).
    #[uniform(3)]
    plane: Vec4,
}

static SHADER: std::sync::OnceLock<Handle<Shader>> = std::sync::OnceLock::new();

impl Material for ReflectMaterial {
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
        Ok(())
    }
}

#[derive(Resource, Default)]
struct Mirror {
    camera: Option<Entity>,
    image: Option<Handle<Image>>,
    size: UVec2,
    material: Option<Handle<ReflectMaterial>>,
}

pub struct WaterReflectPlugin;

impl Plugin for WaterReflectPlugin {
    fn build(&self, app: &mut App) {
        let handle = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(WGSL, "neopets/water_reflect.wgsl"));
        let _ = SHADER.set(handle);
        app.add_plugins(MaterialPlugin::<ReflectMaterial>::default())
            .init_resource::<Mirror>()
            .add_systems(Update, find_water)
            .add_systems(PostUpdate, place_mirror.before(bevy::transform::TransformSystems::Propagate));
    }
}

/// New scrolling parts: a flat, blended one is water and gets its reflection twin.
#[allow(clippy::type_complexity)]
fn find_water(
    mut commands: Commands,
    mut mirror: ResMut<Mirror>,
    mut images: ResMut<Assets<Image>>,
    mut reflect: ResMut<Assets<ReflectMaterial>>,
    display: Res<crate::display::DisplaySettings>,
    parts: Query<(Entity, &Mesh3d, &MeshMaterial3d<StandardMaterial>, &GlobalTransform, Option<&crate::draw_order::DrawRank>), (With<crate::UvScroll>, Without<Checked>)>,
    meshes: Res<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
) {
    if !on(&display) {
        return;
    }
    for (e, mesh, material, at, rank) in &parts {
        let Some(m) = meshes.get(&mesh.0) else { continue };
        commands.entity(e).insert(Checked);
        let trace = crate::envs::var_os("NEOPETS_TRACE_WATER").is_some();
        if !materials.get(&material.0).is_some_and(|x| matches!(x.alpha_mode, AlphaMode::Blend)) {
            if trace {
                println!("water skip: not blended ({:?})", materials.get(&material.0).map(|x| x.alpha_mode));
            }
            continue;
        }
        let (Some(bevy::mesh::VertexAttributeValues::Float32x3(p)), Some(bevy::mesh::VertexAttributeValues::Float32x3(n))) = (m.attribute(Mesh::ATTRIBUTE_POSITION), m.attribute(Mesh::ATTRIBUTE_NORMAL)) else { continue };
        if p.is_empty() || n.iter().map(|v| v[1]).sum::<f32>() / (n.len() as f32) < 0.9 {
            if trace {
                println!("water skip: normals not up ({} vertices)", p.len());
            }
            continue;
        }
        let world: Vec<Vec3> = p.iter().map(|q| at.transform_point(Vec3::from(*q))).collect();
        let (lo, hi) = world.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), q| (a.min(*q), b.max(*q)));
        // Up to 40 units: some water parts climb the bank a little at one side (1023's moat at
        // (157, 442) and (36, 467) reach from 22.7 to 25.0, user reports 135 and 136), and 880's
        // river runs down in rapids (109.6 to 122.9 at (1520, -712), 123.5 to 157.8 upstream; it
        // had no reflection, user report 329). The mirror is a plane fitted to the water ahead of
        // the camera (plane_near), and the shader fades the reflection out on water 1 to 3 units
        // off that plane.
        if hi.y - lo.y > 40.0 {
            if trace {
                println!("water skip: not flat ({:.1} to {:.1} at ({:.0}, {:.0}))", lo.y, hi.y, (lo.x + hi.x) / 2.0, (lo.z + hi.z) / 2.0);
            }
            continue;
        }
        let image = mirror.image.get_or_insert_with(|| images.add(Image::new_target_texture(16, 16, TextureFormat::Rgba8UnormSrgb, None))).clone();
        let mat = mirror.material.get_or_insert_with(|| reflect.add(ReflectMaterial { params: Vec4::new(tuning().0.strength, 0.0, 0.0, 0.0), image, plane: Vec4::Y })).clone();
        let centre = (lo + hi) / 2.0;
        // NEOPETS_TRACE_WATER: each water surface found (diagnostic).
        if crate::envs::var_os("NEOPETS_TRACE_WATER").is_some() {
            println!("water surface at ({:.0}, {:.1}, {:.0}), {:.0} x {:.0}, {} vertices", centre.x, centre.y, centre.z, hi.x - lo.x, hi.z - lo.z, world.len());
        }
        // The water's height is the median of its vertices' heights, so a lip up the bank does not
        // lift the mirror off the water.
        let mut heights: Vec<f32> = world.iter().map(|q| q.y).collect();
        heights.sort_by(f32::total_cmp);
        commands.entity(e).insert(Surface { height: heights[heights.len() / 2], centre: Vec2::new(centre.x, centre.z), radius: (Vec2::new(hi.x - lo.x, hi.z - lo.z) / 2.0).length(), points: world.clone() });
        // The twin draws straight after its water: the see-through parts keep the original's
        // order (draw_order.rs), whose even ranks leave the next odd one for a part's second pass.
        let mut twin = commands.spawn((Mesh3d(mesh.0.clone()), MeshMaterial3d(mat), Transform::IDENTITY, RenderLayers::layer(LAYER), bevy::light::NotShadowCaster, ChildOf(e), Twin));
        if let Some(r) = rank {
            twin.insert(crate::draw_order::DrawRank { pack: r.pack, rank: r.rank + 1 });
        }
    }
}

/// Each frame: the mirror under the nearest drawn water surface, or off.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn place_mirror(
    mut commands: Commands,
    mut mirror: ResMut<Mirror>,
    mut images: ResMut<Assets<Image>>,
    mut reflect: ResMut<Assets<ReflectMaterial>>,
    mains: Query<(Entity, &Camera, &Transform, &Projection, Option<&AmbientLight>, Option<&RenderLayers>), (With<Camera3d>, Without<MirrorCam>)>,
    mut mirrors: Query<(&mut Camera, &mut Transform, &mut Projection), With<MirrorCam>>,
    surfaces: Query<(&Surface, &InheritedVisibility)>,
    display: Res<crate::display::DisplaySettings>,
    mut twins: Query<&mut Visibility, With<Twin>>,
    mut frame: Local<u32>,
    mut near_water: Local<bool>,
    mut eased: Local<Option<(Vec3, Vec3)>>,
    time: Res<Time>,
    state: Option<Res<crate::PlayState>>,
) {
    let here = state.as_ref().map(|s| s.play.world.pack);
    let enabled = on(&display) && !here.is_some_and(|p| NO_REFLECTIONS.contains(&p));
    // The twins show only while the mirror draws (a stale picture would show otherwise).
    let mut show_twins = |shown: bool| {
        let tw = if shown { Visibility::Inherited } else { Visibility::Hidden };
        for mut v in &mut twins {
            if *v != tw {
                *v = tw;
            }
        }
    };
    if !enabled {
        show_twins(false);
    }
    let Some((main, cam, at, projection, ambient, layers)) = mains.iter().find(|(_, c, ..)| c.order == 0) else { return };
    if layers.is_none() {
        commands.entity(main).insert(RenderLayers::from_layers(&[0, LAYER]));
    }
    let Some(image) = mirror.image.clone() else { return };
    // Half the scene's size, in its shape.
    let size = cam.physical_target_size().map_or(UVec2::new(16, 16), |s| (s / tuning().0.divisor).max(UVec2::splat(16)));
    let resized = mirror.size != size;
    if resized {
        mirror.size = size;
        let handle = images.add(Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None));
        images.remove(&image);
        mirror.image = Some(handle.clone());
        if let Some(mut m) = mirror.material.as_ref().and_then(|m| reflect.get_mut(m)) {
            m.image = handle;
        }
    }
    let Some(target) = mirror.image.clone() else { return };
    let Some(camera) = mirror.camera else {
        let e = commands
            .spawn((
                Camera3d::default(),
                Camera { order: -1, is_active: false, ..default() },
                RenderTarget::from(target),
                bevy::core_pipeline::tonemapping::Tonemapping::None,
                Msaa::Off,
                bevy::light::cluster::ClusterConfig::Single,
                Projection::Perspective(PerspectiveProjection::default()),
                Transform::default(),
                RenderLayers::layer(0),
                MirrorCam,
            ))
            .id();
        mirror.camera = Some(e);
        return;
    };
    if resized {
        commands.entity(camera).insert(RenderTarget::from(target));
    }
    if let Some(a) = ambient {
        commands.entity(camera).insert(a.clone());
    }
    let Ok((mut mc, mut mt, mut mp)) = mirrors.get_mut(camera) else { return };
    // Off, or between the frames that draw a new mirror picture: the mirror does not render.
    *frame = frame.wrapping_add(1);
    if !enabled || *frame % tuning().0.every != 0 {
        if mc.is_active {
            mc.is_active = false;
        }
        if !enabled {
            *eased = None;
        }
        return;
    }
    // The nearest drawn surface below the camera: the nearest across (0 inside its extent) plus
    // how far below the eye it lies, so 880's river under the camera wins over the sea 80 units
    // below whose 3000-unit extent also takes the camera in (user report 329: the mirror stood
    // at the sea's height and the river took no reflection).
    let eye = at.translation;
    let across = |s: &Surface| Vec2::new(eye.x, eye.z).distance(s.centre) - s.radius;
    let rank = |s: &Surface| across(s).max(0.0) + (eye.y - s.height_near(Vec2::new(eye.x, eye.z)));
    // Among the surfaces shown, in view or not: one behind the camera going out of view swapped the plane as the
    // camera turned (user reports 391 and 392, "the reflections on it flickers when I move the camera around").
    let near = surfaces.iter().filter(|(s, v)| v.get() && s.height_near(Vec2::new(eye.x, eye.z)) < eye.y).min_by(|(a, _), (b, _)| rank(a).total_cmp(&rank(b)));
    // The mirror draws only within NEAR of the water's edge (off past NEAR + 20, so it does not
    // flicker at the edge): its cost is a second view of the scene, about 1.1 ms a frame whatever
    // its size, and water farther off is a sliver whose reflection cannot be told apart.
    let gap = near.map(|(s, _)| across(s));
    *near_water = gap.is_some_and(|g| g < if *near_water { NEAR + 20.0 } else { NEAR });
    let (Some((s, _)), true) = (near, *near_water) else {
        if mc.is_active {
            mc.is_active = false;
        }
        show_twins(false);
        *eased = None;
        return;
    };
    if !mc.is_active {
        mc.is_active = true;
    }
    show_twins(true);
    let f = at.forward().as_vec3();
    let u = at.up().as_vec3();
    // The mirror's plane: the water's, fitted where the camera is (so it follows a sloping river); level under the
    // camera when the camera would not be well above it. It was fitted 20 units ahead along the view, so turning the
    // camera over water at two heights (1023's river) swung the plane between them
    // and the water off it lost its reflection, frame to frame (user reports 391 and 392). It now eases toward each
    // new fit over about a third of a second, so walking along a river blends it instead of jumping; a fit more than
    // 10 units from the last (another water, a new world) is taken at once.
    let level = (Vec3::new(eye.x, s.height_near(Vec2::new(eye.x, eye.z)), eye.z), Vec3::Y);
    // NEOPETS_TRACE_WATER_FIT: once per surface the mirror takes, the plane fitted at points 0 to 40 units round the
    // camera (a grid 5 apart): how many fit with each Gaussian and how many are level, and the fitted planes' heights
    // at the surface's farthest vertex from the camera, as with a 25-unit Gaussian alone (before reports 391 and 392)
    // and now (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_WATER_FIT").is_some() {
        static SEEN: std::sync::Mutex<Vec<(i32, i32)>> = std::sync::Mutex::new(Vec::new());
        let key = (s.centre.x as i32, s.centre.y as i32);
        if SEEN.lock().is_ok_and(|mut v| !v.contains(&key) && {
            v.push(key);
            true
        }) {
            let far = s.points.iter().copied().max_by(|a, b| Vec2::new(a.x - eye.x, a.z - eye.z).length().total_cmp(&Vec2::new(b.x - eye.x, b.z - eye.z).length())).unwrap_or(eye);
            let at_far = |(q, m): (Vec3, Vec3)| q.y - (m.x * (far.x - q.x) + m.z * (far.z - q.z)) / m.y.max(0.1);
            let (mut counts, mut old_level) = ([0u32; 5], 0u32);
            let (mut old_h, mut new_h) = ((f32::MAX, f32::MIN), (f32::MAX, f32::MIN));
            for i in -8..=8 {
                for j in -8..=8 {
                    let p = Vec2::new(eye.x + i as f32 * 5.0, eye.z + j as f32 * 5.0);
                    let (plane, sigma) = s.plane_fit(p);
                    counts[match sigma {
                        Some(25.0) => 0,
                        Some(50.0) => 1,
                        Some(100.0) => 2,
                        Some(_) => 3,
                        None => 4,
                    }] += 1;
                    let old = s.fit(p, 25.0).unwrap_or((Vec3::new(p.x, s.height_near(p), p.y), Vec3::Y));
                    old_level += u32::from(sigma != Some(25.0));
                    let (a, b) = (at_far(old), at_far(plane));
                    old_h = (old_h.0.min(a), old_h.1.max(a));
                    new_h = (new_h.0.min(b), new_h.1.max(b));
                }
            }
            println!("water fit round ({:.0}, {:.0}) on the surface at ({:.0}, {:.0}), {} vertices: by 25 {}, 50 {}, 100 {}, 200 {}, level {}; its far vertex at ({:.0}, {:.1}, {:.0}): the planes there {:.1} to {:.1} (25 alone, level at {old_level} points: {:.1} to {:.1})",
                eye.x, eye.z, s.centre.x, s.centre.y, s.points.len(), counts[0], counts[1], counts[2], counts[3], counts[4], far.x, far.y, far.z, new_h.0, new_h.1, old_h.0, old_h.1);
        }
    }
    let (p0, n) = if crate::envs::var_os("NEOPETS_WATER_ONE_HEIGHT").is_some() {
        (Vec3::new(eye.x, s.height, eye.z), Vec3::Y)
    } else {
        let (q, m) = s.plane_near(Vec2::new(eye.x, eye.z));
        if (eye - q).dot(m) > 1.0 { (q, m) } else { level }
    };
    let at_eye = |(q, m): (Vec3, Vec3)| q.y - (m.x * (eye.x - q.x) + m.z * (eye.z - q.z)) / m.y.max(0.1);
    let target = at_eye((p0, n));
    let (p0, n) = match *eased {
        Some(was) if (at_eye(was) - target).abs() <= 10.0 => {
            let k = 1.0 - (-time.delta_secs() / 0.3).exp();
            let h = at_eye(was) + (target - at_eye(was)) * k;
            (Vec3::new(eye.x, h, eye.z), was.1.lerp(n, k).normalize_or(Vec3::Y))
        }
        _ => (p0, n),
    };
    *eased = Some((p0, n));
    let h = p0.y;
    // The plane for the shader's fade: one mirror picture is shared by every water surface's
    // twin, so water at another height (880's small pool at 123.2 beside the river at 110)
    // showed a picture made for a different plane, pale sky or black (user reports 328 and 329);
    // the twins now fade out from 1 to 3 units off this plane.
    let plane = n.extend(-n.dot(p0));
    if let Some(handle) = mirror.material.clone() {
        if reflect.get(&handle).is_some_and(|m| m.plane.distance(plane) > 0.001) {
            if let Some(mut m) = reflect.get_mut(&handle) {
                m.plane = plane;
            }
        }
    }
    // NEOPETS_TRACE_WATER: the mirror's surface and size about once a second (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_WATER").is_some() && (eye.x * 7.0 + eye.z).fract().abs() < 1.0 {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 0 {
            println!("mirror: water at {h:.1} normal {n:.3?} centre {:?}, eye {eye:?}, target {:?}, active {}", s.centre, mirror.size, mc.is_active);
        }
    }
    // The camera reflected in the plane.
    let flip = |v: Vec3| v - 2.0 * v.dot(n) * n;
    let t = Transform::from_translation(eye - 2.0 * (eye - p0).dot(n) * n).looking_to(flip(f), flip(u));
    // Bevy's oblique near plane: the water plane in the mirror's view space, its normal up (away
    // from the mirror, toward what it keeps), a little above the surface so the water itself is
    // left out of its own reflection.
    let view = t.to_matrix().inverse();
    let nv = (t.rotation.inverse() * n).normalize();
    let q = view.transform_point3(p0 + n * 0.1);
    let plane = nv.extend(-nv.dot(q));
    let mut p = match projection {
        Projection::Perspective(p) => p.clone(),
        _ => PerspectiveProjection::default(),
    };
    p.near_clip_plane = plane;
    if tuning().0.far > 0.0 {
        p.far = tuning().0.far;
    }
    *mt = t;
    *mp = Projection::Perspective(p);
}

const WGSL: &str = r#"
#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::{view, globals}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> params: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var mirror: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var mirror_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var<uniform> plane: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // A strength of 9 or more paints the twins magenta (diagnostic).
    if params.x >= 9.0 {
        return vec4<f32>(1.0, 0.0, 1.0, 1.0);
    }
    // The mirror was drawn with a plain (not mirrored) camera, so its picture is the reflection
    // flipped left to right.
    var uv = (in.position.xy - view.viewport.xy) / view.viewport.zw;
    uv.x = 1.0 - uv.x;
    // A slight moving ripple.
    let w = in.world_position.xz;
    let t = globals.time;
    uv += vec2<f32>(sin(w.x * 0.9 + t * 1.6) + sin(w.y * 1.3 - t * 1.1), cos(w.y * 0.8 + t * 1.4) + cos(w.x * 1.1 + t * 0.9)) * 0.0025;
    let r = textureSample(mirror, mirror_sampler, clamp(uv, vec2<f32>(0.001), vec2<f32>(0.999))).rgb;
    // Fresnel (Schlick): more reflection at grazing angles.
    let v = normalize(view.world_position - in.world_position.xyz);
    let c = clamp(abs(v.y), 0.0, 1.0);
    let fres = 0.15 + 0.85 * pow(1.0 - c, 4.0);
    // Only water near the mirror's plane takes its picture: full within 1 unit of it, none past
    // 3 (the mirror is one plane; water at other heights would show a picture made for another
    // plane).
    let near_plane = 1.0 - smoothstep(1.0, 3.0, abs(dot(plane.xyz, in.world_position.xyz) + plane.w));
    return vec4<f32>(r, clamp(params.x * fres, 0.0, 1.0) * near_plane);
}
"#;


#[cfg(test)]
mod tests {
    use super::*;

    /// Report 391/392: a long river part with its vertices 60 units apart along it, rising 2.4 over 600 units. Between
    /// its vertex rows a 25-unit Gaussian has too few vertices and a level plane would sit 2.4 under its far end; the
    /// widened fit follows the rise everywhere along it, so the far water stays on the mirror's plane.
    #[test]
    fn a_sparse_rising_river_is_fitted_between_its_vertices() {
        let mut points = Vec::new();
        for k in 0..=10 {
            let z = k as f32 * 60.0;
            for x in [-12.0, 12.0] {
                points.push(Vec3::new(x, 22.7 + 2.4 * z / 600.0, z));
            }
        }
        let s = Surface { height: 23.9, centre: Vec2::new(0.0, 300.0), radius: 300.0, points };
        let far = Vec3::new(0.0, 25.1, 600.0);
        for z in [30.0, 90.0, 150.0, 330.0] {
            let at = Vec2::new(0.0, z);
            assert!(s.fit(at, 25.0).is_none(), "{z}: the old fit had enough vertices");
            let ((q, m), sigma) = s.plane_fit(at);
            assert!(sigma.is_some(), "{z}: level");
            let h = q.y - (m.x * (far.x - q.x) + m.z * (far.z - q.z)) / m.y;
            assert!((h - far.y).abs() < 0.5, "{z}: the plane at the far end is {h}");
        }
        // Water with its vertices 10 apart keeps the 25-unit fit, as before (880's river).
        let grid: Vec<Vec3> = (0..11).flat_map(|i| (0..11).map(move |j| Vec3::new(i as f32 * 10.0, 110.0 + j as f32 * 0.25, j as f32 * 10.0))).collect();
        let s = Surface { height: 111.25, centre: Vec2::new(50.0, 50.0), radius: 70.0, points: grid };
        let ((q, m), sigma) = s.plane_fit(Vec2::new(50.0, 50.0));
        assert_eq!(sigma, Some(25.0));
        assert!((q.y - 111.25).abs() < 0.01 && (m.z / m.y + 0.025).abs() < 0.001, "{q} {m}");
    }
}
