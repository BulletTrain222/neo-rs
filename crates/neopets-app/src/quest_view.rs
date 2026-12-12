//! The level editor's quests on the screen, and the user's worlds' floors (docs/LEVEL-EDITOR.md, parts 5 and 6;
//! this build's own feature and art, from no spec). The quest list sits at the top right while the game is played:
//! each quest's name and its step's text (play/quests.rs `quest_lines`), a done quest ticked and greyed for a while
//! and then left off. A "New quest" or "Quest complete" note shows at the top middle for a few seconds.
use bevy::prelude::*;

use crate::PlayState;

/// The quest list's box, its text, and the note's row and text.
#[derive(Component)]
pub struct QuestList;
#[derive(Component)]
pub struct QuestListText;
#[derive(Component)]
pub struct QuestNote;
#[derive(Component)]
pub struct QuestNoteText;

/// How many quests the list shows at most (the newest), and how long a done quest stays on it (seconds of play).
const SHOWN: usize = 5;
const DONE_STAYS: f32 = 8.0;
/// The list's box: at most this wide (its padding inside it), the padding, and its text's size, in Bevy's default
/// font (text_fit.rs measures the counters' lines by these).
pub(crate) const LIST_WIDTH: f32 = 360.0;
pub(crate) const LIST_PADDING: f32 = 10.0;
pub(crate) const LIST_FONT_PX: f32 = 19.0;

/// What the list showed last, to rebuild its text only when it changes; and when each done quest was first seen
/// done.
#[derive(Default)]
pub struct Shown {
    text: String,
    note: String,
    done_at: std::collections::HashMap<String, f32>,
}

/// Each frame: the quest list and the note, while a game is played (not over a menu page, in the level editor or
/// with the HUD hidden).
#[allow(clippy::too_many_arguments)]
pub fn show_quests(
    mut commands: Commands,
    time: Res<Time<Real>>,
    play: Option<Res<PlayState>>,
    dev: Res<crate::dev_menu::DevMenu>,
    menu: Option<Res<crate::menu_view::Menu>>,
    mut lists: Query<(Entity, &mut Visibility), (With<QuestList>, Without<QuestNote>)>,
    mut list_text: Query<&mut Text, (With<QuestListText>, Without<QuestNoteText>)>,
    mut notes: Query<(Entity, &mut Visibility), (With<QuestNote>, Without<QuestList>)>,
    mut note_text: Query<&mut Text, (With<QuestNoteText>, Without<QuestListText>)>,
    mut shown: Local<Shown>,
) {
    let now = time.elapsed_secs();
    let playing = play.as_ref().is_some_and(|_| menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY)) && !dev.editor_open && !dev.debug.hide_hud;
    // The list's text: the newest quests, a done one for DONE_STAYS seconds after it was first seen done.
    let mut text = String::new();
    let mut note = String::new();
    if let Some(p) = play.as_ref().filter(|_| playing) {
        let lines = p.play.quest_lines();
        let mut keep = Vec::new();
        for (name, step, done) in lines.iter().rev() {
            if *done {
                let at = *shown.done_at.entry(name.clone()).or_insert(now);
                if now - at > DONE_STAYS {
                    continue;
                }
            } else {
                shown.done_at.remove(name);
            }
            keep.push((name, step, *done));
            if keep.len() == SHOWN {
                break;
            }
        }
        for (k, (name, step, done)) in keep.iter().rev().enumerate() {
            if k > 0 {
                text.push_str("\n\n");
            }
            if *done {
                text.push_str(&format!("[done] {name}"));
            } else {
                text.push_str(name);
                if !step.is_empty() {
                    text.push('\n');
                    text.push_str(step);
                }
            }
        }
        // The `counter` lines above the quests.
        let counters = p.play.counter_lines();
        if !counters.is_empty() {
            let c = counters.join("\n");
            text = if text.is_empty() { c } else { format!("{c}\n\n{text}") };
        }
        // The Whinny races mod's bet and places while a race runs (play/race.rs), above all.
        let mut race = p.play.race_lines();
        // The Crokabek Shoot's round, score and shots while a game is under way (play/gallery.rs).
        race.extend(p.play.gallery_lines());
        if !race.is_empty() {
            let r = race.join("\n");
            text = if text.is_empty() { r } else { format!("{r}\n\n{text}") };
        }
        note = p.play.quest_banner_text().unwrap_or("").to_string();
    }
    // The list.
    match lists.iter_mut().next() {
        Some((e, mut v)) => {
            if text.is_empty() {
                if *v != Visibility::Hidden {
                    *v = Visibility::Hidden;
                }
            } else {
                *v = Visibility::Inherited;
                if shown.text != text {
                    if let Some(mut t) = list_text.iter_mut().next() {
                        t.0 = text.clone();
                    }
                }
            }
            let _ = e;
        }
        None if !text.is_empty() => {
            commands
                .spawn((
                    Node { position_type: PositionType::Absolute, top: px(96), right: px(24), max_width: px(LIST_WIDTH), padding: UiRect::all(px(LIST_PADDING)), border_radius: BorderRadius::all(px(6)), ..default() },
                    BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.55)),
                    GlobalZIndex(900),
                    QuestList,
                ))
                .with_children(|b| {
                    b.spawn((Text::new(text.clone()), TextFont { font_size: bevy::text::FontSize::Px(LIST_FONT_PX), ..default() }, TextColor(Color::srgb(1.0, 0.95, 0.75)), QuestListText));
                });
        }
        None => {}
    }
    shown.text = text;
    // The note.
    match notes.iter_mut().next() {
        Some((_, mut v)) => {
            if note.is_empty() {
                if *v != Visibility::Hidden {
                    *v = Visibility::Hidden;
                }
            } else {
                *v = Visibility::Inherited;
                if shown.note != note {
                    if let Some(mut t) = note_text.iter_mut().next() {
                        t.0 = note.clone();
                    }
                }
            }
        }
        None if !note.is_empty() => {
            commands
                .spawn((
                    Node { position_type: PositionType::Absolute, top: px(150), left: px(0), width: percent(100), justify_content: JustifyContent::Center, ..default() },
                    GlobalZIndex(901),
                    QuestNote,
                ))
                .with_children(|row| {
                    row.spawn((
                        Text::new(note.clone()),
                        TextFont { font_size: bevy::text::FontSize::Px(34.0), ..default() },
                        TextColor(Color::srgb(1.0, 0.85, 0.3)),
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                        Node { padding: UiRect::axes(px(18), px(8)), ..default() },
                        QuestNoteText,
                    ));
                });
        }
        None => {}
    }
    shown.note = note;
}

/// A small value-noise picture for a ground: `GROUNDS[ground]`'s colours, with speckles, repeating.
pub(crate) fn ground_image(ground: u32) -> Image {
    const N: u32 = 128;
    // (dark, light, speck) colours and how tiled the floor looks (stone and dark have joints).
    let (a, b, speck, tiled): ([f32; 3], [f32; 3], [f32; 3], bool) = match ground {
        1 => ([0.24, 0.42, 0.16], [0.36, 0.58, 0.22], [0.48, 0.66, 0.26], false),
        2 => ([0.74, 0.64, 0.44], [0.86, 0.77, 0.55], [0.66, 0.56, 0.38], false),
        3 => ([0.82, 0.86, 0.92], [0.95, 0.97, 1.0], [0.75, 0.80, 0.90], false),
        4 => ([0.33, 0.24, 0.16], [0.45, 0.34, 0.23], [0.28, 0.20, 0.13], false),
        5 => ([0.13, 0.13, 0.15], [0.20, 0.20, 0.23], [0.26, 0.26, 0.30], true),
        _ => ([0.41, 0.44, 0.39], [0.50, 0.53, 0.47], [0.36, 0.38, 0.34], true),
    };
    let hash = |x: u32, y: u32, s: u32| {
        let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
        h ^= h >> 13;
        h = h.wrapping_mul(0x5bd1_e995);
        h ^= h >> 15;
        (h & 0xFFFF) as f32 / 65535.0
    };
    // Smooth noise on a grid of `cell` pixels, wrapping at N.
    let noise = |x: u32, y: u32, cell: u32, s: u32| {
        let (gx, gy) = (x / cell, y / cell);
        let (fx, fy) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
        let g = N / cell;
        let v = |i: u32, j: u32| hash(i % g, j % g, s);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let top = v(gx, gy) * (1.0 - sx) + v(gx + 1, gy) * sx;
        let bottom = v(gx, gy + 1) * (1.0 - sx) + v(gx + 1, gy + 1) * sx;
        top * (1.0 - sy) + bottom * sy
    };
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let t = 0.55 * noise(x, y, 32, 1) + 0.3 * noise(x, y, 8, 2) + 0.15 * noise(x, y, 4, 3);
            let mut c = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
            if hash(x, y, 7) > 0.93 {
                c = speck;
            }
            if tiled && (x % 32 == 0 || y % 32 == 0) {
                c = c.map(|v| v * 0.8);
            }
            rgba.extend(c.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            rgba.push(255);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N, N, rgba));
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    image.sampler = crate::graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Half the width of a user's world's floor.
const HALF: f32 = neopets_sim::terrain::HALF;

