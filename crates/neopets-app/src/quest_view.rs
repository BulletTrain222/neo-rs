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
                    Node { position_type: PositionType::Absolute, top: px(96), right: px(24), max_width: px(360), padding: UiRect::all(px(10)), border_radius: BorderRadius::all(px(6)), ..default() },
                    BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.55)),
                    GlobalZIndex(900),
                    QuestList,
                ))
                .with_children(|b| {
                    b.spawn((Text::new(text.clone()), TextFont { font_size: bevy::text::FontSize::Px(19.0), ..default() }, TextColor(Color::srgb(1.0, 0.95, 0.75)), QuestListText));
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
fn ground_image(ground: u32) -> Image {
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

/// A user's world's floor: a plane 1200 units across at height 0 (the flat world's floor), in its ground's look.
pub fn spawn_floor(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, part: impl Component + Copy, ground: u32) {
    const HALF: f32 = 600.0;
    let floor = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(ground_image(ground))),
        perceptual_roughness: 1.0,
        reflectance: if ground == 3 { 0.3 } else { 0.08 },
        // One picture covers 16 units.
        uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(2.0 * HALF / 16.0)),
        ..default()
    });
    commands.spawn((Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(HALF)).mesh())), MeshMaterial3d(floor), Transform::IDENTITY, bevy::light::NotShadowCaster, part));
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