/// A user's world's floor: a plane 1200 units across at height 0 (the flat world's floor), in its ground's look; and
/// its land, the ground its hills make (built by `sync_land`, the floor then having holes where the land is).
pub fn spawn_floor(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, part: impl Component + Copy, ground: u32) {
    let floor = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(ground_image(ground))),
        perceptual_roughness: 1.0,
        reflectance: if ground == 3 { 0.3 } else { 0.08 },
        // One picture covers 16 units.
        uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(2.0 * HALF / 16.0)),
        ..default()
    });
    let (plain, land) = land_meshes(&[], &[]);
    commands.spawn((Mesh3d(meshes.add(plain)), MeshMaterial3d(floor.clone()), Transform::IDENTITY, bevy::light::NotShadowCaster, part, FloorMesh));
    commands.spawn((Mesh3d(meshes.add(land)), MeshMaterial3d(floor), Transform::IDENTITY, Visibility::Hidden, part, LandMesh));
}

/// A user's world's floor, and its land.
#[derive(Component)]
pub struct FloorMesh;
#[derive(Component)]
pub struct LandMesh;

/// Each frame: when a user's world's hills or lamps change (or its floor is made again), its floor and land are built
/// again. The land's grid also lies under each lamp's light (to 0.9 of its radius), so the lamps shade the ground at
/// many corners there (`light_lamps`).
#[allow(clippy::type_complexity)]
pub fn sync_land(play: Option<Res<crate::PlayState>>, floors: Query<(Entity, &Mesh3d), With<FloorMesh>>, mut lands: Query<(&Mesh3d, &mut Visibility), With<LandMesh>>, mut meshes: ResMut<Assets<Mesh>>, mut built: Local<Option<(Entity, u64, Vec<[f32; 4]>)>>) {
    let Some(play) = play else { return };
    let w = &play.play.world;
    let Some((floor, floor_mesh)) = floors.iter().next() else {
        *built = None;
        return;
    };
    let Some((land_mesh, mut vis)) = lands.iter_mut().next() else { return };
    let user = crate::play::quests::is_user_world(w.pack);
    let lamps = lamp_squares(w);
    if built.as_ref().is_some_and(|(f, g, l)| *f == floor && *g == w.land_gen && *l == lamps) {
        return;
    }
    let hills: &[neopets_sim::level_edit::Hill] = if user { &w.user_hills } else { &[] };
    // With sculpted ground, the terrain's pieces (`sync_terrain`) are the whole floor and its hills.
    let terrain = w.flat_land().is_some_and(|l| l.terrain.is_some());
    let (plain, land) = if terrain { (tiny_mesh(), tiny_mesh()) } else { land_meshes(hills, &lamps) };
    if let Some(mut m) = meshes.get_mut(&floor_mesh.0) {
        *m = plain;
    }
    if let Some(mut m) = meshes.get_mut(&land_mesh.0) {
        *m = land;
    }
    *vis = if terrain || (hills.is_empty() && lamps.is_empty()) { Visibility::Hidden } else { Visibility::Visible };
    *built = Some((floor, w.land_gen, lamps));
}

/// The squares a user's world's lamps light (0.9 of their radius each way; none in a disc world), and its light zones
/// with a sun or an ambient (their box however turned, and their fade): the ground's grid lies under them so they
/// shade it at many corners.
fn lamp_squares(w: &crate::play::World) -> Vec<[f32; 4]> {
    if !crate::play::quests::is_user_world(w.pack) {
        return Vec::new();
    }
    let lamps = w.user_looks.lamps.iter().map(|(_, l)| {
        let r = 0.9 * l.radius;
        [l.place.at[0] - r, l.place.at[2] - r, l.place.at[0] + r, l.place.at[2] + r]
    });
    let zones = w.user_looks.light_zones.iter().filter(|(_, z)| z.lights_ground()).map(|(_, z)| {
        let r = 0.5 * (z.place.size[0] * z.place.size[0] + z.place.size[2] * z.place.size[2]).sqrt() + z.fade;
        [z.place.at[0] - r, z.place.at[2] - r, z.place.at[0] + r, z.place.at[2] + r]
    });
    lamps.chain(zones).collect()
}

/// One triangle far under the floor: a mesh that shows nothing.
fn tiny_mesh() -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, -1000.0, 0.0], [0.0, -1000.0, 0.01], [0.01, -1000.0, 0.0]]);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3]);
    m.insert_indices(Indices::U32(vec![0, 1, 2]));
    m
}

/// How many units a piece of a user's world's sculpted ground covers each way: a block of the terrain's heights.
const CHUNK: f32 = neopets_sim::terrain::BLOCK;

/// A piece of a user's world's sculpted ground (docs/EDITOR-ROADMAP.md part 32): a square of `CHUNK` units, by its
/// number each way; a child of the floor.
#[derive(Component)]
pub struct TerrainChunk(pub(crate) i32, pub(crate) i32);

/// What a terrain piece was built from: its spacing, the terrain's blocks round it (shared, so a block changed is a
/// different one), the hills over it and whether a lamp lights it.
#[derive(Clone, Default)]
struct ChunkFrom {
    cell: f32,
    blocks: Vec<Option<std::sync::Arc<Vec<f32>>>>,
    hills: Vec<neopets_sim::level_edit::Hill>,
    lamp: bool,
}

impl ChunkFrom {
    fn same(&self, o: &ChunkFrom) -> bool {
        self.cell == o.cell
            && self.hills == o.hills
            && self.lamp == o.lamp
            && self.blocks.len() == o.blocks.len()
            && self.blocks.iter().zip(&o.blocks).all(|(a, b)| match (a, b) {
                (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            })
    }

    /// Whether it is flat, unlit floor (two triangles do).
    fn plain(&self) -> bool {
        self.blocks.iter().all(Option::is_none) && self.hills.is_empty() && !self.lamp
    }
}

/// The floor a terrain piece was last built under and what each piece was built from.
#[derive(Default)]
pub struct TerrainBuilt {
    floor: Option<Entity>,
    land_gen: u64,
    lamps: Vec<[f32; 4]>,
    from: std::collections::HashMap<(i32, i32), ChunkFrom>,
}

/// Each frame: a user's flat world's sculpted ground, as pieces of `CHUNK` units over the whole floor (children of
/// the floor, in its look), each built again only when the terrain's heights round it, the hills over it or the lamps
/// over it change. Flat pieces with no lamp over them are two triangles; the others have a corner at each of the
/// terrain's points, on the land (the terrain and the hills), lit as the ground is. Gone with the terrain.
#[allow(clippy::type_complexity)]
pub fn sync_terrain(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    floors: Query<(Entity, &MeshMaterial3d<StandardMaterial>), With<FloorMesh>>,
    chunks: Query<(Entity, &TerrainChunk, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut built: Local<TerrainBuilt>,
) {
    let floor = floors.iter().next();
    let land = play.as_ref().and_then(|p| p.play.world.flat_land()).filter(|l| l.terrain.is_some());
    let (Some((floor, material)), Some(land), Some(play)) = (floor, land, play.as_ref()) else {
        for (e, ..) in &chunks {
            commands.entity(e).despawn();
        }
        *built = TerrainBuilt::default();
        return;
    };
    let w = &play.play.world;
    let lamps = lamp_squares(w);
    if built.floor != Some(floor) {
        // A new floor: the pieces went with the old one.
        *built = TerrainBuilt { floor: Some(floor), land_gen: u64::MAX, ..default() };
    }
    if built.land_gen == w.land_gen && built.lamps == lamps {
        return;
    }
    let Some(t) = land.terrain else { return };
    let have: std::collections::HashMap<(i32, i32), (Entity, AssetId<Mesh>)> = chunks.iter().map(|(e, c, m)| ((c.0, c.1), (e, m.id()))).collect();
    let n = (HALF / CHUNK).round() as i32;
    let hill_squares: Vec<(neopets_sim::level_edit::Hill, [f32; 4])> = land.hills.iter().filter(|h| !h.is_rock()).map(|h| (*h, h.bounds())).collect();
    let meets = |a: [f32; 4], b: [f32; 4]| a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
    for cz in -n..n {
        for cx in -n..n {
            let square = [cx as f32 * CHUNK - 0.1, cz as f32 * CHUNK - 0.1, (cx + 1) as f32 * CHUNK + 0.1, (cz + 1) as f32 * CHUNK + 0.1];
            let from = ChunkFrom {
                cell: t.cell,
                blocks: (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz))).map(|(dx, dz)| t.block(cx + dx, cz + dz).cloned()).collect(),
                hills: hill_squares.iter().filter(|(_, b)| meets(*b, square)).map(|(h, _)| *h).collect(),
                lamp: lamps.iter().any(|l| meets(*l, square)),
            };
            let had = have.get(&(cx, cz));
            if had.is_some() && built.from.get(&(cx, cz)).is_some_and(|f| f.same(&from)) {
                continue;
            }
            let mesh = chunk_mesh(land, cx, cz, if from.plain() { CHUNK } else { t.cell });
            match had {
                Some((_, id)) => {
                    if let Some(mut m) = meshes.get_mut(*id) {
                        *m = mesh;
                    }
                }
                None => {
                    let child = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material.0.clone()), Transform::IDENTITY, TerrainChunk(cx, cz))).id();
                    commands.entity(floor).add_child(child);
                }
            }
            built.from.insert((cx, cz), from);
        }
    }
    built.land_gen = w.land_gen;
    built.lamps = lamps;
}

/// A terrain piece's mesh: the square of `CHUNK` units at number (cx, cz), a corner every `step` units on the land,
/// two triangles a square split from its low corner to its high one (as `Terrain::height` has it), the floor's
/// picture over it as over the floor.
fn chunk_mesh(land: neopets_sim::level_edit::Land, cx: i32, cz: i32, step: f32) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let (x0, z0) = (cx as f32 * CHUNK, cz as f32 * CHUNK);
    let k = (CHUNK / step).round().max(1.0) as usize;
    // The heights at the corners and one corner beyond each side; each corner's normal from its four neighbours.
    let w = k + 3;
    let heights: Vec<f32> = (0..w * w).map(|n| land.height(x0 + ((n % w) as f32 - 1.0) * step, z0 + ((n / w) as f32 - 1.0) * step)).collect();
    let h = |i: usize, j: usize| heights[j * w + i];
    let (mut pos, mut nor, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..=k {
        for i in 0..=k {
            let (x, z) = (x0 + i as f32 * step, z0 + j as f32 * step);
            pos.push([x, h(i + 1, j + 1), z]);
            let gx = (h(i + 2, j + 1) - h(i, j + 1)) / (2.0 * step);
            let gz = (h(i + 1, j + 2) - h(i + 1, j)) / (2.0 * step);
            let l = (gx * gx + 1.0 + gz * gz).sqrt();
            nor.push([-gx / l, 1.0 / l, -gz / l]);
            uvs.push([(x + HALF) / (2.0 * HALF), (z + HALF) / (2.0 * HALF)]);
        }
    }
    let at = |i: usize, j: usize| (j * (k + 1) + i) as u32;
    let mut ix = Vec::with_capacity(k * k * 6);
    for j in 0..k {
        for i in 0..k {
            ix.extend([at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i + 1, j)]);
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    m.insert_indices(Indices::U32(ix));
    m
}

/// The floor (flat, with holes where the hills are) and the land (the ground over the hills' squares and the squares
/// `more` (lowest x, lowest z, highest x, highest z), on a grid of half a unit or more, about 250 cells across at
/// most), with the same picture: one copy every 16 units.
fn land_meshes(hills: &[neopets_sim::level_edit::Hill], more: &[[f32; 4]]) -> (Mesh, Mesh) {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let uv = |x: f32, z: f32| [(x + HALF) / (2.0 * HALF), (z + HALF) / (2.0 * HALF)];
    let mesh = |pos: Vec<[f32; 3]>, nor: Vec<[f32; 3]>, ix: Vec<u32>| {
        let uvs: Vec<[f32; 2]> = pos.iter().map(|p| uv(p[0], p[2])).collect();
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
        m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        m.insert_indices(Indices::U32(ix));
        m
    };
    // Flat rectangles (x0, z0, x1, z1), two triangles each, facing up.
    let rects = |list: &[[f32; 4]]| {
        let (mut pos, mut nor, mut ix) = (Vec::new(), Vec::new(), Vec::new());
        for r in list {
            let [x0, z0, x1, z1] = [r[0].max(-HALF), r[1].max(-HALF), r[2].min(HALF), r[3].min(HALF)];
            if x1 <= x0 || z1 <= z0 {
                continue;
            }
            let b = pos.len() as u32;
            pos.extend([[x0, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z1], [x1, 0.0, z0]]);
            nor.extend([[0.0, 1.0, 0.0]; 4]);
            ix.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        mesh(pos, nor, ix)
    };
    if hills.is_empty() && more.is_empty() {
        let tiny = mesh(vec![[0.0, -1000.0, 0.0], [0.0, -1000.0, 0.01], [0.01, -1000.0, 0.0]], vec![[0.0, 1.0, 0.0]; 3], vec![0, 1, 2]);
        return (rects(&[[-HALF, -HALF, HALF, HALF]]), tiny);
    }
    let bounds: Vec<[f32; 4]> = hills.iter().filter(|h| !h.is_rock()).map(|h| h.bounds()).chain(more.iter().copied()).collect();
    if bounds.is_empty() {
        return land_meshes(&[], &[]);
    }
    let lo_x = bounds.iter().map(|b| b[0]).fold(f32::MAX, f32::min).max(-HALF);
    let lo_z = bounds.iter().map(|b| b[1]).fold(f32::MAX, f32::min).max(-HALF);
    let hi_x = bounds.iter().map(|b| b[2]).fold(f32::MIN, f32::max).min(HALF);
    let hi_z = bounds.iter().map(|b| b[3]).fold(f32::MIN, f32::max).min(HALF);
    let cell = (((hi_x - lo_x).max(hi_z - lo_z) / 250.0).max(0.5) * 2.0).ceil() / 2.0;
    let (gx0, gz0) = ((lo_x / cell).floor() as i32 - 1, (lo_z / cell).floor() as i32 - 1);
    let (gx1, gz1) = ((hi_x / cell).ceil() as i32 + 1, (hi_z / cell).ceil() as i32 + 1);
    let (nx, nz) = ((gx1 - gx0).max(1) as usize, (gz1 - gz0).max(1) as usize);
    let gx = |i: usize| (gx0 + i as i32) as f32 * cell;
    let gz = |j: usize| (gz0 + j as i32) as f32 * cell;
    // The cells over a hill's square (a cell's width beyond it too).
    let mut over = vec![false; nx * nz];
    for b in &bounds {
        for j in 0..nz {
            for i in 0..nx {
                if gx(i + 1) >= b[0] - cell && gx(i) <= b[2] + cell && gz(j + 1) >= b[1] - cell && gz(j) <= b[3] + cell {
                    over[j * nx + i] = true;
                }
            }
        }
    }
    // The land: every grid corner, the cells over hills.
    let (mut pos, mut nor, mut ix) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..=nz {
        for i in 0..=nx {
            let (x, z) = (gx(i), gz(j));
            pos.push([x, neopets_sim::level_edit::land_height(hills, x, z), z]);
            nor.push(neopets_sim::level_edit::land_normal(hills, x, z));
        }
    }
    let at = |i: usize, j: usize| (j * (nx + 1) + i) as u32;
    for j in 0..nz {
        for i in 0..nx {
            if over[j * nx + i] {
                ix.extend([at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i + 1, j)]);
            }
        }
    }
    let land = mesh(pos, nor, ix);
    // The floor: round the grid, and the runs of cells in it that are over no hill.
    let mut list = vec![[-HALF, -HALF, HALF, gz(0)], [-HALF, gz(nz), HALF, HALF], [-HALF, gz(0), gx(0), gz(nz)], [gx(nx), gz(0), HALF, gz(nz)]];
    for j in 0..nz {
        let mut i = 0;
        while i < nx {
            if over[j * nx + i] {
                i += 1;
                continue;
            }
            let start = i;
            while i < nx && !over[j * nx + i] {
                i += 1;
            }
            list.push([gx(start), gz(j), gx(i), gz(j + 1)]);
        }
    }
    (rects(&list), land)
}

/// A sheet of the level editor's falls.
#[derive(Component)]
pub struct FallPart;

/// How many rows a fall's sheet has from top to foot (it is straight; the rows give the lamps corners to shade).
const FALL_ROWS: usize = 8;
/// How many copies of this build's own falls picture a unit.
const FALL_PER_UNIT: f32 = 1.0 / 6.0;

/// Each frame: the current world's falls, built again when they change, and their pictures moved down them. Each is a
/// sheet from the top of its box's back to the bottom of its front (`level_edit::Fall`) in a disc world's water look
/// once that is read (its picture repeating as often as on that world's water, its tint and its blend), else in this
/// build's own white water; unlit, as the game's water is (SPEC-0046 Level water).
#[allow(clippy::too_many_arguments)]
pub fn sync_falls(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    time: Res<Time<Real>>,
    parts: Query<Entity, With<FallPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut built: Local<Option<(u32, Vec<neopets_sim::level_edit::Fall>, usize)>>,
    mut flowing: Local<Vec<(Handle<StandardMaterial>, f32)>>,
    mut own: Local<Option<Handle<Image>>>,
    mut disc: Local<std::collections::HashMap<u32, Handle<Image>>>,
) {
    let Some(play) = play else {
        for e in &parts {
            commands.entity(e).despawn();
        }
        *built = None;
        flowing.clear();
        return;
    };
    // The pictures run down at each fall's speed (repeats a second), on real time as the disc's scrolls do.
    let t = time.elapsed_secs_f64();
    for (m, rate) in flowing.iter() {
        let v = (-(t * f64::from(*rate)).rem_euclid(1.0)) as f32;
        if let Some(mut mat) = materials.get_mut(m) {
            mat.uv_transform = bevy::math::Affine2::from_translation(Vec2::new(0.0, v));
        }
    }
    let w = &play.play.world;
    let now: Vec<neopets_sim::level_edit::Fall> = w.user_looks.falls.iter().map(|(_, f)| *f).collect();
    let disc_look = |p: Option<u32>| p.and_then(|p| play.play.water_looks.get(&p).cloned().flatten());
    let loaded = now.iter().filter(|f| disc_look(f.look).is_some()).count();
    if built.as_ref().is_some_and(|(p, v, k)| *p == w.pack && *v == now && *k == loaded) {
        return;
    }
    for e in &parts {
        commands.entity(e).despawn();
    }
    flowing.clear();
    for f in &now {
        let (image, per_unit, colour, additive) = match (f.look, disc_look(f.look)) {
            (Some(p), Some(dl)) => (disc.entry(p).or_insert_with(|| images.add(crate::model_texture(&dl.texture))).clone(), dl.per_unit, dl.colour, dl.additive),
            _ => (own.get_or_insert_with(|| images.add(fall_image())).clone(), FALL_PER_UNIT, [1.0, 1.0, 1.0, 0.9], false),
        };
        let [wd, h, d] = f.place.size;
        let len = (h * h + d * d).sqrt().max(0.01);
        // Across it the picture's u, down it its v.
        let (mut pos, mut uv) = (Vec::new(), Vec::new());
        for r in 0..=FALL_ROWS {
            let s = r as f32 / FALL_ROWS as f32;
            for x in [-wd * 0.5, wd * 0.5] {
                pos.push(f.place.point([x, h * (1.0 - s), -d * 0.5 + d * s]));
                uv.push([(x + wd * 0.5) * per_unit, s * len * per_unit]);
            }
        }
        // Its face: across it, and down its slope.
        let [_, ay, az] = f.place.axes().map(Vec3::from);
        let normal = (ay * d + az * h).normalize_or(az).to_array();
        let mut ix = Vec::new();
        for r in 0..FALL_ROWS as u32 {
            let k = 2 * r;
            ix.extend([k, k + 2, k + 1, k + 1, k + 2, k + 3]);
        }
        let mut m = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default());
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![normal; 2 * (FALL_ROWS + 1)]);
        m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        m.insert_indices(bevy::mesh::Indices::U32(ix));
        let material = materials.add(StandardMaterial {
            base_color: Color::srgba(colour[0], colour[1], colour[2], colour[3]),
            base_color_texture: Some(image),
            unlit: true,
            alpha_mode: if additive { AlphaMode::Add } else { AlphaMode::Blend },
            cull_mode: None,
            ..default()
        });
        flowing.push((material.clone(), f.speed * per_unit));
        commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(material), Transform::IDENTITY, bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver, FallPart));
    }
    *built = Some((w.pack, now, loaded));
}

/// This build's own falls picture: streaks of white water running down over a pale blue, see-through between them,
/// repeating both ways.
fn fall_image() -> Image {
    const N: u32 = 128;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            // Narrow across, long down.
            let streak = 0.6 * stretched(x, y, 4, 32, N, 31) + 0.4 * stretched(x, y, 2, 16, N, 32);
            let foam = stretched(x, y, 8, 8, N, 33);
            let white = (streak * 1.25 - 0.2).clamp(0.0, 1.0).powf(1.5);
            let c = mix([0.55, 0.74, 0.88], [1.0, 1.0, 1.0], (white + 0.25 * foam).min(1.0));
            rgba.extend(c.iter().map(|&k| (k.clamp(0.0, 1.0) * 255.0) as u8));
            rgba.push(((0.45 + 0.5 * white) * 255.0) as u8);
        }
    }
    let mut image = crate::rgba_image(N, N, rgba);
    image.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        address_mode_v: bevy::image::ImageAddressMode::Repeat,
        ..bevy::image::ImageSamplerDescriptor::linear()
    });
    image
}

/// Smooth noise from 0 to 1 on cells `cx` by `cy` pixels, repeating every `n` pixels both ways (`n` a multiple of
/// both).
fn stretched(x: u32, y: u32, cx: u32, cy: u32, n: u32, s: u32) -> f32 {
    let (gx, gy) = (x / cx, y / cy);
    let (fx, fy) = ((x % cx) as f32 / cx as f32, (y % cy) as f32 / cy as f32);
    let (wx, wy) = ((n / cx).max(1), (n / cy).max(1));
    let v = |i: u32, j: u32| hash01(i % wx, j % wy, s);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let top = v(gx, gy) * (1.0 - sx) + v(gx + 1, gy) * sx;
    let bottom = v(gx, gy + 1) * (1.0 - sx) + v(gx + 1, gy + 1) * sx;
    top * (1.0 - sy) + bottom * sy
}

/// What `light_lamps` keeps of a mesh it lit: its colours before (None: it had none) and the colours it wrote.
struct Lit {
    before: Option<Vec<[f32; 4]>>,
    wrote: Vec<[f32; 4]>,
}

/// The lamps last shaded with, the meshes lit, and each mesh's box in its own frame.
#[derive(Default)]
pub struct LampShade {
    lamps: Vec<neopets_sim::level_edit::Lamp>,
    /// The world's sun and ambient and the light zones that light the ground (docs/EDITOR-ROADMAP.md part 52).
    lighting: Option<neopets_sim::level_edit::Lighting>,
    zones: Vec<neopets_sim::level_edit::LightZone>,
    lit: std::collections::HashMap<AssetId<Mesh>, Lit>,
    boxes: std::collections::HashMap<AssetId<Mesh>, (Vec3, Vec3)>,
}

/// What lights the ground and the models: the lamps that are on, the world's sun and ambient, and the light zones with
/// a sun or an ambient.
struct Lights<'a> {
    lamps: &'a [neopets_sim::level_edit::Lamp],
    lighting: Option<neopets_sim::level_edit::Lighting>,
    zones: &'a [neopets_sim::level_edit::LightZone],
}

/// Each frame, after the transforms: the level editor's lamps that are on shade the ground and the models near them
/// (this build's own; the game's world geometry is unlit, SPEC-0046 Light slots and the lit draw): the current world's
/// scene, its placed objects, a user's world's floor, solids and paths, and the added models, chests and breakables.
/// Each corner's colour is raised by `level_edit::lamp_light` as the game's lit vertices are (RGB = L x colour, with
/// 128 for no change), at most to the GS's 255; the colours before are kept and put back when the lamps go. A mesh is
/// shaded again when the lamps change, when it moves, or when something else rebuilds it. A user's world's sun and
/// ambient and the light zones (part 52) set the L the lamps add to (`level_edit::light_at`): every mesh of such a
/// world is shaded, and those within a zone's reach; this build's own meshes take their own normals, the disc's parts
/// (which have none) are lit on both sides as by the lamps.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn light_lamps(
    play: Option<Res<crate::PlayState>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut events: MessageReader<AssetEvent<Mesh>>,
    parts: Query<(&Mesh3d, &GlobalTransform, Option<&crate::WorldPart>, Option<&ChildOf>, (Has<FloorMesh>, Has<LandMesh>, Has<TerrainChunk>), Has<crate::level_editor::SolidPart>, Has<crate::level_editor::PathPart>)>,
    roots: Query<(), Or<(With<crate::ObjectRoot>, With<crate::added_view::AddedRoot>, With<crate::added_view::ChestPart>, With<crate::added_view::BreakPart>)>>,
    moved: Query<Entity, (With<Mesh3d>, Or<(Changed<Mesh3d>, Changed<GlobalTransform>)>)>,
    mut shade: Local<LampShade>,
) {
    let lamps: Vec<neopets_sim::level_edit::Lamp> = play.as_ref().map_or(Vec::new(), |p| p.play.world.user_looks.lamps.iter().filter(|(_, l)| !l.off).map(|(_, l)| *l).collect());
    let lighting = play.as_ref().and_then(|p| p.play.user_lighting());
    let zones: Vec<neopets_sim::level_edit::LightZone> = play.as_ref().map_or(Vec::new(), |p| p.play.world.user_looks.light_zone_list().into_iter().filter(|z| z.lights_ground()).collect());
    let mut rebuilt = std::collections::HashSet::new();
    for e in events.read() {
        match e {
            AssetEvent::Modified { id } => {
                rebuilt.insert(*id);
                shade.boxes.remove(id);
            }
            AssetEvent::Removed { id } | AssetEvent::Unused { id } => {
                shade.lit.remove(id);
                shade.boxes.remove(id);
            }
            _ => {}
        }
    }
    let all = lamps != shade.lamps || lighting != shade.lighting || zones != shade.zones;
    if all {
        shade.lamps = lamps.clone();
        shade.lighting = lighting;
        shade.zones = zones.clone();
    }
    // Nothing to shade and nothing shaded: nothing to look at.
    if lamps.is_empty() && lighting.is_none() && zones.is_empty() && shade.lit.is_empty() {
        return;
    }
    let lights = Lights { lamps: &lamps, lighting, zones: &zones };
    let shade = &mut *shade;
    let mut done = std::collections::HashSet::new();
    let shaded = |part: Option<&crate::WorldPart>, parent: Option<&ChildOf>, own: bool| own || matches!(part, Some(crate::WorldPart::Scene(..) | crate::WorldPart::MaskTree(..))) || parent.is_some_and(|c| roots.contains(c.parent()));
    let mut visit = |mesh: &Mesh3d, gt: &GlobalTransform, forced: bool, own: bool, shade: &mut LampShade| {
        if done.insert(mesh.id()) {
            shade_mesh(shade, &mut meshes, mesh.id(), gt, &lights, forced, own);
        }
    };
    if all || !rebuilt.is_empty() {
        for (mesh, gt, part, parent, (floor, land, piece), solid, path) in &parts {
            let own = floor || land || piece || solid || path;
            if (all || rebuilt.contains(&mesh.id())) && shaded(part, parent, own) {
                visit(mesh, gt, all, own, &mut *shade);
            }
        }
    }
    for e in &moved {
        if let Ok((mesh, gt, part, parent, (floor, land, piece), solid, path)) = parts.get(e) {
            let own = floor || land || piece || solid || path;
            if shaded(part, parent, own) {
                visit(mesh, gt, true, own, &mut *shade);
            }
        }
    }
}

/// One mesh shaded by the lamps and the world's and zones' light (`light_lamps`), or given its colours back when none
/// reaches it any more. `forced`: shaded again even when it still has what was written last. `own`: one of this
/// build's meshes, whose normals are its own.
#[allow(clippy::too_many_arguments)]
fn shade_mesh(shade: &mut LampShade, meshes: &mut Assets<Mesh>, id: AssetId<Mesh>, gt: &GlobalTransform, lights: &Lights, forced: bool, own: bool) {
    let lamps = lights.lamps;
    use bevy::mesh::VertexAttributeValues as V;
    let Some(mesh) = meshes.get(id) else { return };
    let Some(V::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
    let now = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(V::Float32x4(c)) => Some(c),
        Some(_) => return,
        None => None,
    };
    let ours = shade.lit.get(&id).is_some_and(|l| now == Some(&l.wrote));
    if ours && !forced {
        return;
    }
    // Its box, kept until the mesh is rebuilt; a lamp reaches it when its sphere (0.9 of its radius) meets the box's.
    let (lo, hi) = *shade.boxes.entry(id).or_insert_with(|| pos.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p)))));
    let affine = gt.affine();
    let (scale, ..) = gt.to_scale_rotation_translation();
    let centre = affine.transform_point3((lo + hi) * 0.5);
    let reach = ((hi - lo) * 0.5).length() * scale.abs().max_element();
    let near = lamps.iter().any(|l| Vec3::from(l.place.at).distance(centre) < reach + 0.9 * l.radius)
        || lights.lighting.is_some()
        || lights.zones.iter().any(|z| z.distance(centre.to_array()) < reach + z.fade.max(1.0));
    // The colours before the lamps: those it has, unless they are what was written last.
    let before: Option<Vec<[f32; 4]>> = match shade.lit.get(&id) {
        Some(l) if ours => l.before.clone(),
        _ => now.cloned(),
    };
    if !near {
        if shade.lit.remove(&id).is_some() && ours {
            if let Some(mut m) = meshes.get_mut(id) {
                match before {
                    Some(c) => m.insert_attribute(Mesh::ATTRIBUTE_COLOR, c),
                    None => {
                        m.remove_attribute(Mesh::ATTRIBUTE_COLOR);
                    }
                }
            }
        }
        return;
    }
    let base = before.clone().unwrap_or_else(|| vec![[1.0; 4]; pos.len()]);
    if base.len() != pos.len() {
        return;
    }
    let world: Vec<Vec3> = pos.iter().map(|p| affine.transform_point3(Vec3::from(*p))).collect();
    // Each corner's normal from its faces, in the world: a face wound the other way is turned to agree, since the
    // surfaces are drawn from both sides (the disc's world parts carry no normals of their own).
    let mut nor = vec![Vec3::ZERO; world.len()];
    let tris: Vec<usize> = match mesh.indices() {
        Some(ix) => ix.iter().collect(),
        None => (0..world.len()).collect(),
    };
    for t in tris.chunks_exact(3) {
        if t.iter().any(|&k| k >= world.len()) {
            continue;
        }
        let f = (world[t[1]] - world[t[0]]).cross(world[t[2]] - world[t[0]]);
        for &k in t {
            let turned = if nor[k].dot(f) < 0.0 { -f } else { f };
            nor[k] += turned;
        }
    }
    let cap = (255.0f32 / 128.0).powf(2.2);
    // This build's meshes' own normals, in the world (part 52's sun lights them on their outer side only).
    let normal_matrix = affine.matrix3.inverse().transpose();
    let own_normals: Option<Vec<Vec3>> = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(V::Float32x3(n)) if own && n.len() == pos.len() => Some(n.iter().map(|v| (normal_matrix * Vec3::from(*v)).normalize_or_zero()).collect()),
        _ => None,
    };
    let lit: Vec<[f32; 4]> = base
        .iter()
        .zip(&world)
        .zip(&nor)
        .enumerate()
        .map(|(i, ((c, p), n))| {
            let n = n.normalize_or_zero();
            let add = neopets_sim::level_edit::lamp_light(lamps, p.to_array(), n.to_array());
            // The world's and the zones' light L (128: as made), the lamps added to it.
            let l = match neopets_sim::level_edit::light_at(lights.lighting, lights.zones, p.to_array()) {
                Some(l) => match own_normals.as_ref().map(|v| v[i]).filter(|v| *v != Vec3::ZERO) {
                    Some(own) => l.at(own.to_array()),
                    None => l.at_either(n.to_array()),
                },
                None => [128.0; 3],
            };
            // The colours are linear (the GS's gamma-space colour to the 2.2): the light scales the gamma colour.
            std::array::from_fn(|k| {
                if k == 3 {
                    return c[k];
                }
                let total = l[k] + add[k].max(0.0);
                if (total - 128.0).abs() < 1e-4 {
                    return c[k];
                }
                let f = (total.max(0.0) / 128.0).powf(2.2);
                if f < 1.0 {
                    c[k] * f
                } else if c[k] >= cap {
                    c[k]
                } else {
                    (c[k] * f).min(cap)
                }
            })
        })
        .collect();
    if now != Some(&lit) {
        if let Some(mut m) = meshes.get_mut(id) {
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, lit.clone());
        }
    }
    shade.lit.insert(id, Lit { before, wrote: lit });
}

/// A sheet of the level editor's water.
#[derive(Component)]
pub struct WaterPart;

/// Each frame: the current world's water, built again when it changes, its picture drifting slowly (this build's own
/// look: a clear blue with soft ripples, see-through, shiny). A sheet with a flow (docs/EDITOR-ROADMAP.md part 52) has
/// a material of its own whose picture scrolls along the flow as the disc's water scrolls (`UvScroll`, SPEC-0003 UV mode
/// 2), at its speed in units a second over how often the picture repeats.
#[allow(clippy::too_many_arguments)]
pub fn sync_water(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    time: Res<Time>,
    parts: Query<Entity, With<WaterPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut built: Local<Option<(u32, Vec<neopets_sim::level_edit::Water>, usize)>>,
    mut look: Local<Option<Handle<StandardMaterial>>>,
    mut disc_looks: Local<std::collections::HashMap<u32, Handle<StandardMaterial>>>,
    mut flowing: Local<Vec<Handle<StandardMaterial>>>,
) {
    let Some(play) = play else {
        for e in &parts {
            commands.entity(e).despawn();
        }
        *built = None;
        return;
    };
    let w = &play.play.world;
    let material = look
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::srgba(0.55, 0.80, 0.95, 0.62),
                base_color_texture: Some(images.add(water_image())),
                perceptual_roughness: 0.08,
                reflectance: 0.6,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            })
        })
        .clone();
    if let Some(mut m) = materials.get_mut(&material) {
        let t = time.elapsed_secs();
        m.uv_transform = bevy::math::Affine2::from_translation(Vec2::new(t * 0.013, t * 0.021));
    }
    let now: Vec<neopets_sim::level_edit::Water> = w.user_waters.iter().map(|(_, x, _)| *x).collect();
    // A disc world's look once it is read (`water ... look PACK`), else this build's own.
    let disc_look = |p: Option<u32>| p.and_then(|p| play.play.water_looks.get(&p).cloned().flatten());
    let loaded = now.iter().filter(|x| disc_look(x.look).is_some()).count();
    if built.as_ref().is_some_and(|(p, v, k)| *p == w.pack && *v == now && *k == loaded) {
        return;
    }
    for e in &parts {
        commands.entity(e).despawn();
    }
    for h in flowing.drain(..) {
        materials.remove(&h);
    }
    for x in &now {
        let (a, b) = (x.place.size[0] * 0.5, x.place.size[2] * 0.5);
        let mut m = Mesh::from(Plane3d::new(Vec3::Y, Vec2::new(a, b)));
        let t = Transform::from_translation(Vec3::from(x.place.at)).with_rotation(Quat::from_rotation_y(x.place.turn[0].to_radians()));
        // The picture's coordinates from each corner's place on the sheet (its own x and z), `k` copies a unit.
        let uv_at = |m: &mut Mesh, k: f32| {
            if let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION) {
                let uv: Vec<[f32; 2]> = pos.iter().map(|p| [p[0] * k, p[2] * k]).collect();
                m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
            }
        };
        match (x.look, disc_look(x.look)) {
            // The disc world's water: its picture repeating as often as on its own water, its tint and blend, and its
            // scroll (main.rs `sync_uv_scroll`, as the disc's water moves), or the sheet's own flow.
            (Some(p), Some(dl)) => {
                let k = dl.per_unit;
                uv_at(&mut m, k);
                let mut made = |materials: &mut Assets<StandardMaterial>| {
                    let c = dl.colour;
                    materials.add(StandardMaterial {
                        base_color: Color::srgba(c[0], c[1], c[2], c[3]),
                        base_color_texture: Some(images.add(crate::model_texture(&dl.texture))),
                        unlit: true,
                        alpha_mode: if dl.additive { AlphaMode::Add } else { AlphaMode::Blend },
                        cull_mode: None,
                        ..default()
                    })
                };
                let (mat, scroll) = match x.flow {
                    Some(f) => {
                        let h = made(&mut materials);
                        flowing.push(h.clone());
                        (h, Some(f.scroll(k)))
                    }
                    None => (disc_looks.entry(p).or_insert_with(|| made(&mut materials)).clone(), dl.scroll),
                };
                let mut e = commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(mat), t, bevy::light::NotShadowCaster, WaterPart));
                if let Some(s) = scroll {
                    e.insert(crate::UvScroll(s));
                }
            }
            _ => {
                // One copy of the picture every 8 units.
                uv_at(&mut m, 1.0 / 8.0);
                match x.flow {
                    Some(f) => {
                        let h = materials.get(&material).cloned().map(|mut own| {
                            own.uv_transform = bevy::math::Affine2::IDENTITY;
                            materials.add(own)
                        });
                        if let Some(h) = h {
                            flowing.push(h.clone());
                            commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(h), t, bevy::light::NotShadowCaster, WaterPart, crate::UvScroll(f.scroll(1.0 / 8.0))));
                        }
                    }
                    None => {
                        commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(material.clone()), t, bevy::light::NotShadowCaster, WaterPart));
                    }
                }
            }
        }
    }
    *built = Some((w.pack, now, loaded));
}

/// The water's picture: soft ripples of lighter blue on a darker one, repeating.
fn water_image() -> Image {
    const N: u32 = 128;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let v = 0.6 * smooth(x, y, 32, N, 11) + 0.4 * smooth(x, y, 8, N, 12);
            // Bright bands where the noise crosses its middle: the ripples' crests.
            let crest = (1.0 - ((v - 0.5).abs() * 9.0).min(1.0)).powf(2.0);
            let c = mix([0.16, 0.42, 0.62], [0.85, 0.95, 1.0], 0.15 + 0.6 * crest);
            rgba.extend(c.iter().map(|&k| (k.clamp(0.0, 1.0) * 255.0) as u8));
            rgba.push(255);
        }
    }
    let mut image = crate::rgba_image(N, N, rgba);
    image.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        address_mode_v: bevy::image::ImageAddressMode::Repeat,
        ..bevy::image::ImageSamplerDescriptor::linear()
    });
    image
}

/// A number from 0 to 1 for a pixel and a seed, the same every time.
fn hash01(x: u32, y: u32, s: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

/// Smooth noise from 0 to 1 on a grid of `cell` pixels, repeating every `n` pixels.
fn smooth(x: u32, y: u32, cell: u32, n: u32, s: u32) -> f32 {
    let (gx, gy) = (x / cell, y / cell);
    let (fx, fy) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
    let g = (n / cell).max(1);
    let v = |i: u32, j: u32| hash01(i % g, j % g, s);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let top = v(gx, gy) * (1.0 - sx) + v(gx + 1, gy) * sx;
    let bottom = v(gx, gy + 1) * (1.0 - sx) + v(gx + 1, gy + 1) * sx;
    top * (1.0 - sy) + bottom * sy
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// A walking path's picture (`level_edit::PATH_LOOKS[look]`; this build's own art): across it (x) the path's width,
/// along it (y) one width to a repeat. Where the look is worn into the ground (dirt, gravel, sand, grass, snow) its
/// sides are ragged, cut out by the alpha; laid paths (stone, cobbles, planks) have straight sides and joints.
fn path_image(look: u32) -> Image {
    const N: u32 = 128;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let base = 0.55 * smooth(x, y, 32, N, 1) + 0.3 * smooth(x, y, 8, N, 2) + 0.15 * smooth(x, y, 4, N, 3);
            let speck = hash01(x, y, 7);
            let (c, ragged): ([f32; 3], f32) = match look {
                // Gravel: small stones of greys and tans.
                1 => {
                    let stone = hash01(x / 3, y / 3, 11);
                    let grey = 0.42 + 0.3 * stone;
                    let tint = hash01(x / 3, y / 3, 12) * 0.06;
                    let c = [grey + tint, grey + tint * 0.6, grey - tint * 0.4];
                    (if (x % 3 == 0 || y % 3 == 0) && speck > 0.4 { c.map(|v| v * 0.75) } else { c }, 0.12)
                }
                // Sand.
                2 => (if speck > 0.95 { [0.70, 0.60, 0.42] } else { mix([0.80, 0.70, 0.50], [0.90, 0.81, 0.60], base) }, 0.18),
                // Stone: flagstones in rows along the path, each row's joints offset, each slab its own shade.
                3 => {
                    let row = y / 32;
                    let off = if row % 2 == 0 { 0 } else { 21 };
                    let col = (x + off) / 43;
                    let shade = hash01(col, row, 21);
                    let c = mix([0.48, 0.47, 0.44], [0.62, 0.61, 0.57], 0.5 * shade + 0.5 * base);
                    let joint = y % 32 < 2 || (x + off) % 43 < 2;
                    (if joint { [0.25, 0.24, 0.22] } else { c }, 0.02)
                }
                // Cobbles: round stones (the nearest of jittered centres), with mortar where two are near.
                4 => {
                    const CELL: i32 = 16;
                    let (cx, cy) = (x as i32 / CELL, y as i32 / CELL);
                    let (mut d1, mut d2, mut id) = (f32::MAX, f32::MAX, (0, 0));
                    for j in -1..=1 {
                        for i in -1..=1 {
                            let (gx, gy) = (cx + i, cy + j);
                            let wrap = (N as i32) / CELL;
                            let (hx, hy) = (gx.rem_euclid(wrap) as u32, gy.rem_euclid(wrap) as u32);
                            let px = (gx * CELL) as f32 + 3.0 + hash01(hx, hy, 31) * (CELL as f32 - 6.0);
                            let py = (gy * CELL) as f32 + 3.0 + hash01(hx, hy, 32) * (CELL as f32 - 6.0);
                            let d = (px - x as f32).hypot(py - y as f32);
                            if d < d1 {
                                d2 = d1;
                                d1 = d;
                                id = (hx, hy);
                            } else if d < d2 {
                                d2 = d;
                            }
                        }
                    }
                    let shade = hash01(id.0, id.1, 33);
                    let c = mix([0.40, 0.39, 0.37], [0.60, 0.58, 0.54], shade * 0.7 + base * 0.3);
                    // Rounded: darker toward the edge of each stone.
                    let rim = ((d2 - d1) / 4.0).clamp(0.0, 1.0);
                    (if d2 - d1 < 1.5 { [0.22, 0.21, 0.19] } else { c.map(|v| v * (0.8 + 0.2 * rim)) }, 0.02)
                }
                // Planks: boards across the path with gaps between, their grain along them.
                5 => {
                    let board = y / 16;
                    let shade = hash01(board, 0, 41);
                    let grain = smooth(x, y * 8 % N, 16, N, 42 + board);
                    let c = mix([0.40, 0.27, 0.15], [0.58, 0.41, 0.24], 0.5 * shade + 0.5 * grain);
                    let nail = (x % 64 == 6 || x % 64 == 7) && (y % 16 == 7 || y % 16 == 8);
                    (if y % 16 < 2 { [0.16, 0.11, 0.07] } else if nail { [0.25, 0.25, 0.27] } else { c }, 0.0)
                }
                // Grass, a path of turf.
                6 => (if speck > 0.93 { [0.48, 0.66, 0.26] } else { mix([0.22, 0.40, 0.14], [0.34, 0.55, 0.20], base) }, 0.15),
                // Snow, trodden.
                7 => (if speck > 0.95 { [0.72, 0.78, 0.88] } else { mix([0.80, 0.84, 0.90], [0.93, 0.95, 0.99], base) }, 0.18),
                // Dirt.
                _ => (if speck > 0.93 { [0.28, 0.20, 0.13] } else { mix([0.36, 0.26, 0.17], [0.50, 0.38, 0.25], base) }, 0.18),
            };
            // How far in from the nearer side, against a ragged line along it (each side its own).
            let u = x as f32 / (N - 1) as f32;
            let (side, seed) = if u < 0.5 { (u, 51) } else { (1.0 - u, 52) };
            let edge = ragged * (0.3 + 0.55 * smooth(0, y, 16, N, seed) + 0.15 * hash01(0, y / 2, seed + 2));
            let inside = side > edge;
            // Worn paths are darker just inside their sides.
            let c = if ragged > 0.0 && side < edge + 0.06 { c.map(|v| v * 0.88) } else { c };
            rgba.extend(c.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            rgba.push(if inside { 255 } else { 0 });
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N, N, rgba));
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    image.sampler = crate::graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// A walking path's material: its picture, cut out at its sides, drawn over the ground it lies on.
pub fn path_material(materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, look: u32) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(images.add(path_image(look))),
        alpha_mode: AlphaMode::Mask(0.5),
        perceptual_roughness: 1.0,
        reflectance: if look == 7 { 0.3 } else { 0.06 },
        double_sided: true,
        cull_mode: None,
        // Over the ground under it, which it nearly touches.
        depth_bias: 40.0,
        ..default()
    })
}

/// A flat face of four corners (in turn round it) and its outward normal.
pub(crate) type Quad = ([Vec3; 4], Vec3);

/// The six faces of a block from its low to its high corner.
pub(crate) fn block_quads(lo: Vec3, hi: Vec3) -> [Quad; 6] {
    let c = |x: bool, y: bool, z: bool| Vec3::new(if x { hi.x } else { lo.x }, if y { hi.y } else { lo.y }, if z { hi.z } else { lo.z });
    let (f, t) = (false, true);
    [
        ([c(f, t, f), c(f, t, t), c(t, t, t), c(t, t, f)], Vec3::Y),
        ([c(f, f, f), c(t, f, f), c(t, f, t), c(f, f, t)], Vec3::NEG_Y),
        ([c(f, f, f), c(f, t, f), c(t, t, f), c(t, f, f)], Vec3::NEG_Z),
        ([c(f, f, t), c(t, f, t), c(t, t, t), c(f, t, t)], Vec3::Z),
        ([c(f, f, f), c(f, f, t), c(f, t, t), c(f, t, f)], Vec3::NEG_X),
        ([c(t, f, f), c(t, t, f), c(t, t, t), c(t, f, t)], Vec3::X),
    ]
}

/// One mesh of faces, each wound to face along its normal, with flat normals and `uv` of each corner (from the
/// corner and the normal).
pub(crate) fn quads_mesh(quads: &[Quad], uv: impl Fn(Vec3, Vec3) -> [f32; 2]) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let (mut pos, mut nor, mut uvs, mut ix) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (corners, n) in quads {
        let mut c = *corners;
        if (c[1] - c[0]).cross(c[2] - c[0]).dot(*n) < 0.0 {
            c.reverse();
        }
        let base = pos.len() as u32;
        for p in c {
            pos.push(p.to_array());
            nor.push(n.to_array());
            uvs.push(uv(p, *n));
        }
        ix.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    m.insert_indices(Indices::U32(ix));
    m
}

/// A flight of steps in its own frame (`level_edit::stair_treads`), `w` wide: each tread a block from `foot` up to its
/// top.
pub(crate) fn stair_quads(w: f32, h: f32, d: f32, foot: f32) -> Vec<Quad> {
    let x = w.abs() * 0.5;
    neopets_sim::level_edit::stair_treads(h.abs(), d.abs()).into_iter().flat_map(|(z0, z1, top)| block_quads(Vec3::new(-x, foot, z0), Vec3::new(x, top, z1))).collect()
}

/// An upright oval cylinder in its own frame, from its bottom (y 0) up to `h`, `w` by `d` across: smooth round its
/// side, flat ends.
pub(crate) fn cylinder_mesh(w: f32, h: f32, d: f32) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    const N: usize = 32;
    let (a, b) = ((w * 0.5).abs().max(1e-3), (d * 0.5).abs().max(1e-3));
    let (mut pos, mut nor, mut uv, mut ix) = (Vec::new(), Vec::new(), Vec::new(), Vec::<u32>::new());
    let ring: Vec<(f32, f32)> = (0..=N).map(|k| (k as f32 / N as f32 * std::f32::consts::TAU).sin_cos()).map(|(s, c)| (c, s)).collect();
    // The side: each corner's normal square to the oval there.
    for (k, &(c, s)) in ring.iter().enumerate() {
        let n = Vec3::new(c / a, 0.0, s / b).normalize_or(Vec3::X);
        for y in [0.0, h] {
            pos.push([a * c, y, b * s]);
            nor.push(n.to_array());
            uv.push([k as f32 / N as f32 * 4.0, if y == 0.0 { h / 2.0 } else { 0.0 }]);
        }
    }
    for k in 0..N as u32 {
        let (b0, t0, b1, t1) = (2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 3);
        ix.extend([b0, t0, t1, b0, t1, b1]);
    }
    // The ends: a fan round each middle.
    for (y, up) in [(h, true), (0.0, false)] {
        let mid = pos.len() as u32;
        pos.push([0.0, y, 0.0]);
        nor.push([0.0, if up { 1.0 } else { -1.0 }, 0.0]);
        uv.push([0.5, 0.5]);
        for &(c, s) in &ring {
            pos.push([a * c, y, b * s]);
            nor.push([0.0, if up { 1.0 } else { -1.0 }, 0.0]);
            uv.push([0.5 + c * 0.5, 0.5 + s * 0.5]);
        }
        for k in 0..N as u32 {
            let (p, q) = (mid + 1 + k, mid + 2 + k);
            ix.extend(if up { [mid, q, p] } else { [mid, p, q] });
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(ix));
    m
}

/// The floor's look as a material (`ground_image`): one copy of the picture every 16 units, by the floor's own picture
/// coordinates (`land_meshes`).
fn floor_material(images: &mut Assets<Image>, ground: u32) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(images.add(ground_image(ground))),
        perceptual_roughness: 1.0,
        reflectance: if ground == 3 { 0.3 } else { 0.08 },
        uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(2.0 * HALF / 16.0)),
        ..default()
    }
}

/// The floor's picture coordinates at (x, z).
fn floor_uv(x: f32, z: f32) -> [f32; 2] {
    [(x + HALF) / (2.0 * HALF), (z + HALF) / (2.0 * HALF)]
}

/// A user's world's rock (its cliffs, caves, tunnels and steps), drawn.
#[derive(Component)]
pub struct RockPart;

/// Each frame: a user's world's rock, built again when its hills or its ground change (this build's own look): the
/// blocks' tops in the ground's look, their sides and undersides in rough stone (`rock_image`).
#[allow(clippy::too_many_arguments)]
pub fn sync_rocks(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    parts: Query<Entity, With<RockPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut built: Local<Option<(u32, u64, u32)>>,
    mut looks: Local<std::collections::HashMap<u32, (Handle<StandardMaterial>, Handle<StandardMaterial>)>>,
) {
    let key = play.as_ref().map(|p| {
        let w = &p.play.world;
        (w.pack, w.land_gen, w.user_level.clone().unwrap_or_default().ground)
    });
    if *built == key {
        return;
    }
    *built = key;
    for e in &parts {
        commands.entity(e).despawn();
    }
    let Some(play) = play else { return };
    let w = &play.play.world;
    if !crate::play::quests::is_user_world(w.pack) {
        return;
    }
    let land = w.land();
    let (mut tops, mut sides) = (Vec::new(), Vec::new());
    for r in land.hills.iter().filter(|h| h.is_rock()) {
        let p = r.rock_place(land);
        let [ax, ay, az] = p.axes().map(Vec3::from);
        let foot = r.rock_foot(land);
        for (lo, hi) in r.rock_blocks(foot) {
            for (c, n) in block_quads(Vec3::from(lo), Vec3::from(hi)) {
                // Under the ground: a block's bottom on its foot.
                if n.y < -0.5 && lo[1] <= foot + 1e-4 {
                    continue;
                }
                let q = (c.map(|v| Vec3::from(p.point(v.to_array()))), ax * n.x + ay * n.y + az * n.z);
                if q.1.y > 0.7 { tops.push(q) } else { sides.push(q) }
            }
        }
    }
    if tops.is_empty() && sides.is_empty() {
        return;
    }
    let ground = w.user_level.clone().unwrap_or_default().ground;
    let (top_look, side_look) = looks
        .entry(ground)
        .or_insert_with(|| {
            let stone = StandardMaterial { base_color_texture: Some(images.add(rock_image(ground))), perceptual_roughness: 0.95, reflectance: 0.12, ..default() };
            (materials.add(floor_material(&mut images, ground)), materials.add(stone))
        })
        .clone();
    if !tops.is_empty() {
        let mesh = quads_mesh(&tops, |p, _| floor_uv(p.x, p.z));
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(top_look), Transform::IDENTITY, RockPart));
    }
    if !sides.is_empty() {
        // One copy of the stone every 6 units, laid across each face by its main direction.
        let mesh = quads_mesh(&sides, |p, n| {
            let a = n.abs();
            let (u, v) = if a.y >= a.x.max(a.z) { (p.x, p.z) } else if a.x > a.z { (p.z, -p.y) } else { (p.x, -p.y) };
            [u / 6.0, v / 6.0]
        });
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(side_look), Transform::IDENTITY, RockPart));
    }
}

/// A rock face's picture (this build's own art): rough stone in wavy layers with cracks, coloured to go with the world's
/// ground (sandstone by sand, cold grey by snow, near black by dark, earthy by dirt, grey stone by the others).
fn rock_image(ground: u32) -> Image {
    const N: u32 = 128;
    let (a, b): ([f32; 3], [f32; 3]) = match ground {
        2 => ([0.60, 0.46, 0.31], [0.78, 0.63, 0.44]),
        3 => ([0.50, 0.54, 0.60], [0.70, 0.74, 0.80]),
        4 => ([0.34, 0.27, 0.20], [0.52, 0.43, 0.33]),
        5 => ([0.13, 0.12, 0.14], [0.27, 0.26, 0.29]),
        _ => ([0.36, 0.35, 0.33], [0.56, 0.54, 0.50]),
    };
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let wave = smooth(x, 0, 32, N, 21) * 12.0;
            let band = smooth(0, (y + wave as u32) % N, 16, N, 22);
            let grain = 0.5 * smooth(x, y, 8, N, 23) + 0.5 * hash01(x, y, 24);
            let mut c = mix(a, b, (0.55 * band + 0.45 * grain).clamp(0.0, 1.0));
            if (smooth(x, y, 32, N, 25) - 0.5).abs() < 0.02 || (smooth(x, y, 16, N, 26) - 0.5).abs() < 0.012 {
                c = c.map(|v| v * 0.6);
            }
            rgba.extend(c.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            rgba.push(255);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N, N, rgba));
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    image.sampler = crate::graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Ground paint, drawn.
#[derive(Component)]
pub struct PaintPart;

/// How many paints are kept apart by their order (a later one drawn over an earlier one); those after share the last
/// place.
const PAINT_LAYERS: usize = 20;

/// A ground paint's material: its look's picture (a floor look's, or a disc world's ground texture once it is read:
/// `GroundTextures`), one copy every `repeat` units, blended by the corners' alpha when its edge is soft.
type PaintLookKey = (u32, Option<neopets_sim::terrain::GroundTexture>, u32, bool, usize);

/// Each frame: the current world's ground paint, built again when it or the hills change (this build's own look): the
/// floor's picture in the paint's look (or a disc world's ground texture, part 40) over the ground, its mesh cut along
/// its ragged edge (`paint_mesh`), fading in from it over `soft` of the way to its middle, each paint a little higher
/// than the one before it so the later is drawn over the earlier. A paint whose texture is still being read waits for
/// it; one the disc hasn't is drawn in its floor look.
#[allow(clippy::too_many_arguments)]
pub fn sync_paint(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    parts: Query<Entity, With<PaintPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut tex: ResMut<crate::ground_tex::GroundTextures>,
    mut built: Local<Option<(u32, Vec<(u32, neopets_sim::level_edit::Paint)>, u64, u64)>>,
    mut looks: Local<std::collections::HashMap<PaintLookKey, Handle<StandardMaterial>>>,
) {
    let textured = play.as_ref().is_some_and(|p| p.play.world.user_paints.iter().any(|(_, x)| x.texture.is_some()));
    let key = play.as_ref().map(|p| {
        let w = &p.play.world;
        (w.pack, w.user_paints.clone(), w.land_gen, if textured { tex.version } else { 0 })
    });
    if *built == key {
        return;
    }
    *built = key;
    for e in &parts {
        commands.entity(e).despawn();
    }
    let Some(play) = play else { return };
    let w = &play.play.world;
    for (rank, (_, p)) in w.user_paints.iter().enumerate() {
        let rank = rank.min(PAINT_LAYERS - 1);
        let texture = p.texture.filter(|t| !tex.missing(*t));
        let soft = p.soft > 0.0;
        let look = match looks.get(&(p.look, texture, p.repeat.to_bits(), soft, rank)) {
            Some(m) => m.clone(),
            None => {
                let Some((image, scale)) = tex.picture(p.look, texture, p.repeat, &mut images) else { continue };
                let m = materials.add(StandardMaterial {
                    base_color_texture: Some(image),
                    perceptual_roughness: 1.0,
                    reflectance: if texture.is_none() && p.look == 3 { 0.3 } else { 0.08 },
                    uv_transform: bevy::math::Affine2::from_scale(scale * 2.0 * HALF),
                    alpha_mode: if soft { AlphaMode::Blend } else { AlphaMode::Opaque },
                    depth_bias: 10.0 + rank as f32,
                    ..default()
                });
                looks.insert((p.look, texture, p.repeat.to_bits(), soft, rank), m.clone());
                m
            }
        };
        let floor = |x: f32, z: f32, c: f32| {
            let h = w.probe_land(x, z, c);
            h.found.then_some((h.height, h.normal))
        };
        if let Some(mesh) = paint_mesh(p, 0.015 + 0.001 * rank as f32, floor) {
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(look), Transform::IDENTITY, bevy::light::NotShadowCaster, PaintPart));
        }
    }
}

/// A paint's mesh: a grid over its rectangle, a third of a unit a cell or more (200 cells across at most), each corner
/// on the ground under it (`floor`: the height and normal there, found from the paint's height up to its size's y
/// above it) and `lift` over it, cut along its edge: where its reach (`Paint::reach`, made ragged by `ragged`) is 1,
/// found along each cell side between a corner inside and one outside. A cell's triangle with a corner where no
/// ground is, or across a step of more than a unit, is left out. With a soft edge (`Paint::soft`, part 40) each corner's
/// alpha rises from 0 on the edge to 1 that share of the way in.
fn paint_mesh(p: &neopets_sim::level_edit::Paint, lift: f32, floor: impl Fn(f32, f32, f32) -> Option<(f32, [f32; 3])>) -> Option<Mesh> {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let [w, h, d] = p.place.size.map(f32::abs);
    let cell = (w.max(d) / 200.0).max(0.35);
    let (nx, nz) = (((w / cell).ceil() as usize).max(1), ((d / cell).ceil() as usize).max(1));
    let (s, c) = p.place.turn[0].to_radians().sin_cos();
    let ceiling = p.place.at[1] + h;
    // Each corner: its place, normal and picture coordinates, how far inside the edge it is (below 0 outside) and
    // whether ground is under it.
    let (mut pos, mut nor, mut uv, mut inside, mut ok) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for j in 0..=nz {
        for i in 0..=nx {
            let (lx, lz) = (w * (i as f32 / nx as f32 - 0.5), d * (j as f32 / nz as f32 - 0.5));
            let (x, z) = (p.place.at[0] + lx * c + lz * s, p.place.at[2] - lx * s + lz * c);
            inside.push(1.0 - p.reach(x, z) - 0.08 * (ragged(x, z) * 2.0 - 1.0));
            let f = floor(x, z, ceiling);
            ok.push(f.is_some());
            let (y, n) = f.unwrap_or((p.place.at[1], [0.0, 1.0, 0.0]));
            pos.push(Vec3::new(x, y + lift, z));
            nor.push(Vec3::from(n));
            uv.push(Vec2::from(floor_uv(x, z)));
        }
    }
    let at = |i: usize, j: usize| j * (nx + 1) + i;
    let mut ix: Vec<u32> = Vec::new();
    for j in 0..nz {
        for i in 0..nx {
            for tri in [[at(i, j), at(i, j + 1), at(i + 1, j + 1)], [at(i, j), at(i + 1, j + 1), at(i + 1, j)]] {
                if tri.iter().any(|&k| !ok[k]) || tri.iter().all(|&k| inside[k] < 0.0) {
                    continue;
                }
                let ys = tri.map(|k| pos[k].y);
                if ys.iter().fold(f32::MIN, |a, &b| a.max(b)) - ys.iter().fold(f32::MAX, |a, &b| a.min(b)) > 1.0 {
                    continue;
                }
                if tri.iter().all(|&k| inside[k] >= 0.0) {
                    ix.extend(tri.map(|k| k as u32));
                    continue;
                }
                // The part inside: the corners inside, and where each side crosses the edge (a new corner part way
                // along it), in turn; then a fan of triangles over them.
                let mut part: Vec<u32> = Vec::with_capacity(4);
                for e in 0..3 {
                    let (a, b) = (tri[e], tri[(e + 1) % 3]);
                    if inside[a] >= 0.0 {
                        part.push(a as u32);
                    }
                    if (inside[a] >= 0.0) != (inside[b] >= 0.0) {
                        let t = inside[a] / (inside[a] - inside[b]);
                        part.push(pos.len() as u32);
                        pos.push(pos[a].lerp(pos[b], t));
                        nor.push(nor[a].lerp(nor[b], t).normalize_or(Vec3::Y));
                        uv.push(uv[a].lerp(uv[b], t));
                    }
                }
                for k in 1..part.len().saturating_sub(1) {
                    ix.extend([part[0], part[k], part[k + 1]]);
                }
            }
        }
    }
    if ix.is_empty() {
        return None;
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    if p.soft > 0.0 {
        // Corners made on the edge are at 0; the rest by how far inside it they are.
        let alpha: Vec<[f32; 4]> = (0..pos.len()).map(|k| [1.0, 1.0, 1.0, inside.get(k).map_or(0.0, |i| (i / p.soft).clamp(0.0, 1.0))]).collect();
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, alpha);
    }
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos.into_iter().map(|v| v.to_array()).collect::<Vec<_>>());
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor.into_iter().map(|v| v.to_array()).collect::<Vec<_>>());
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv.into_iter().map(|v| v.to_array()).collect::<Vec<_>>());
    m.insert_indices(Indices::U32(ix));
    Some(m)
}

/// Smooth noise from 0 to 1 over the ground: blobs about a unit and a half across, with smaller ones (0.8) over them.
fn ragged(x: f32, z: f32) -> f32 {
    let octave = |x: f32, z: f32, s: u32| {
        let (fx, fz) = (x.floor(), z.floor());
        let (tx, tz) = (x - fx, z - fz);
        let (sx, sz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
        let v = |i: f32, j: f32| hash01(i as i32 as u32, j as i32 as u32, s);
        let top = v(fx, fz) * (1.0 - sx) + v(fx + 1.0, fz) * sx;
        let bottom = v(fx, fz + 1.0) * (1.0 - sx) + v(fx + 1.0, fz + 1.0) * sx;
        top * (1.0 - sz) + bottom * sz
    };
    0.65 * octave(x / 1.5, z / 1.5, 31) + 0.35 * octave(x / 0.8, z / 0.8, 32)
}
